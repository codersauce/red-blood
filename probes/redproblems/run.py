#!/usr/bin/env python3
"""Shows eight problems in Rust red that the port should not have. PLAN.md lists them under "Design improvements".

Usage: probes/redproblems/run.py [PROGRAM]     PROGRAM is the red to test, by default the one in your PATH.

Every check runs a copy of PROGRAM in a pseudo-terminal, with a new home folder and only local network access,
so your own settings and sessions stay untouched. Most checks also do a control run without the trigger. If that
fails, the check itself is broken. It takes about three minutes and needs macOS, because it uses sandbox-exec.
"""
import fcntl, http.server, json, os, pty, re, select, shutil, struct, subprocess, sys, tempfile, termios, threading, time

SANDBOX = '(version 1)(allow default)(deny network*)(allow network* (remote ip "localhost:*"))'
CONFIG = '[updates]\nmode = "off"\n\n[copilot]\nenabled = false\n'
ESC, CTRL_O, F5 = '\x1b', '\x0f', '\x1b[15~'


def server(mode, log):
    """A stand-in language server. `object` answers with options instead of true, `stuck` stops reading its input,
    and `silent` never answers a formatting request."""
    source, sink, log = sys.stdin.buffer, sys.stdout.buffer, open(log, 'a')
    def reply(message, result):
        body = json.dumps({'jsonrpc': '2.0', 'id': message['id'], 'result': result}).encode()
        sink.write(b'Content-Length: %d\r\n\r\n' % len(body) + body)
        sink.flush()
    while True:
        size = 0
        while (line := source.readline()) != b'\r\n':
            if not line:
                return
            if line.lower().startswith(b'content-length:'):
                size = int(line.split(b':')[1])
        message = json.loads(source.read(size))
        method = message.get('method')
        print(method, file=log, flush=True)
        if method == 'initialize':
            reply(message, {'capabilities': {'textDocumentSync': 2, 'documentFormattingProvider': True,
                                             'callHierarchyProvider': {} if mode == 'object' else True}})
        elif method == 'initialized' and mode == 'stuck':
            time.sleep(120)
        elif method == 'exit':
            return
        elif 'id' in message and method and not (method == 'textDocument/formatting' and mode == 'silent'):
            reply(message, [] if method == 'textDocument/formatting' else None)


class Home:
    """A new home folder with red's settings in it."""
    def __init__(self, config=''):
        self.path = tempfile.mkdtemp(dir=ROOT)
        self.red = os.path.join(self.path, '.config', 'red')
        os.makedirs(os.path.join(self.red, 'plugins'))
        self.settings = os.path.join(self.red, 'preferences.json')
        self.configure(config)
        with open(self.settings, 'w') as f:
            json.dump({'command_history': [], 'search_history': [], 'picker_history': {}, 'plugin_storage': {}, 'panel_layouts': {},
                       'last_seen_version': VERSION, 'copilot_setup_hint_seen': True, 'welcome_completed': True}, f)

    def configure(self, config):
        """Top-level settings have to come before the tables."""
        with open(os.path.join(self.red, 'config.toml'), 'w') as f:
            f.write(CONFIG + config if config.startswith('\n[') else config + '\n' + CONFIG)

    def use_server(self, mode):
        self.log = os.path.join(self.path, 'server.log')
        self.configure(f'\n[lsp.servers.foo]\ncommand = "/usr/bin/python3"\nargs = ["{os.path.abspath(__file__)}", "--server", "{mode}", "{self.log}"]\n'
                       'language_id = "foo"\nfile_extensions = ["foo"]\n')

    def methods(self):
        return open(self.log).read().split() if os.path.exists(self.log) else []


