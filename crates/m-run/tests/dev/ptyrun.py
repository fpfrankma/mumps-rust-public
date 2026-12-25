"""Runs inside WSL (Linux): types scenarios into YottaDB on a pseudo-terminal and prints what it wrote, as JSON.

stdin: a JSON list of {"files": {name: latin-1 source}, "steps": [[kind, value]], "run": entry, "env": {...}, "size": [rows, cols]}.
Steps: ">" types text, "<" waits until the output since the last typing contains the text, "~" sleeps that many ms, "=" waits
until nothing was written for that many ms. Texts are latin-1 strings. Each scenario gets its own folder and database."""
import fcntl, json, os, select, shutil, struct, subprocess, sys, termios, time
from concurrent.futures import ThreadPoolExecutor

H = os.path.expanduser('~/mrust'); TOP = '/dev/shm/mdev-%d' % os.getpid()
ENV = {'ydb_dist': H + '/yottadb', 'gtm_dist': H + '/yottadb', 'ydb_gbldir': 'm.gld', 'ydb_prompt': '@>', 'TERM': 'xterm', 'ydb_lct_stdnull': '1',
       'ydb_routines': f'. {H}/yottadb/libyottadbutil.so', 'ydb_tmp': '/tmp', 'HOME': H, 'PATH': H + '/yottadb:/usr/bin:/bin', 'LANG': 'C', 'LC_ALL': 'C'}


def play(job):
    i, s = job; d = f'{TOP}/{i}'; shutil.copytree(H + '/base', d); all_, tail = b'', b''
    for n, src in s.get('files', {}).items(): open(f"{d}/{n.replace('%', '_')}.m", 'wb').write(src.encode('latin-1'))
    m, t = os.openpty(); fcntl.ioctl(t, termios.TIOCSWINSZ, struct.pack('HHHH', *s.get('size', [66, 300]), 0, 0))
    p = subprocess.Popen(['yottadb'] + (['-run', s['run']] if 'run' in s else ['-direct']), cwd=d, env=dict(ENV, **s.get('env', {})), stdin=t, stdout=t, stderr=t, close_fds=True,
                         preexec_fn=lambda: (os.setsid(), fcntl.ioctl(0, termios.TIOCSCTTY, 0)))
    os.close(t); gone = False

    def pump(wait):
        nonlocal all_, tail, gone
        if gone or not select.select([m], [], [], wait)[0]: return False
        try: b = os.read(m, 65536)
        except OSError: b = b''
        gone = not b; all_ += b; tail += b; return bool(b)
    stop = time.time() + s.get('limit', 40)
    for k, v in s['steps']:
        if gone: break
        if time.time() > stop or len(all_) > 300000: all_ += b'[[limit]]'; break
        if k == '>':
            while pump(0): pass
            tail = b''; os.write(m, v.encode('latin-1'))
        elif k == '<':
            w = v.encode('latin-1'); end = time.time() + s.get('patience', 8)
            while w not in tail and not gone and time.time() < end: pump(0.02)
            if w not in tail: all_ += b'[[no: %s]]' % w; break
        elif k == '~':
            end = time.time() + v / 1000
            while time.time() < end and not gone: pump(0.01)
        else:
            last = time.time()
            while time.time() - last < v / 1000 and not gone and time.time() < stop and len(all_) < 300000:
                if pump(0.01): last = time.time()
    end = time.time() + 0.5
    while not gone and time.time() < end: pump(0.05)
    try: os.killpg(p.pid, 9)
    except OSError: pass
    p.wait(); os.close(m); return all_.decode('latin-1')


if __name__ == '__main__':
    os.makedirs(TOP); todo = json.load(sys.stdin)
    try:
        with ThreadPoolExecutor(4) as ex: json.dump(list(ex.map(play, enumerate(todo))), sys.stdout)
    finally: shutil.rmtree(TOP, ignore_errors=True)
