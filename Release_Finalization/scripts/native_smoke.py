"""Installed native lifecycle checks on disposable Windows/Linux CI runners.
No provider setup, AI requests, real project writes, or credential access.
"""
import argparse
import ctypes
import ctypes.util
import json
import os
from pathlib import Path
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request


def powershell(code):
    return subprocess.check_output(['powershell', '-NoProfile', '-NonInteractive', '-Command', code], text=True).strip()


def ports(pid):
    if sys.platform == 'win32':
        value = powershell(f"@(Get-NetTCPConnection -State Listen -OwningProcess {pid} -ErrorAction SilentlyContinue | Select-Object -ExpandProperty LocalPort) | ConvertTo-Json -Compress")
        parsed = json.loads(value) if value else []
        return parsed if isinstance(parsed, list) else [parsed]
    result = subprocess.run(['lsof', '-nP', '-a', '-p', str(pid), '-iTCP', '-sTCP:LISTEN', '-Fn'], capture_output=True, text=True)
    return [int(line.rsplit(':', 1)[1]) for line in result.stdout.splitlines() if line.startswith('n127.0.0.1:')]


def window_exists(pid):
    if sys.platform == 'win32':
        return powershell(f'(Get-Process -Id {pid}).MainWindowHandle') not in ('', '0')
    return subprocess.run(['xdotool', 'search', '--onlyvisible', '--pid', str(pid), '--name', 'PCB Architect AI'], capture_output=True).returncode == 0


def close_window(pid):
    if sys.platform == 'win32':
        assert powershell(f'(Get-Process -Id {pid}).CloseMainWindow()') == 'True', 'Window close request failed'
    else:
        windows = subprocess.check_output(['xdotool', 'search', '--onlyvisible', '--pid', str(pid), '--name', 'PCB Architect AI'], text=True).splitlines()
        assert windows, 'No visible application window'
        # Send WM_DELETE_WINDOW directly: xdotool windowclose destroys an X11
        # window instead of exercising the application's normal close handler.
        class Data(ctypes.Union):
            _fields_ = [('b', ctypes.c_char * 20), ('s', ctypes.c_short * 10), ('l', ctypes.c_long * 5)]
        class ClientMessage(ctypes.Structure):
            _fields_ = [('type', ctypes.c_int), ('serial', ctypes.c_ulong), ('send_event', ctypes.c_int), ('display', ctypes.c_void_p), ('window', ctypes.c_ulong), ('message_type', ctypes.c_ulong), ('format', ctypes.c_int), ('data', Data)]
        class Event(ctypes.Union):
            _fields_ = [('client', ClientMessage), ('pad', ctypes.c_long * 24)]
        library = ctypes.CDLL(ctypes.util.find_library('X11'))
        library.XOpenDisplay.argtypes = [ctypes.c_char_p]
        library.XOpenDisplay.restype = ctypes.c_void_p
        library.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
        library.XInternAtom.restype = ctypes.c_ulong
        library.XSendEvent.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_long, ctypes.POINTER(Event)]
        library.XFlush.argtypes = [ctypes.c_void_p]
        library.XCloseDisplay.argtypes = [ctypes.c_void_p]
        display = library.XOpenDisplay(None)
        assert display, 'Cannot open CI X11 display'
        try:
            event = Event()
            event.client.type = 33  # ClientMessage
            event.client.send_event = 1
            event.client.display = display
            event.client.window = int(windows[0])
            event.client.message_type = library.XInternAtom(display, b'WM_PROTOCOLS', 0)
            event.client.format = 32
            event.client.data.l[0] = library.XInternAtom(display, b'WM_DELETE_WINDOW', 0)
            assert library.XSendEvent(display, event.client.window, 0, 0, ctypes.byref(event)), 'Close event failed'
            library.XFlush(display)
        finally:
            library.XCloseDisplay(display)


def run(executable, output):
    assert sys.platform in ('win32', 'linux'), 'Use a native Windows or Linux runner'
    root = Path(tempfile.mkdtemp(prefix='pcb-native-smoke-'))
    env = os.environ.copy()
    env.pop('PCB_AI_API_KEY', None)
    env.pop('PCB_CONFIG', None)
    env.pop('PCB_DESKTOP_TEST_DATA', None)
    # Linux uses isolated XDG paths. Windows uses its real known-folder API on a fresh CI user.
    data_root = root
    if sys.platform == 'win32':
        assert os.environ.get('GITHUB_ACTIONS') == 'true', 'Windows smoke must use a disposable GitHub runner'
        data_root = Path(powershell("[Environment]::GetFolderPath('ApplicationData')")) / 'com.pcbarchitect.ai'
        assert not data_root.exists(), 'Refusing to use an existing Windows application-data directory'
    env['XDG_DATA_HOME'] = str(root / 'data')
    env['XDG_CONFIG_HOME'] = str(root / 'config')
    results = []
    try:
        for cycle in range(2):
            with (root / f'launch-{cycle}.log').open('w') as log:
                process = subprocess.Popen([str(executable)], env=env, stdout=log, stderr=subprocess.STDOUT)
                try:
                    deadline = time.monotonic() + 90
                    port = None
                    while time.monotonic() < deadline:
                        assert process.poll() is None, f'App exited early: {process.returncode}'
                        found = ports(process.pid)
                        if found and window_exists(process.pid):
                            port = found[0]
                            break
                        time.sleep(1)
                    assert port, 'Visible window and listening backend did not become ready'
                    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
                    for path in ['/api/health', '/api/projects', '/api/ai/config']:
                        try:
                            opener.open(f'http://127.0.0.1:{port}{path}', timeout=5)
                        except urllib.error.HTTPError as error:
                            assert error.code == 401, (path, error.code)
                        else:
                            raise AssertionError('Native API accepted request without session token')
                    close_window(process.pid)
                    assert process.wait(timeout=20) == 0, 'Window close exited abnormally'
                    with socket.socket() as connection:
                        connection.settimeout(2)
                        assert connection.connect_ex(('127.0.0.1', port)) != 0, 'Backend remained listening after app exit'
                    databases = list(data_root.rglob('projects.db'))
                    assert len(databases) == 1, 'Isolated application database not found'
                    with sqlite3.connect(databases[0]) as database:
                        assert database.execute('PRAGMA integrity_check').fetchone()[0] == 'ok'
                        assert database.execute("SELECT count(*) FROM sqlite_master WHERE type='table'").fetchone()[0] > 0
                    if cycle:
                        assert list(data_root.rglob('backups/projects-*.db')), 'Restart did not create pre-migration backup'
                    results.append({'cycle': cycle + 1, 'visible_window': 'PASS', 'unauthenticated_api_denied': 'PASS', 'window_close_shutdown': 'PASS', 'database_integrity': 'PASS'})
                finally:
                    if process.poll() is None:
                        process.terminate()
                        try:
                            process.wait(timeout=10)
                        except subprocess.TimeoutExpired:
                            process.kill()
                            process.wait()
        report = {'status': 'PASS', 'platform': sys.platform, 'executable': str(executable), 'checks': results, 'limits': ['Automated window/process/HTTP smoke checks; not a visual or engineering acceptance test', 'No provider/key persistence or real manufacturer verification performed']}
    except Exception as error:
        report = {'status': 'FAIL', 'platform': sys.platform, 'error': str(error), 'checks': results}
        raise
    finally:
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(json.dumps(report, indent=2))
        for source in root.glob('*.log'):
            (output.parent / source.name).write_bytes(source.read_bytes())


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--executable', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    run(args.executable.resolve(strict=True), args.output)