class Red:
    """One running editor with one open file."""
    def __init__(self, home, name, text='one\ntwo\nthree\nfour\nfive\n', settle=2.5):
        self.file = os.path.join(home.path, name)
        with open(self.file, 'w') as f:
            f.write(text)
        self.fd, inner = pty.openpty()
        fcntl.ioctl(inner, termios.TIOCSWINSZ, struct.pack('HHHH', 30, 100, 0, 0))
        fcntl.fcntl(self.fd, fcntl.F_SETFL, fcntl.fcntl(self.fd, fcntl.F_GETFL) | os.O_NONBLOCK)
        env = {'HOME': home.path, 'XDG_CONFIG_HOME': os.path.join(home.path, '.config'), 'TMPDIR': home.path,
               'TERM': 'xterm-256color', 'LANG': 'en_US.UTF-8', 'PATH': '/usr/bin:/bin'}
        self.process = subprocess.Popen(['/usr/bin/sandbox-exec', '-p', SANDBOX, PROGRAM, self.file], cwd=home.path, env=env, stdin=inner, stdout=inner,
                                        stderr=inner, start_new_session=True, preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
        os.close(inner)
        self.output = b''
        self.wait(settle)

    def wait(self, seconds):
        end = time.time() + seconds
        while time.time() < end:
            if select.select([self.fd], [], [], 0.05)[0]:
                try:
                    self.output += os.read(self.fd, 65536)
                except OSError:
                    return

    def send(self, *keys):
        """Types keys and pauses after each. False means that the editor no longer reads its input."""
        for key in keys:
            data, end = key.encode(), time.time() + 8
            while data:
                try:
                    data = data[os.write(self.fd, data):]
                except BlockingIOError:
                    if time.time() > end:
                        return False
                    self.wait(0.05)
                except OSError:
                    return True
            self.wait(0.25)
        return True

    def text(self):
        with open(self.file) as f:
            return f.read()

    def ended(self, seconds=4):
        """Waits for the editor to end. If it doesn't, it gets killed, and the answer is False."""
        end = time.time() + seconds
        while time.time() < end and self.process.poll() is None:
            self.wait(0.1)
        ended = self.process.poll() is not None
        if not ended:
            self.process.kill()
        self.process.wait()
        os.close(self.fd)
        return ended


def go_to_definition(trigger):
    red = Red(Home(), 'plain.txt')
    red.send('gg', *(['gd'] if trigger else []))
    red.wait(1)
    red.send('G', CTRL_O, 'iX', ESC, ':w\r', ':q!\r')
    red.ended()
    return red.text().startswith('Xone')


def server_stops_reading(trigger):
    home = Home()
    home.use_server('stuck' if trigger else 'ok')
    red = Red(home, 'code.foo', settle=4)
    answers = red.send('i', *['abcdefghij' * 10] * 30, ESC, ':q!\r')
    return red.ended() and answers


def reload_during_save(trigger):
    home = Home()
    home.use_server('silent')
    red = Red(home, 'code.foo', settle=4)
    red.send('iX', ESC, ':w\r')
    if trigger:
        home.use_server('ok')
        red.send(':languages reload\r')
    red.wait(35)   # red gives up on an answer after 30 seconds and then saves without formatting
    red.send(':q\r')
    return red.ended() and red.text().startswith('X')


def server_answers_with_object(trigger):
    home = Home()
    home.use_server('object' if trigger else 'ok')
    red = Red(home, 'code.foo', settle=4)
    red.send(':q!\r')
    red.ended()
    return 'textDocument/didOpen' in home.methods()


def settings_cannot_be_written(trigger):
    home = Home('\n[plugins]\nmine = "mine.lua"\n\n[keys.normal]\n"F5" = { PluginCommand = "SaveNumber" }\n')
    with open(os.path.join(home.red, 'plugins', 'mine.lua'), 'w') as f:
        f.write('local red = require("red")\nred.command { name = "SaveNumber", title = "Save a number", description = "Saves a number.",\n'
                '    run = function(ctx, args) red.storage.set("number", 42) end }\n')
    red = Red(home, 'plain.txt', settle=3)
    if trigger:
        os.remove(home.settings)
        os.mkdir(home.settings)
    red.send('iX', ESC, F5)
    red.wait(2)
    return not red.ended(0.1)


def two_windows(trigger):
    home = Home()
    first = Red(home, 'a.txt')
    if trigger:
        second = Red(home, 'b.txt')
    first.send('/one\r')
    if trigger:
        second.send('/two\r', ':q!\r')
        second.ended()
    first.send('/three\r', ':q!\r')
    first.ended()
    with open(home.settings) as f:
        kept = json.load(f)['search_history']
    return set(kept) == ({'one', 'two', 'three'} if trigger else {'one', 'three'})


def images_off(trigger):
    requests = []
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            requests.append(self.path)
            self.send_error(404)
        def log_message(self, *args):
            pass
    web = http.server.HTTPServer(('127.0.0.1', 0), Handler)
    threading.Thread(target=web.serve_forever, daemon=True).start()
    red = Red(Home('markdown_images = "%s"\n' % ('off' if trigger else 'auto')), 'pictures.md', f'# Title\n\n![picture](http://127.0.0.1:{web.server_port}/a.png)\n')
    red.wait(1.5)
    red.send(':q!\r')
    red.ended()
    web.shutdown()
    return bool(requests) != trigger   # the control run has to ask for the image


def session_folders(trigger):
    home = Home()
    for _ in range(3 if trigger else 1):
        red = Red(home, 'plain.txt', settle=1.5)
        red.send(':q!\r')
        red.ended()
    return len(os.listdir(os.path.join(home.red, 'sessions'))) == 1


CHECKS = [
    ('After `gd` in a file without a language server, Ctrl-O does nothing', go_to_definition),
    ('A language server that stops reading freezes the editor', server_stops_reading),
    ('Reloading servers while a save waits for formatting loses the save, and :q hangs', reload_during_save),
    ('A server that answers with an object instead of true is never used', server_answers_with_object),
    ('When settings can\'t be written, a plugin that saves something ends the editor', settings_cannot_be_written),
    ('Two windows overwrite each other\'s search history', two_windows),
    ('Images get downloaded although they are switched off', images_off),
    ('Every start leaves another session folder', session_folders),
]

if __name__ == '__main__':
    if sys.argv[1:2] == ['--server']:
        server(*sys.argv[2:4])
        sys.exit()
    found = sys.argv[1] if len(sys.argv) > 1 else shutil.which('red')
    if not found:
        sys.exit('No red in your PATH. Name the program to test.')
    with tempfile.TemporaryDirectory(prefix='redproblems-', ignore_cleanup_errors=True) as ROOT:
        PROGRAM = os.path.join(ROOT, 'red')
        shutil.copy2(found, PROGRAM)
        VERSION = re.search(r'\d+\.\d+\.\d+', subprocess.run([PROGRAM, '--version'], capture_output=True, text=True, env={'HOME': ROOT}).stdout).group()
        print(f'{found}, version {VERSION}\n')
        broken = 0
        for number, (problem, check) in enumerate(CHECKS, 1):
            control, result = check(False), check(True)
            broken += not control
            print(f'{number}. {problem}: ' + ('the check is broken, its control run failed' if not control else 'fine' if result else 'YES'), flush=True)
    sys.exit(broken > 0)
