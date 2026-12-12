"""Linux native regression. Run inside a private X11 display, WM and D-Bus session."""
import hashlib
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

import gi
gi.require_version('Atspi', '2.0')
gi.require_version('Gdk', '3.0')
from gi.repository import Atspi, Gdk, GLib

Atspi.init()
root = Gdk.get_default_root_window()
repo = Path(__file__).resolve().parents[1]
host = Path(sys.argv[1]).resolve()
search, take, unlock = 'Search the tin', 'Take the key', 'Unlock the pantry'


def wait(label, check, timeout=12):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        context = GLib.MainContext.default()
        while context.pending():
            context.iteration(False)
        result = check()
        if result:
            return result
        time.sleep(.12)
    raise AssertionError('Timed out waiting for ' + label)


def descendants(node):
    yield node
    for index in range(node.get_child_count()):
        child = node.get_child_at_index(index)
        if child:
            yield from descendants(child)


def showing(node):
    return node.get_state_set().contains(Atspi.StateType.SHOWING)


def text_of(node):
    if node.get_text_iface():
        return Atspi.Text.get_text(node, 0, -1)
    return ''


def child_ids(proc):
    result = subprocess.run(['ps', '--ppid', str(proc.pid), '-o', 'pid='],
                            capture_output=True, text=True, check=False)
    return {Path(f'/proc/{pid}/exe').resolve(): int(pid) for pid in result.stdout.split()}


def run(drawer=False):
    proc = subprocess.Popen(['bash', str(repo/'tools/run-ward-kitchen-gossamer.sh'), str(host)]
                            + (['--drawer'] if drawer else []), stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, text=True)
    try:
        def started():
            if proc.poll() is not None:
                raise AssertionError(f'launcher exited {proc.returncode}')
            return child_ids(proc).get(host)

        pid = wait('native host child', started)
        ward = child_ids(proc)[repo/'target/debug/sop-ward']
        desktop = Atspi.get_desktop(0)
        def application():
            return next((a for a in (desktop.get_child_at_index(i)
                         for i in range(desktop.get_child_count())) if a and a.get_process_id() == pid), None)
        app = wait('native application', application)
        def visible():
            return [n for n in descendants(app) if showing(n)]
        def named(name):
            return next((n for n in visible() if n.get_name() == name), None)
        def state(name, flag):
            n = named(name)
            return n and n.get_state_set().contains(flag)
        def key(name):
            subprocess.run(['xdotool', 'key', '--clearmodifiers', name], check=True)
        def focused(name):
            return state(name, Atspi.StateType.FOCUSED)
        def focus_by_tab(name):
            for _ in range(12):
                if focused(name):
                    return
                key('Tab')
                time.sleep(.12)
            raise AssertionError(f'Tab did not reach {name}')
        def switch(name):
            assert wait('native Transmute', lambda: named('Transmute')).do_action(0)
            target = wait(name, lambda: named(name))
            assert not named('Command line (CLI)') and not named('PanLL')
            assert target.do_action(0)
        def scene(text):
            for n in visible():
                if text and text_of(n).strip() == 'Biscuit tin · Pantry locked':
                    return n
                if not text and n.get_role() == Atspi.Role.IMAGE and n.get_name().startswith('Kitchen.'):
                    return n
        def snapshot(text):
            # Compare just the observable scene in this form. Ignore header/WM pixels.
            n = wait('Text scene' if text else 'GUI scene', lambda: scene(text))
            ext = Atspi.Component.get_extents(n, Atspi.CoordType.SCREEN)
            assert ext.x >= 0 and ext.y >= 0 and ext.width > 20 and ext.height > 5
            samples = []
            def painted():
                pix = Gdk.pixbuf_get_from_window(root, ext.x, ext.y, ext.width, ext.height)
                if not pix:
                    return None
                stride, channels, buf = pix.get_rowstride(), pix.get_n_channels(), pix.get_pixels()
                rows = b''.join(buf[y*stride:y*stride+ext.width*channels] for y in range(ext.height))
                if text:
                    # Require both ink and the active TUI background.
                    if rows.count(bytes((21,23,25))) < ext.width or rows.count(bytes((231,233,237))) < 5:
                        return None
                else:
                    offset = (ext.height*95//230)*stride + (ext.width*369//460)*channels
                    if buf[offset:offset+3] != bytes((118,91,60)):
                        return None
                digest = hashlib.sha256(rows).hexdigest()
                samples.append(digest)
                return digest if len(samples) >= 3 and samples[-3:] == [digest]*3 else None
            pixels = wait('stable painted scene', painted)
            document = next(n for n in visible() if n.get_role() == Atspi.Role.DOCUMENT_WEB)
            labels = [(n.get_role_name(), n.get_name(), text_of(n)) for n in descendants(document) if showing(n)]
            return (ext.width, ext.height, pixels, labels)

        wait('live search', lambda: state(search, Atspi.StateType.SENSITIVE))
        window = subprocess.check_output(['xdotool','search','--onlyvisible','--pid',str(pid),
                                          '--name','Live Kitchen'], text=True).splitlines()[0]
        subprocess.run(['xdotool','windowactivate','--sync',window], check=True, timeout=5)
        gui = snapshot(False)
        switch('Text (TUI)')
        text = snapshot(True)
        switch('Graphical (GUI)')
        wait('GUI scene restored', lambda: scene(False))
        focus_by_tab(search)
        key('space')
        if drawer:
            wait('empty search', lambda: any('there was no key behind the tin' in text_of(n) for n in visible()))
            os.kill(ward, signal.SIGTERM)
        else:
            wait('found key', lambda: state(take, Atspi.StateType.SENSITIVE))
            switch('Text (TUI)')
            wait('Text scene after search', lambda: scene(True))
            focus_by_tab(take)
            key('Return')
            wait('Take passed focus to Unlock', lambda: focused(unlock))
            switch('Graphical (GUI)')
            wait('GUI scene after Take', lambda: scene(False))
            wait('GUI focus on Unlock', lambda: focused(unlock))
            assert child_ids(proc).get(host) == pid and child_ids(proc).get(repo/'target/debug/sop-ward') == ward
            assert any('You took the pantry key.' in text_of(n) for n in visible())
            key('Return')
            wait('unlocked GUI pantry', lambda: named('Kitchen. Pantry unlocked.'))
            key('Alt+F4')
        out, err = proc.communicate(timeout=8)
        assert proc.returncode == (1 if drawer else 0) and not out and 'http://' not in err
        assert not Path(f'/proc/{ward}').exists() and not Path(f'/proc/{pid}').exists()
        return gui, text
    finally:
        if proc.poll() is None:
            proc.terminate()
        out, err = proc.communicate(timeout=8)
        if err and 'http://' not in err:
            print(err, file=sys.stderr)


if __name__ == '__main__':
    tin = run()
    drawer = run(True)
    for mode, a, b in zip(('GUI', 'Text'), tin, drawer):
        assert a == b, f'{mode} hidden openings differed'
        print(f'{mode} openings matched: {a[0]}x{a[1]} {a[2]}, {len(a[3])} visible accessibility nodes')
    print('Keyboard Search / Text Take / GUI Unlock, same children and both teardown directions passed.')
