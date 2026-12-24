local red = require("red")
local util = red.util
local git_status = require("status")
local diff = require("range_diff")
local M = require("controller")

function M.render_dashboard()
    if not red.state.dashboard_open then
        return
    end
    local state = red.state.state
    local stats = red.state.stats
    local rows = red.array()
    local range = red.state.range
    if range then
        rows = M.append_section(rows, "Range", "range", range.entries, stats)
        if range.truncated or #rows == 0 then
            local message = range.truncated and "… range limited to 500 entries" or range.message
            rows[#rows + 1] = {
                id = "range-status",
                selectable = false,
                segments = { { text = message, style = M.muted_style() } },
            }
        end
    elseif red.state.commit_view_oid ~= "" then
        rows =
            M.append_section(rows, "Commit changes", "commit", red.state.commit_view_entries, stats)
        if red.state.commit_view_truncated then
            table.insert(rows, {
                id = "commit-truncated",
                selectable = false,
                segments = {
                    { text = "… commit limited to 500 entries", style = M.muted_style() },
                },
            })
        end
        if #rows == 0 then
            local message = "This commit has no file changes"
            if red.state.commit_view_process ~= "" then
                message = "Loading commit files…"
            elseif red.state.commit_view_error ~= "" then
                message = "Could not load commit: "
                    .. M.bounded_git_error(red.state.commit_view_error)
            end
            table.insert(rows, {
                id = "commit-empty",
                selectable = false,
                segments = { { text = message, style = M.muted_style() } },
            })
        end
    else
        if util.text(red.state.operation) ~= "" then
            table.insert(rows, {
                id = "section:operation",
                selectable = false,
                segments = {
                    {
                        text = "Ongoing " .. util.text(red.state.operation),
                        style = M.warning_style(),
                    },
                },
            })
        end
        rows = M.append_section(rows, "Conflicts", "conflicted", state.conflicted, stats)
        rows = M.append_section(rows, "Staged", "staged", state.staged, stats)
        rows = M.append_section(rows, "Unstaged", "unstaged", state.unstaged, stats)
        rows = M.append_section(rows, "Untracked", "untracked", state.untracked, stats)
        if util.boolean(state.truncated) then
            table.insert(rows, {
                id = "status-truncated",
                selectable = false,
                segments = {
                    { text = "… status limited to 500 entries", style = M.muted_style() },
                },
            })
        end
        if #rows == 0 then
            table.insert(rows, {
                id = "clean",
                selectable = false,
                segments = { { text = "Working tree clean", style = M.success_style() } },
            })
        end
    end
    local status = red.state.detail_status
    if red.state.status_error ~= "" then
        status = "Git status stale: " .. M.bounded_git_error(red.state.status_error)
    end
    red.ui.update_workspace("git-dashboard", {
        header = M.header_segments(state),
        rows = rows,
        detail = red.state.detail,
        detail_document = red.state.detail_document,
        paired_columns = range ~= nil,
        actions = M.dashboard_actions(),
        status = status,
        detail_title = red.state.detail_path,
    })
end

function M.dashboard_action(id, key, label, focus, sections, priority)
    local selection = ""
    if id == "activate" or id == "L" then
        selection = "item"
    end
    return {
        hint = { id = id, key = key, label = label, priority = priority },
        focus = focus,
        sections = sections,
        selection = selection,
        change_only = id == "s" or id == "u" or id == "x",
        hunk_only = id == "S" or id == "U" or id == "X",
    }
end

function M.dashboard_actions()
    if red.state.range then
        return {
            M.dashboard_action("q", "q", "back", "", red.array(), "essential"),
            M.dashboard_action("activate", "Enter", "open", "", red.array(), "primary"),
            M.dashboard_action("p", "p", "preview side", "detail", red.array(), "primary"),
            M.dashboard_action("L", "L", "full patch", "detail", red.array(), "secondary"),
            M.dashboard_action("r", "r", "refresh", "", red.array(), "secondary"),
        }
    end
    if red.state.commit_view_oid ~= "" then
        return {
            M.dashboard_action("q", "q", "back", "", red.array(), "essential"),
            M.dashboard_action("activate", "Enter", "open", "", red.array(), "primary"),
            M.dashboard_action("L", "L", "full patch", "detail", red.array(), "secondary"),
            M.dashboard_action("r", "r", "refresh", "", red.array(), "secondary"),
            M.dashboard_action("l", "l", "log", "rows", red.array(), "secondary"),
        }
    end
    return {
        M.dashboard_action("s", "s", "stage {scope}", "", { "unstaged", "untracked" }, "essential"),
        M.dashboard_action("u", "u", "unstage {scope}", "", { "staged" }, "essential"),
        M.dashboard_action(
            "S",
            "S",
            "stage hunk",
            "detail",
            { "unstaged", "untracked" },
            "primary"
        ),
        M.dashboard_action("U", "U", "unstage hunk", "detail", { "staged" }, "primary"),
        M.dashboard_action("activate", "Enter", "open", "", red.array(), "primary"),
        M.dashboard_action("L", "L", "full patch", "detail", red.array(), "secondary"),
        M.dashboard_action("x", "x", "discard {scope}…", "", { "unstaged" }, "secondary"),
        M.dashboard_action("X", "X", "discard hunk…", "detail", { "unstaged" }, "secondary"),
        M.dashboard_action("c", "c", "commit", "", red.array(), "secondary"),
        M.dashboard_action("r", "r", "refresh", "", red.array(), "secondary"),
        M.dashboard_action("f", "f", "fetch", "", red.array(), "secondary"),
        M.dashboard_action("p", "p", "push…", "", red.array(), "secondary"),
        M.dashboard_action("P", "P", "pull", "", red.array(), "secondary"),
        M.dashboard_action("y", "y", "safe sync", "", red.array(), "secondary"),
        M.dashboard_action("b", "b", "branches…", "", red.array(), "secondary"),
        M.dashboard_action("t", "t", "tags…", "", red.array(), "secondary"),
        M.dashboard_action("z", "z", "stashes…", "", red.array(), "secondary"),
        M.dashboard_action("w", "w", "worktrees…", "", red.array(), "secondary"),
        M.dashboard_action("e", "e", "remotes…", "", red.array(), "secondary"),
        M.dashboard_action("l", "l", "log", "rows", red.array(), "secondary"),
        M.dashboard_action("R", "R", "reset…", "", red.array(), "secondary"),
        M.dashboard_action("i", "i", "rebase…", "rows", red.array(), "secondary"),
        M.dashboard_action("o", "o", "operation…", "", red.array(), "secondary"),
        M.dashboard_action("$", "$", "command log", "rows", red.array(), "secondary"),
    }
end

function M.append_section(rows, title, section, entries, stats)
    if #entries == 0 then
        return rows
    end
    table.insert(rows, {
        id = "section:" .. section,
        selectable = false,
        segments = { { text = title .. "  " .. #entries, style = M.heading_style() } },
    })
    local status_style = M.section_style(section)
    local secondary_style = M.muted_style()
    local display_entries = git_status.display_entries(entries)
    local entry_index = 0
    for _, display in ipairs(display_entries) do
        local entry = entries[entry_index + 1]
        table.insert(rows, {
            id = section .. ":" .. entry.path,
            selectable = true,
            depth = 1,
            path = entry.path,
            segments = M.entry_path_segments(display, entry, secondary_style),
            right_segments = M.entry_stat_segments(display, section, status_style, stats),
            data = { section = section, path = entry.path, entry = entry },
        })
        entry_index = entry_index + 1
    end
    return rows
end

function M.entry_stat_segments(display, section, status_style, stats)
    local entry = display.entry
