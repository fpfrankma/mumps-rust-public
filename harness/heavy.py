"""Runs one heavy command (build, suite, VistA, kill test) at the lowest priority, and only when no other one is running:

  python harness/heavy.py cargo build --release

In a second working copy, HEAVY_LOCK names the lock of the first one. The system gives the lock back when this program ends, however it ends. WSL does not inherit the priority: use nice -n 19 in there.
"""
import os, shutil, subprocess, sys, time
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def lock(f):
    if os.name == 'nt':
        import msvcrt
        try: f.seek(0); msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1); return True
        except OSError: return False
    import fcntl
    try: fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB); return True
    except OSError: return False


def main():
    if len(sys.argv) < 2: sys.exit(__doc__)
    os.makedirs(ROOT + '/work', exist_ok=True); f = open(os.environ.get('HEAVY_LOCK', ROOT + '/work/heavy.lock'), 'a+'); t = time.time(); told = False
    while not lock(f):
        if not told and time.time() - t > 2: print('waiting for another heavy job', file=sys.stderr, flush=True); told = True
        time.sleep(.5)
    if told: print(f'waited {time.time() - t:.0f} s', file=sys.stderr, flush=True)
    # Windows would look for "bash" in its own folder first and find WSL's.
    cmd = [shutil.which(sys.argv[1]) or sys.argv[1]] + sys.argv[2:]
    kw = {'creationflags': subprocess.IDLE_PRIORITY_CLASS} if os.name == 'nt' else {'preexec_fn': lambda: os.nice(19)}
    sys.exit(subprocess.run(cmd, **kw).returncode)


if __name__ == '__main__': main()
