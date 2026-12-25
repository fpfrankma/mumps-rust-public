"""Ask YottaDB. Runs M code in a fresh folder and database and prints what it writes.

  python harness/oracle.py prog.m [more.m ...]     runs the first routine (`yottadb -run NAME`)
  python harness/oracle.py -c 'W 1/3,!' -c 'W $J(2.345,0,2),!'
  python harness/oracle.py --cmd target/m-cli/release/m.exe -c ... -c ...     asks our engine too and marks what differs

Starting YottaDB costs seconds on this PC: put hundreds or thousands of cases in one program. In -c lines an error is printed
as "ERR <mnemonic>" and the next line still runs. Input is latin-1 bytes. From Python: ask(files={name: src}, run=name, stdin=b'').
Uses the copy of YottaDB in WSL (~/mrust, see DESIGN.md), or the container `mrust-ydb` if that is missing.
"""
import base64, os, re, subprocess, sys, tempfile, uuid

ENV = dict(os.environ, MSYS_NO_PATHCONV='1')
WSL = ['wsl.exe', '-d', 'Ubuntu', '-e', 'nice', '-n', '19', 'bash']
SETUP = r'''
if [ -e ~/mrust/base/ready ]; then
  M=~/mrust; export ydb_dist=$M/yottadb gtm_dist=$M/yottadb ydb_gbldir=m.gld ydb_lct_stdnull=1 ydb_tmp=/tmp TERM=xterm LC_ALL=C PATH=$M/yottadb:/usr/bin:/bin
  export ydb_routines=". $M/o($M/r) $M/yottadb/libyottadbutil.so"; B=$M/base; D=/dev/shm/mq-%s
else . /work/env; export ydb_routines=". $ydb_routines"; B=/work/base; D=/work/q/%s; mkdir -p /work/q; fi
cp -r $B $D; cd $D; export ydb_etrap='W !,"ERR ",$ZSTATUS,! H'
'''


def ask(files, run, stdin=b'', timeout=60, args=''):
    u = uuid.uuid4().hex[:10]; mark = b'==EOF-%s==' % u.encode(); b = (SETUP % (u, u)).lstrip().encode()

    def put(name, data): return b"base64 -d > '%s' <<'%s'\n" % (name.encode(), mark) + base64.encodebytes(data) + mark + b'\n'
    for n, src in files.items(): b += put(n.replace('%', '_') + '.m', src if isinstance(src, bytes) else src.encode('latin-1'))
    b += put('.in', stdin) + f'timeout -k 3 {timeout} yottadb -run "{run}" {args} < .in 2>&1; cd /; rm -rf $D\n'.encode()
    via = WSL if os.name == 'nt' else ['bash']
    return subprocess.run(via, input=b, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=ENV, timeout=timeout + 60).stdout


def lines(cs, cmd=None):
    out = ['ORACLE ;']
    for i, c in enumerate(cs): out.append(f' D L{i}')
    out.append(' Q')
    for i, c in enumerate(cs):
        out += [f'L{i} N $ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q"', ' ' + c, ' Q']
    src = '\n'.join(out) + '\n'
    if not cmd: return ask({'ORACLE': src}, 'ORACLE')
    with tempfile.TemporaryDirectory() as d:
        open(os.path.join(d, 'ORACLE.m'), 'w', newline='\n', encoding='latin-1').write(src)
        return subprocess.run([os.path.abspath(cmd), '--routines', d, '-run', 'ORACLE'], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=d, timeout=30).stdout


def both(cs, cmd):
    """One question at a time in the output: a line "#n" goes before each."""
    q = [f'W !,"#{i}",! ' + c for i, c in enumerate(cs)]
    y, o = ({int(k): v.strip('\r\n') for k, v in re.findall(r'(?m)^#(\d+)\r?\n([\s\S]*?)(?=^#\d+\r?$|\Z)', b.decode('latin-1').replace('\r', ''))} for b in (lines(q), lines(q, cmd)))
    for i, c in enumerate(cs):
        a, b = y.get(i, '(nothing)'), o.get(i, '(nothing)')
        print(('  ' if a == b else '! ') + c + '   ' + repr(a)[1:-1] + ('' if a == b else '   OURS ' + repr(b)[1:-1]))


if __name__ == '__main__':
    a = sys.argv[1:]
    if a[:1] == ['--cmd']: both([x for x in a[2:] if x != '-c'], a[1]); sys.exit()
    if a and a[0] == '-c': r = lines([x for x in a if x != '-c'])
    else:
        f = {os.path.basename(p)[:-2]: open(p, 'rb').read() for p in a}; r = ask(f, next(iter(f)))
    sys.stdout.buffer.write(r)
