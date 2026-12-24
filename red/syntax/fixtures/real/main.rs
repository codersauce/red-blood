//! Process entry point and top-level lifecycle selection for Red.
//!
//! Startup validates mutually exclusive utility modes before constructing editor state.
//! Utility commands exit without entering the terminal, interactive runs own terminal
//! setup and cleanup, and Unix detach mode splits ownership between a persistent core
//! process and a replaceable terminal client. This module is responsible for choosing
//! those lifecycles, not for implementing editor behavior within them.

use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{stdout, Write as _},
    panic,
    process::ExitCode,
};

#[cfg(unix)]
use std::{
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use anyhow::Context as _;
use clap::Parser as _;
use crossterm::{cursor, event, terminal, ExecutableCommand};
#[cfg(any(unix, test))]
use crossterm::{style, QueueableCommand};

mod language_tools_cli;

use red::assets;
use red::cli::{write_completions, Args, LanguageCommand, PluginCommand, RootCommand};
use red::cli_style;
use red::clipboard::{ClipboardProvider as _, SessionClipboard};
use red::config::{Config, ConfigDiagnosticSeverity};
#[cfg(any(unix, test))]
use red::headless::{
    InputEvent as DetachedInput, KeyCode as DetachedKeyCode, KeyKind, KeyModifier,
};
use red::language::GrammarTrustStore;
use red::startup::finalize_runtime_config;
use red::theme::resolved_vscode_theme_json;
use red::utils::expand_user_path;
use red::{log, run_self_check_with_typecheck};

#[cfg(unix)]
const DETACHED_PASTE_CHUNK_BYTES: usize = 128 * 1024;
#[cfg(unix)]
const DETACHED_POLL_INTERVAL: Duration = Duration::from_millis(50);
#[cfg(unix)]
const DETACHED_RENDER_POLL_INTERVAL: Duration = Duration::from_millis(100);

#[tokio::main(flavor = "multi_thread")]
async fn main() -> ExitCode {
    if let Some(arguments) = forwarded_husk_arguments() {
        return husk_cli::run_from_with_host(arguments, Some(red::plugin::language_host()));
    }
    if let Err(error) = run().await {
        print_error(&error);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn forwarded_husk_arguments() -> Option<Vec<OsString>> {
    forwarded_husk_arguments_from(std::env::args_os())
}

fn forwarded_husk_arguments_from(
    arguments: impl IntoIterator<Item = OsString>,
) -> Option<Vec<OsString>> {
    let mut arguments = arguments.into_iter();
    let _program = arguments.next()?;
    (arguments.next().as_deref() == Some(OsStr::new("husk"))).then(|| {
        std::iter::once(OsString::from("red husk"))
            .chain(arguments)
            .collect()
    })
}

async fn run() -> anyhow::Result<()> {
    let args = Args::parse();
    args.validate_utility_args()?;

    if args.print_config {
        anyhow::ensure!(
            args.command.is_none(),
            "--print-config only loads configuration and cannot be combined with a subcommand"
        );
        let loaded = Config::load_user_file(&Config::path("config.toml"), &args.config_overrides)?;
        cli_style::print_text(&loaded.render_effective_toml());
        let resolved = resolved_vscode_theme_json(&loaded.config.theme, &Config::config_dir())
            .map_err(|error| {
                anyhow::anyhow!("could not resolve theme {}: {error:#}", loaded.config.theme)
            })?;
        let json = serde_json::to_string_pretty(&resolved)?;
        cli_style::print_text(&format!(
            "# resolved theme {}\n# {}\n",
            loaded.config.theme,
            json.replace('\n', "\n# ")
        ));
        return Ok(());
    }

    match &args.command {
        Some(RootCommand::Update(update)) => {
            let message = if update.check {
                red::update::check().await?
            } else if update.auto {
                red::update::automatic().await?
            } else {
                red::update::install().await?
            };
            cli_style::print_line(&message);
            return Ok(());
        }
        Some(RootCommand::Clipboard(options)) => {
            let loaded =
                Config::load_user_file(&Config::path("config.toml"), &args.config_overrides)?;
            anyhow::ensure!(
                loaded.is_clean(),
                "invalid configuration; run red --check-config"
            );
            let mut clipboard = SessionClipboard::new(&loaded.config.clipboard);
            cli_style::print_line(&clipboard.diagnostic());
            if options.test_copy {
                let outcome = clipboard.copy(&clipboard.test_text(), &mut stdout())?;
                cli_style::print_line(&format!(
                    "{}; paste in a client-side application to verify",
                    SessionClipboard::report(Ok(outcome))
                ));
            }
            return Ok(());
        }
        Some(RootCommand::Keys(keys)) => {
            return red::keyboard::inspect_keys(keys.protocol, keys.count);
        }
        Some(RootCommand::Plugin(plugin)) => {
            return Box::pin(run_plugin_command(&plugin.command)).await
        }
        Some(RootCommand::Language(language)) => {
            if let LanguageCommand::Tools(arguments) = &language.command {
                return Box::pin(language_tools_cli::run(arguments, &args.config_overrides)).await;
            }
            return run_language_command(&language.command, &args.config_overrides);
        }
        Some(RootCommand::Completions(completions)) => {
            write_completions(completions.shell, &mut std::io::stdout())?;
            return Ok(());
        }
        None => {}
    }

    if let Some(session) = &args.attach {
        return attach_session(session).await;
    }
    if let Some(session) = &args.stop {
        return stop_session(session).await;
    }
    if let Some(session) = &args.detach {
        let session_guard = red::update::managed_session_guard().await?;
        let owner_pid = start_detached_owner(&args, session)?;
        wait_for_detached_owner(session, owner_pid).await?;
        drop(session_guard);
        return attach_session(session).await;
    }

    if args.process_editor_replace {
        let contents = std::env::var("RED_PROCESS_EDITOR_CONTENT")
            .map_err(|_| anyhow::anyhow!("RED_PROCESS_EDITOR_CONTENT is not set"))?;
        fs::write(&args.files[0], contents)?;
        return Ok(());
    }

    if args.self_check {
        let report = Box::pin(run_self_check_with_typecheck(!args.no_typecheck)).await?;
        let color = cli_style::stdout_color_enabled();
        cli_style::print_line(&report.render(color));
        cli_style::print_line(&cli_style::paint(
            cli_style::BOLD_GREEN,
            "red self-check ok",
            color,
        ));
        return Ok(());
    }

    if args.check_config {
        let config_file = Config::path("config.toml");
        let (mut loaded, _, _) = finalize_runtime_config(Config::load_user_file(
            &config_file,
            &args.config_overrides,
        )?)?;
        loaded.check_server_commands();
        loaded.diagnostics.sort_by(|left, right| {
            left.source
                .to_string()
                .cmp(&right.source.to_string())
                .then_with(|| {
                    left.span
                        .as_ref()
                        .map(|span| span.start)
                        .cmp(&right.span.as_ref().map(|span| span.start))
                })
                .then_with(|| left.path.cmp(&right.path))
                .then_with(|| left.code.cmp(&right.code))
        });
        let color = cli_style::stdout_color_enabled();
        if loaded.diagnostics.is_empty() {
            cli_style::print_line(&cli_style::success("config ok", color));
            return Ok(());
        }
        for diagnostic in &loaded.diagnostics {
            cli_style::print_line(&render_config_diagnostic(diagnostic, color));
        }
        anyhow::bail!(
            "configuration validation failed with {} problem(s)",
            loaded.diagnostics.len()
        );
    }

    if args.agent_check {
        let config_file = Config::path("config.toml");
        let loaded = Config::load_user_file(&config_file, &args.config_overrides)?;
        anyhow::ensure!(
            loaded.is_clean(),
            "configuration validation failed:\n{}",
            loaded
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.format())
                .collect::<Vec<_>>()
                .join("\n")
        );
        let report = red::agent_check::run(&loaded.config);
        cli_style::print_line(&report.render(cli_style::stdout_color_enabled()));
        anyhow::ensure!(
            !args.strict || report.production_ready,
            "{} agent-edit readiness check failed",
            report.backend.name()
        );
        return Ok(());
    }

    if args.runtime_files {
        cli_style::print_text(&assets::render_runtime_files(
            &Config::config_dir(),
            cli_style::stdout_color_enabled(),
        )?);
        return Ok(());
    }

    if let Some(asset) = args.eject.as_deref().or(args.eject_force.as_deref()) {
        let target =
            assets::eject_runtime_asset(asset, &Config::config_dir(), args.eject_force.is_some())?;
        let color = cli_style::stdout_color_enabled();
        cli_style::print_line(&cli_style::success(
            &format!(
                "Ejected {}",
                cli_style::paint(cli_style::BOLD, &target.display().to_string(), color)
            ),
            color,
        ));
        return Ok(());
    }

    run_editor(args).await
}

/// Renders one `--check-config` diagnostic. Plain output matches
/// [`red::config::ConfigDiagnostic::format`]; with color, the severity is
/// colored, the setting path bolded, and the location and fallback dimmed.
fn render_config_diagnostic(diagnostic: &red::config::ConfigDiagnostic, color: bool) -> String {
    use cli_style::{paint, BOLD, BOLD_RED, BOLD_YELLOW, DIM};

    let location = match (diagnostic.line, diagnostic.column) {
        (Some(line), Some(column)) => format!("{}:{line}:{column}", diagnostic.source),
        _ => diagnostic.source.to_string(),
    };
    let severity = match diagnostic.severity {
        ConfigDiagnosticSeverity::Warning => paint(BOLD_YELLOW, "warning", color),
        ConfigDiagnosticSeverity::Error => paint(BOLD_RED, "error", color),
    };
    format!(
        "{}: {} {severity} at {}: {}{}",
        paint(DIM, &location, color),
        paint(DIM, &diagnostic.code, color),
        paint(BOLD, &diagnostic.path, color),
        diagnostic.message,
        paint(DIM, &format!("; fallback: {}", diagnostic.fallback), color),
    )
}

// Keep constructing the large interactive future out of utility-command stack
// frames, including --self-check on Windows' smaller executable stack.
#[inline(never)]
fn run_editor(args: Args) -> impl std::future::Future<Output = anyhow::Result<()>> {
    Box::pin(run_editor_inner(args))
}

async fn run_editor_inner(args: Args) -> anyhow::Result<()> {
    let mut editor = red::startup::prepare_editor(&args, None).await?;
    if let Some(session) = &args.core_session {
        #[cfg(unix)]
        {
            let _session_guard = red::update::managed_session_guard().await?;
            let bound = red::headless::bind_session(&Config::path("run"), session)?;
            let core = red::editor::DetachedEditorCore::new(editor).await?;
            return red::headless::serve_editor_session(&bound, core).await;
        }
        #[cfg(not(unix))]
        {
            let _ = session;
            anyhow::bail!(
                "detach is currently available on Linux and macOS; use --resume on Windows"
            );
        }
    }

    panic::set_hook(Box::new(|info| {
        let mut stdout = stdout();
