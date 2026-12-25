"""Types scenarios (see ptyrun.py) into our engine through pipes with --tty-pipe and gives what it wrote.

  python play.py [--save] [names...]    plays the scenarios of tty_cases.py and compares with the saved YottaDB output;
                                        --save asks YottaDB (in WSL) first and stores its output in tty/"""
import os, re, shutil, subprocess, sys, tempfile, threading, time
os.environ['M_MESSAGES'] = '1'  # YottaDB compiled these routines when it ran them
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(HERE + '/../../../..')
EXE = os.environ.get('M_EXE', ROOT + '/target/m-cli/debug/m.exe')


def b(v): return v.encode('latin-1') if isinstance(v, str) else v


def play(s):
    d = tempfile.mkdtemp(prefix='mdev'); out = bytearray(); tail = bytearray(); lock = threading.Lock(); last = [time.time()]; gone = [False]
    for n, src in s.get('files', {}).items(): open(f"{d}/{n.replace('%', '_')}.m", 'wb').write(b(src))
    rows, cols = s.get('size', [66, 300])
    p = subprocess.Popen([EXE, '--tty-size', f'{rows},{cols}'] + (['-run', s['run']] if 'run' in s else []), cwd=d, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=dict(os.environ, M_PROMPT='@>'))

    def pump():
        while True:
            x = p.stdout.read1(65536)
            if not x: break
            with lock: out.extend(x); tail.extend(x); last[0] = time.time()
        gone[0] = True
    t = threading.Thread(target=pump, daemon=True); t.start(); stop = time.time() + s.get('limit', 40)
    for k, v in s['steps']:
        if gone[0]: break
        if time.time() > stop or len(out) > 300000: out += b'[[limit]]'; break
        if k == '>':
            with lock: tail.clear(); last[0] = time.time()
            try: p.stdin.write(b(v)); p.stdin.flush()
            except OSError: break
        elif k == '<':
            end = time.time() + s.get('patience', 8)
            while b(v) not in tail and not gone[0] and time.time() < end: time.sleep(0.005)
            if b(v) not in tail: out += b'[[no: %s]]' % b(v); break
        elif k == '~': time.sleep(v / 1000)
        else:
            since = time.time()
            while time.time() - max(last[0], since) < v / 1000 and not gone[0] and time.time() < stop: time.sleep(0.005)
    end = time.time() + 0.5
    while not gone[0] and time.time() < max(end, last[0] + 0.05): time.sleep(0.01)
    p.kill(); p.wait(); t.join(1); shutil.rmtree(d, ignore_errors=True); return bytes(out)


def plain(s):
    """The scenario as lines of text, for crates/m-cli/tests/devices.rs."""
    e = lambda v: ''.join(chr(c) if 32 <= c < 127 and c != 92 else '\\x%02x' % c for c in b(v))
    l = ['size %d %d' % tuple(s.get('size', [66, 300]))] + [f'{k} {s[k]}' for k in ('run', 'patience') if k in s]
    l += [f'file {n} {e(v)}' for n, v in s.get('files', {}).items()] + [f'{k} {v if k in "=~" else e(v)}' for k, v in s['steps']]
    return '\n'.join(l) + '\n'


def show(x): return [repr(l + b'\n')[2:-1] for l in x.split(b'\n')]


def main():
    from tty_cases import CASES
    a = sys.argv[1:]; save = '--save' in a; names = [x for x in a if x[0] != '-'] or list(CASES)
    os.makedirs(HERE + '/tty', exist_ok=True)
    if save:
        import ttyoracle
        for n, r in zip(names, ttyoracle.run([CASES[n] for n in names])): open(f'{HERE}/tty/{n}.out', 'wb').write(r)
    for n in names: open(f'{HERE}/tty/{n}.case', 'w', newline='\n').write(plain(CASES[n]))
    with ThreadPoolExecutor(3) as ex: got = dict(zip(names, ex.map(play, [CASES[n] for n in names])))
    ok = 0
    for n in names:
        want = re.sub(rb'/dev/pts/\d+', b'/dev/pts/0', open(f'{HERE}/tty/{n}.out', 'rb').read()); g = got[n]
        if g == want: ok += 1; continue
        w, o = show(want), show(g); i = next((i for i, (x, y) in enumerate(zip(w + [''], o + [''])) if x != y), min(len(w), len(o)))
        print(f'--- {n}: line {i}'); print('  ydb ', *w[max(0, i - 1):i + 2], sep='\n     '); print('  ours', *o[max(0, i - 1):i + 2], sep='\n     ')
    print(f'{ok} of {len(names)} transcripts are the same byte for byte')


if __name__ == '__main__': main()
