"""Runs every tests/m/NAME.m under YottaDB and saves what it writes as NAME.out.

  python crates/m-run/tests/make_expected.py [NAME ...]      without names: the programs that have no .out yet
  python crates/m-run/tests/make_expected.py --all           all of them again
  python crates/m-run/tests/make_expected.py --show F.m ...  print the output of any files, save nothing

Each program runs in its own folder with its own empty database, stdin empty. Compile messages are thrown away. NAME.in, if there is one, is the input.
A routine that a program needs beside itself sits in a block after a line "#ROUTINE NAME".
"""
import base64, os, re, subprocess, sys, uuid

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'm')
WSL = ['wsl.exe', '-d', 'Ubuntu', '-e', 'nice', '-n', '5', 'bash']
# The same environment as SETUP in harness/oracle.py, but one folder that holds many programs.
SETUP = r'''M=~/mrust; export ydb_dist=$M/yottadb gtm_dist=$M/yottadb ydb_gbldir=m.gld ydb_lct_stdnull=1 ydb_tmp=/tmp TERM=xterm LC_ALL=C PATH=$M/yottadb:/usr/bin:/bin
export ydb_routines=". $M/yottadb/libyottadbutil.so" ydb_etrap='W !,"ERR ",$ZSTATUS,! H'
T=/dev/shm/mrun-%s; mkdir -p $T; cd $T
one() { cd $T/$1; yottadb *.m >/dev/null 2>&1; timeout $3 yottadb -run "$2" < .in > .res 2>&1; }; export -f one; export T
'''


def parts(name, src):
    """The routines in one test file."""
    p = re.split(rb'(?m)^#ROUTINE (\S+)\r?\n', src.replace(b'\r\n', b'\n'))
    return [(name, p[0])] + [(p[i].decode(), p[i + 1]) for i in range(1, len(p), 2)]


def run(progs, limit=20):
    """progs: list of (name, source, stdin). Returns the outputs in order."""
    sh = [(SETUP % uuid.uuid4().hex[:8]).encode()]

    def put(path, data):
        sh.append(b"base64 -d > '%s' <<'=E='\n" % path.encode() + base64.encodebytes(data) + b'=E=')
    for i, (n, src, inp) in enumerate(progs):
        sh.append(f'cp -r $M/base $T/{i}; cd $T/{i}'.encode())
        for r, s in parts(n, src): put(r.replace('%', '_') + '.m', s)
        put('.in', inp)
    sh.append(f"cd $T; xargs -P 3 -n 2 bash -c 'one $0 $1 {limit}' <<'=E='\n".encode() + '\n'.join(f'{i} {p[0]}' for i, p in enumerate(progs)).encode() + b'\n=E=')
    sh.append(f'for i in $(seq 0 {len(progs) - 1}); do echo "==RES== $i"; base64 $T/$i/.res; done; cd /; rm -rf $T'.encode())
    p = subprocess.run(WSL, input=b'\n'.join(sh) + b'\n', stdout=subprocess.PIPE)
    out = re.split(rb'==RES== \d+\n', p.stdout)[1:]
    return [base64.b64decode(x) for x in out]


def load(path):
    n = os.path.basename(path)[:-2].replace('_', '%'); i = path[:-2] + '.in'
    return n, open(path, 'rb').read(), open(i, 'rb').read() if os.path.exists(i) else b''


def main():
    a = sys.argv[1:]
    if a and a[0] == '--show':
        fs = a[1:]
        for f, r in zip(fs, run([load(f) for f in fs])): sys.stdout.buffer.write(b'--- %s\n' % f.encode() + r); sys.stdout.flush()
        return
    names = sorted(f[:-2] for f in os.listdir(HERE) if f.endswith('.m'))
    if a and a[0] != '--all': names = a
    elif not a: names = [n for n in names if not os.path.exists(os.path.join(HERE, n + '.out'))]
    for i in range(0, len(names), 40):
        batch = names[i:i + 40]
        for n, r in zip(batch, run([load(os.path.join(HERE, n + '.m')) for n in batch])):
            open(os.path.join(HERE, n + '.out'), 'wb').write(r)
            print(n, len(r), 'bytes', '<-- ' + re.search(rb'ERR .*|%YDB-E.*', r).group(0).decode('latin-1') if re.search(rb'ERR |%YDB-E', r) else '')


if __name__ == '__main__': main()
