"""Several terminals at once, driven by one script in a fixed order, so that locks and waits meet at the same point on every engine.

  python harness/users.py SCRIPT OUT [--timeout 20] -- PROGRAM ARGS...       writes OUT.A, OUT.B, ...

Script lines are those of session.py with the name of a terminal in front: `A> text`, `A>> text`, `A< text`. A terminal starts, with
the same program, when its name comes up first. `* 0.5` waits half a second for all of them.
"""
import os, re, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from session import Pipe, Pty, quiet, steps


def main():
    i = sys.argv.index('--'); a, cmd = sys.argv[1:i], sys.argv[i + 1:]; wait = float(a[a.index('--timeout') + 1]) if '--timeout' in a else 20
    ts, at, bad, t0 = {}, {}, None, time.time()
    for k, s in steps(a[0]):
        if k == '*': time.sleep(float(s)); continue
        n, k = k[0], k[1:]
        if n not in ts: ts[n] = Pipe(cmd) if os.name == 'nt' else Pty(cmd); at[n] = 0
        t = ts[n]
        if k == '<':
            want = s.encode('latin-1'); until = time.time() + wait
            while (j := t.buf.find(want, at[n])) < 0 and time.time() < until and not t.end: time.sleep(.004)
            if j < 0: bad = f'{n}: did not come: {s!r}' + (' (the program ended)' if t.end else ''); break
            at[n] = j + len(want)
        else: quiet(t); t.write(s.encode('latin-1') + (b'\r' if k == '>' else b''))
    until = time.time() + (0 if bad else 5)
    while not all(t.end for t in ts.values()) and time.time() < until: time.sleep(.01)
    left = [n for n, t in ts.items() if not t.end]
    for n, t in ts.items(): t.stop(); open(f'{a[1]}.{n}', 'wb').write(t.buf)
    print(f'{bad or "script done"}, {len(ts)} terminals, {sum(len(t.buf) for t in ts.values())} bytes, {time.time() - t0:.1f} s' + (f', still open: {left}' if left else ''))
    if bad:
        for n, t in ts.items(): print(f'-- {n}:', t.buf[-500:].decode('latin-1').replace('\x1b', '<ESC>'))
        sys.exit(1)


if __name__ == '__main__': main()
