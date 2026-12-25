"""Sets up VistA (reference/vista-m) for both engines from the same files.

  python harness/vista.py files       work/vista/r/*.m (LF, % as _) and work/vista/g/part0..7.zwr
  python harness/vista.py ydb         the same in WSL under ~/mrust/vista: routines compiled into o/, globals loaded into db/m.dat
  python harness/vista.py ours --cmd target/m-cli/release/m.exe     loads work/vista/db
  python harness/vista.py session --cmd ...     step 4: runs harness/vista-sessions/*.txt on fresh copies of both databases at the same
                                                time and compares all screens, then the data that the sessions left behind

The loaded databases are never changed: loading stops if there is one, and sessions work on copies (w/db here, w/m.dat in WSL).
A second working copy uses the databases of the first one with VISTA_WORK=<first>/work/vista.
The test user's codes are made up at random and stay in work/vista/user.txt.
"""
import argparse, glob, os, re, subprocess, sys, tarfile, time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); V = os.environ.get('VISTA_WORK') or os.path.join(ROOT, 'work', 'vista'); PARTS = 8
def wsl(p): return '/mnt/' + p[0].lower() + p[2:].replace('\\', '/')
WSLV = wsl(V)


def files():
    src = os.path.join(ROOT, 'reference', 'vista-m', 'Packages'); os.makedirs(V + '/r', exist_ok=True); os.makedirs(V + '/g', exist_ok=True); seen = {}
    rs = glob.glob(glob.escape(src) + '/**/Routines/*.m', recursive=True); gs = sorted(glob.glob(glob.escape(src) + '/**/Globals/*.zwr', recursive=True), key=lambda p: -os.path.getsize(p))
    def routine(p):
        n = os.path.basename(p).replace('%', '_'); b = open(p, 'rb').read().replace(b'\r\n', b'\n'); open(os.path.join(V, 'r', n), 'wb').write(b); return n
    with ThreadPoolExecutor(16) as ex: names = list(ex.map(routine, rs))
    print('routines', len(rs), 'different names', len(set(names)))
    with tarfile.open(V + '/r.tar', 'w') as t:  # one file crosses to WSL quickly, 34,000 do not
        for n in names: t.add(os.path.join(V, 'r', n), n)
    size = [0] * PARTS; share = [[] for _ in range(PARTS)]
    for g in gs: i = size.index(min(size)); share[i].append(g); size[i] += os.path.getsize(g)
    def part(i):
        n = 0
        with open(f'{V}/g/part{i}.zwr', 'wb') as f:
            f.write(b'VistA-M\n24-DEC-2026 00:00:00 ZWR\n')
            for g in share[i]:
                L = open(g, 'rb').read().replace(b'\r\n', b'\n').split(b'\n', 2); assert L[1].endswith(b'ZWR'), g
                body = L[2] if len(L) > 2 else b''; f.write(body if body.endswith(b'\n') or not body else body + b'\n'); n += len(re.findall(rb'(?m)^\^', body))
        return n
    with ThreadPoolExecutor(PARTS) as ex: n = list(ex.map(part, range(PARTS)))
    print('data files', len(gs), 'nodes', sum(n), 'MB', sum(size) // 10**6)


YDB = r'''
M=~/mrust; V=$M/vista; S=%s; [ -e $V/db/m.dat ] && { echo "there is a database already: $V/db"; exit 1; }
mkdir -p $V/r $V/o $V/db $V/e; export ydb_dist=$M/yottadb gtm_dist=$M/yottadb ydb_gbldir=$V/db/m.gld ydb_lct_stdnull=1 ydb_tmp=/tmp TERM=xterm LC_ALL=C PATH=$M/yottadb:/usr/bin:/bin ydb_routines="$V/o($V/r) $M/yottadb/libyottadbutil.so"
cd $V/db; printf '%%s\n' 'change -segment DEFAULT -file="'$V/db/m.dat'"' 'change -segment DEFAULT -allocation=250000 -extension_count=25000 -global_buffer_count=16384 -access_method=BG -block_size=4096' \
 'change -region DEFAULT -key_size=1019 -record_size=32767 -stdnullcoll -null_subscripts=never' exit | yottadb -run GDE > $V/e/gde 2>&1; mupip create 2>&1 | tail -1
( cd $V/o; tar xf $S/r.tar -C $V/r; ls $V/r | sed "s,^,$V/r/," | split -n r/8 - $V/e/p.; ls $V/e/p.?? | xargs -P 8 -I X sh -c 'xargs -n 200 yottadb -nowarning < X > X.err 2>&1'; echo "routines $(ls $V/r | wc -l) objects $(ls $V/o | wc -l) at $SECONDS s" ) &
for i in $(seq 0 %d); do ( mupip load -format=zwr -stdin < $S/g/part$i.zwr > $V/e/load$i 2>&1 ) & done; wait
grep -h "LOAD TOTAL" $V/e/load? ; grep -h "%%YDB-E" $V/e/load? | sort | uniq -c | head -5; ls -la $V/db/m.dat; echo "done at $SECONDS s"
'''


def ours(cmd):
    if os.path.exists(V + '/db'): sys.exit('there is a database already: ' + V + '/db')
    a = [os.path.abspath(cmd), '--db', V + '/db']
    for i in range(PARTS): a += ['--load-zwr', f'{V}/g/part{i}.zwr']
    open(V + '/HALT.m', 'w', newline='\n').write('HALT N G S G="^%",N=0 F  S G=$O(@G) Q:G=""  S N=N+1\n W "globals ",N,!\n Q\n')
    subprocess.run(a + ['--routines', V, '-run', 'HALT'], stdin=subprocess.DEVNULL)


SESSION = r'''
M=~/mrust; V=$M/vista; S=%s; T=%s; mkdir -p $V/l $V/lo $V/w; cp $V/db/m.dat $V/w/m.dat; cp $T/harness/vista-sessions/ZZ*.m $V/l/; cd $V/w
export ydb_dist=$M/yottadb gtm_dist=$M/yottadb ydb_gbldir=$V/w/m.gld ydb_lct_stdnull=1 ydb_tmp=/tmp TERM=xterm LC_ALL=C PATH=$M/yottadb:/usr/bin:/bin ydb_routines="$V/lo($V/l) $V/o($V/r) $M/yottadb/libyottadbutil.so"
[ -e m.gld ] || printf '%%s\n' 'change -segment DEFAULT -file="'$V/w/m.dat'"' 'change -segment DEFAULT -allocation=250000 -extension_count=25000 -global_buffer_count=16384 -access_method=BG -block_size=4096' \
 'change -region DEFAULT -key_size=1019 -record_size=32767 -stdnullcoll -null_subscripts=never' exit | yottadb -run GDE > /dev/null 2>&1
mupip rundown -region '*' > /dev/null 2>&1
for f in %s; do echo "$f: $(python3 $T/harness/session.py $S/$f.txt $S/$f.ydb --timeout 60 -- yottadb -direct | head -1)"; done
for f in %s; do echo "$f: $(python3 $T/harness/users.py $S/$f.txt $S/$f.ydb --timeout 60 -- yottadb -direct | head -1)"; done
yottadb -run ZZLOOK < /dev/null > $V/e/left; cp $V/e/left $S/left.ydb   # line by line over /mnt/c would take minutes
'''


def session(cmd, shared=False):
    import secrets, shutil, string, screens
    s, u, w = V + '/session', V + '/user.txt', V + '/w'; os.makedirs(s, exist_ok=True); os.makedirs(w + '/db', exist_ok=True); os.makedirs(V + '/l', exist_ok=True)
    if not os.path.exists(u): open(u, 'w').write('\n'.join(''.join(secrets.choice(string.ascii_uppercase) for _ in range(6)) + '%02d' % secrets.randbelow(100) + x for x in ('', '!')))
    codes = open(u).read().split(); names = []; parts = []
    for p in sorted(glob.glob(os.path.join(ROOT, 'harness', 'vista-sessions', '*.txt'))):
        n = os.path.basename(p)[:-4]; names.append(n); open(f'{s}/{n}.txt', 'w', newline='\n').write(open(p).read().replace('{ACCESS}', codes[0]).replace('{VERIFY}', codes[1]))
    multi = []
    for p in sorted(glob.glob(os.path.join(ROOT, 'harness', 'vista-sessions', '*.multi'))) if shared else []:
        n = os.path.basename(p)[:-6]; multi.append(n); t = open(p).read(); open(f'{s}/{n}.txt', 'w', newline='\n').write(t.replace('{ACCESS}', codes[0]).replace('{VERIFY}', codes[1])); parts += [(f'{n}.{k}', f'{n}.%s.{k}') for k in sorted(set(re.findall(r'(?m)^([A-Z])[<>]', t)))]
    parts = [(n, n + '.%s') for n in names] + parts + [('left', 'left.%s')]
    for _, f in parts:  # results of an earlier run must not pass for new ones
        for e in ('ydb', 'ours'):
            if os.path.exists(f'{s}/{f % e}'): os.remove(f'{s}/{f % e}')
    m = os.path.abspath(cmd); log = {}; full = []

    def theirs():
        r = subprocess.run(['wsl.exe', '-d', 'Ubuntu', '-e', 'nice', '-n', '19', 'bash'], input=(SESSION % (WSLV + '/session', wsl(ROOT), ' '.join(names), ' '.join(multi))).lstrip().encode(), env=dict(os.environ, MSYS_NO_PATHCONV='1'), stdout=subprocess.PIPE, stderr=subprocess.STDOUT); log['YottaDB'] = r.stdout.decode()

    def mine():
        for p in glob.glob(w + '/db/*'): os.remove(p)
        for p in glob.glob(V + '/db/*'): shutil.copy(p, w + '/db')
        t1 = time.time()
        for p in glob.glob(w + '/db/*'):  # the engine syncs its log when it starts, and would wait for these 2 GB to reach the disk
            with open(p, 'r+b') as f: os.fsync(f.fileno())
        full.append(f'copy on disk after {time.time() - t1:.1f} s')
        for p in glob.glob(ROOT + '/harness/vista-sessions/ZZ*.m'): shutil.copy(p, V + '/l')
        base = ['--db', w + '/db', '--routines', f'{V}/l;{V}/r;{ROOT}/mlib']; o = []
        for n in names:
            r = subprocess.run([sys.executable, '-X', 'utf8', ROOT + '/harness/session.py', f'{s}/{n}.txt', f'{s}/{n}.ours', '--timeout', '60', '--', m, '--tty-pipe', '--tty-size', '24,80'] + base + ['-direct'], cwd=w, stdout=subprocess.PIPE, stderr=subprocess.STDOUT); o.append(n + ': ' + r.stdout.decode('utf-8', 'replace').split('\n')[0].strip()); full.append(f'== {n}, exit {r.returncode}\n' + r.stdout.decode('utf-8', 'replace'))
        for n in multi:
            r = subprocess.run([sys.executable, '-X', 'utf8', ROOT + '/harness/users.py', f'{s}/{n}.txt', f'{s}/{n}.ours', '--timeout', '60', '--', m, '--tty-pipe', '--tty-size', '24,80'] + base + ['-direct'], cwd=w, capture_output=True, text=True, encoding='latin-1'); o.append(f'{n}: ' + (r.stdout.split('\n')[0] or r.stderr[-300:])); full.append(r.stdout + r.stderr)
        open(s + '/left.ours', 'wb').write(subprocess.run([m] + base + ['-run', 'ZZLOOK'], cwd=w, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout); log['ours'] = '\n'.join(o)
    with ThreadPoolExecutor(2) as ex: [f.result() for f in (ex.submit(theirs), ex.submit(mine))]
    for k, v in log.items(): print(k); print('  ' + v.strip().replace('\n', '\n  ').replace(codes[0], '<access>').replace(codes[1], '<verify>'))
    bad = 0; open(time.strftime(s + '/log-%H%M%S.txt'), 'w', encoding='utf-8').write((log['YottaDB'] + '\n' + '\n'.join(full)).replace(codes[0], '<access>').replace(codes[1], '<verify>'))
    for n, f in parts:
        a, b = (screens.lines(f'{s}/{f % e}', False) if os.path.exists(f'{s}/{f % e}') else [] for e in ('ydb', 'ours')); a = [re.sub(r'/dev/pts/\d+', '/dev/pts/N', x) for x in a]; b = [re.sub(r'/dev/pts/\d+', '/dev/pts/N', x) for x in b]
        d = [i for i in range(max(len(a), len(b))) if a[i:i + 1] != b[i:i + 1]]; bad += bool(d) or len(a) < 5; print(f'{n:9} YottaDB {len(a)} lines, ours {len(b)}, different {len(d)}')
        for i in d[:6]: print('   Y', (a[i:i + 1] or ['(nothing)'])[0][:150], '\n   O', (b[i:i + 1] or ['(nothing)'])[0][:150])
    print('ALL THE SAME' if not bad else f'{bad} parts differ')


def main():
    a = argparse.ArgumentParser(); a.add_argument('what', choices=['files', 'ydb', 'ours', 'session']); a.add_argument('--shared', action='store_true', help='also *.multi: several programs on one database'); a.add_argument('--cmd', default='target/m-cli/release/m.exe'); a = a.parse_args(); t = time.time()
    if a.what == 'files': files()
    elif a.what == 'ydb': subprocess.run(['wsl.exe', '-d', 'Ubuntu', '-e', 'nice', '-n', '19', 'bash'], input=(YDB % (WSLV, PARTS - 1)).lstrip().encode(), env=dict(os.environ, MSYS_NO_PATHCONV='1'))
    elif a.what == 'session': session(a.cmd, a.shared)
    else: ours(a.cmd)
    print('%.0f s' % (time.time() - t))


if __name__ == '__main__': main()
