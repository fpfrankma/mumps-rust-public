"""Types a script into a terminal program and saves everything it writes.

  python harness/session.py SCRIPT OUT [--timeout 20] [--marks FILE] -- PROGRAM ARGS...       pipes (our engine with --tty-pipe) or, on Linux, a terminal

Script lines:  `< text` waits until the text appears after what was already read,  `> text` types it and Return,  `>> text` types it
without Return,  `= text` answers with Return, from here on, whenever the output stops at that text during a wait,  `# ...` is a comment. `\\e`, `\\r`, `\\t` are ESC, Return, Tab, also `\\n`, `\\b` and `\\d` (delete); `\\a` is the bell that FileMan rings at the end of a page. Stops at the first text that does not come.
--record NEW [--pause 0.6]: the script has only typed lines; after each the output must rest for that long, and NEW gets the same script
with a `<` line for how the output ended each time. So a script is recorded on YottaDB once and waits for the right thing on both.
--marks saves how much had been written when each line was typed, for harness/picture.py.
"""
import os, re, subprocess, sys, threading, time


def steps(path):
    for l in open(path, encoding='utf-8'):
        l = l.rstrip('\r\n')
        if l and not l.startswith('#'): k, _, t = l.partition(' '); yield k, t.replace('\\e', '\x1b').replace('\\r', '\r').replace('\\t', '\t').replace('\\a', '\a').replace('\\n', '\n').replace('\\b', '\b').replace('\\d', '\x7f')


class Pipe:
    def __init__(self, cmd):
        self.p = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, bufsize=0); self.buf = b''; self.end = False; threading.Thread(target=self.run, daemon=True).start()

    def run(self):
        while True:
            b = self.p.stdout.read(65536)
            if not b: self.end = True; return
            self.buf += b

    def write(self, b): self.p.stdin.write(b)
    def stop(self): self.p.kill()


class Pty:
    def __init__(self, cmd):
        import pty, fcntl, termios, struct
        self.pid, self.fd = pty.fork(); self.buf = b''; self.end = False
        if self.pid == 0: os.execvp(cmd[0], cmd)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0)); threading.Thread(target=self.run, daemon=True).start()

    def run(self):
        while True:
            try: b = os.read(self.fd, 65536)
            except OSError: b = b''
            if not b: self.end = True; return
            self.buf += b

    def write(self, b): os.write(self.fd, b)
    def stop(self):
        try: os.kill(self.pid, 9)
        except ProcessLookupError: pass


def quiet(t, ms=50):
    """Waits until nothing new has come for a moment: a prompt may arrive in pieces."""
    n, since, end = len(t.buf), time.time(), time.time() + 2
    while time.time() - since < ms / 1000 and time.time() < end:
        time.sleep(.005)
        if len(t.buf) != n: n, since = len(t.buf), time.time()
    return n


def ending(b):
    """The shortest end of this output that did not come earlier in it: from an escape sequence on, or some letters."""
    t = b.decode('latin-1'); starts = sorted({m.start() for m in re.finditer(r'\x1b|(?<=\n)|\S{3}', t[-160:])}, reverse=True); t2 = t[-160:]
    for i in starts:
        e = t2[i:]
        if len(e) >= 4 and t.find(e) == len(t) - len(e): return e
    return t2


def show(t):
    for a, b in (('\x1b', '\\e'), ('\r', '\\r'), ('\t', '\\t'), ('\a', '\\a'), ('\n', '\\n'), ('\b', '\\b'), ('\x7f', '\\d')): t = t.replace(a, b)
    return t


def rest(t, pause, longest=20):
    """Waits until something has come and then nothing new for a while."""
    n, since, begin = len(t.buf), time.time(), time.time(); n0 = n
    while not t.end and time.time() - begin < longest and (time.time() - since < pause or (n == n0 and time.time() - begin < 3)):
        time.sleep(.01)
        if len(t.buf) != n: n, since = len(t.buf), time.time()
    return n


def main():
    i = sys.argv.index('--'); a, cmd = sys.argv[1:i], sys.argv[i + 1:]; wait = float(a[a.index('--timeout') + 1]) if '--timeout' in a else 20
    t = Pipe(cmd) if os.name == 'nt' else Pty(cmd); auto = []; at = seen = 0; bad = None; t0 = time.time(); first = [None]; marks = []; new = []; rec = '--record' in a; pause = float(a[a.index('--pause') + 1]) if '--pause' in a else .6
    def watch():
        while not t.buf and not t.end: time.sleep(.01)
        if t.buf: first[0] = time.time() - t0
    threading.Thread(target=watch, daemon=True).start()
    for k, s in steps(a[0]):
        if rec and k in ('>', '>>'):
            n = rest(t, pause)
            if t.end or b'-E-REQRUNDOWN' in t.buf: bad = 'the program ended' if t.end else 'the database needs mupip rundown'; break
            if n > at: new.append('< ' + show(ending(t.buf[at:n])))
            at = n; new.append(f'{k} {show(s)}')
        if k == '<':
            want = s.encode('latin-1'); until = time.time() + wait
            while (j := t.buf.find(want, at)) < 0 and time.time() < until and not t.end:
                if len(t.buf) > max(at, seen) and any(t.buf.endswith(x) for x in auto):
                    seen = quiet(t)
                    if t.buf.find(want, at) < 0 and any(t.buf.endswith(x) for x in auto): t.write(b'\r')
                    until = time.time() + wait
                time.sleep(.004)
            if j < 0: bad = f'did not come: {s!r}' + (' (the program ended)' if t.end else ''); break
            at = j + len(want)
        elif k == '=': auto.append(s.encode('latin-1'))
        else: seen = quiet(t); marks.append((seen, k, s)); t.write(s.encode('latin-1') + (b'\r' if k == '>' else b''))
    until = time.time() + (0 if bad else 5)
    while not t.end and time.time() < until: time.sleep(.01)
    if rec: open(a[a.index('--record') + 1], 'w', encoding='utf-8', newline='\n').write('\n'.join(new) + '\n')
    if '--marks' in a: open(a[a.index('--marks') + 1], 'w', encoding='utf-8').write(''.join(f'{n}\t{k} {s!r}\n' for n, k, s in marks + [(len(t.buf), '.', 'end')]))
    t.stop(); open(a[1], 'wb').write(t.buf); print(f'{bad or "script done"}, {len(t.buf)} bytes, {time.time() - t0:.1f} s, first output after ' + ('%.1f s' % first[0] if first[0] is not None else 'never'))
    if bad: print(t.buf[-700:].decode('latin-1').replace('\x1b', '<ESC>')); sys.exit(1)


if __name__ == '__main__': main()
