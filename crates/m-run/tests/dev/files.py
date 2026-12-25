"""Runs the programs of file_cases.py with our engine and compares with what YottaDB wrote (files/NAME.out).

  python files.py [--save] [names...]   --save asks YottaDB first. files/NAME.m is the program; {M} in it is the engine's command."""
import difflib, os, re, shutil, subprocess, sys, tempfile
os.environ['M_MESSAGES'] = '1'  # YottaDB compiled these routines when it ran them

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(HERE + '/../../../..'); sys.path.insert(0, ROOT + '/harness')
EXE = os.environ.get('M_EXE', ROOT + '/target/m-cli/debug/m.exe').replace('\\', '/')
TOOLS = r'''DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
'''


def program(cases, more=''):
    o = ['A ;', ' S $ZT=""'] + [f' D A{i}' for i in range(len(cases))] + [' Q']
    for i, c in enumerate(cases):
        o += [f'A{i} N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "{i}> ",!'] + [l if l[:3] in ('XX ', 'XY ') else ' ' + l for l in c] + [' U 0 Q']
    o.append('ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q')
    return '\n'.join(o) + '\n' + TOOLS + more


def tidy(b, d=None):
    """Folder names, process numbers ($KEY after opening a PIPE), socket handles, their numbers and ports differ from run to run."""
    b = re.sub(rb'h\d{13}\b', b'h<n>', b)
    for a, c in ((rb' DESC=\d+', b' DESC=<n>'), (rb'@\d{4,5} ', b'@<port> '), (rb' PORT=\d+', b' PORT=<port>'), (rb'(LISTENING\|[^|"]*\|)\d+', rb'\1<port>')): b = re.sub(a, c, b)
    b = re.sub(rb' k\d+ b', b' k<pid> b', b)
    if d: b = b.replace(d.replace('\\', '/').encode(), b'<D>')
    return re.sub(rb'/dev/shm/mq-\w+', b'<D>', b).replace(b'\r', b'')


def ours(name):
    d = os.path.realpath(tempfile.mkdtemp(prefix='mdev')); src = open(f'{HERE}/files/{name}.m').read().replace('{M}', EXE)
    os.mkdir(d + '/r'); open(d + '/r/A.m', 'w', newline='\n').write(src); open(d + '/.in', 'wb').write(b'in1\nin2\n')
    try:
        with open(d + '/.in', 'rb') as i:
            p = subprocess.run([EXE, '--routines', 'r', '-run', 'A'], cwd=d, stdin=i, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=50)
        return tidy(p.stdout, d)
    except subprocess.TimeoutExpired as e: return tidy((e.stdout or b'')[:100000], d) + b'[[time]]'
    finally: shutil.rmtree(d, ignore_errors=True)


def split(b):
    o, n = {}, -1
    for l in b.split(b'\n'):
        m = re.match(rb'(\d+)> ', l)
        if m: n = int(m[1])
        o.setdefault(n, []).append(repr(l)[2:-1][:400])
    return o


def main():
    from file_cases import CASES, SOCKET_TOOLS
    a = sys.argv[1:]; names = [x for x in a if x[0] != '-'] or list(CASES); os.makedirs(HERE + '/files', exist_ok=True); good = all_ = 0
    for n in names:
        if '--save' in a:
            import oracle
            src = program(CASES[n], SOCKET_TOOLS if n[:4] == 'sock' else ''); open(f'{HERE}/files/{n}.m', 'w', newline='\n').write(src)
            r = tidy(oracle.ask({'A': src.replace('{M}', 'yottadb')}, 'A', stdin=b'in1\nin2\n', timeout=45)); open(f'{HERE}/files/{n}.out', 'wb').write(r)
        w, o = split(open(f'{HERE}/files/{n}.out', 'rb').read()), split(ours(n))
        for i, c in enumerate(CASES[n]):
            all_ += 1
            if i in w and w[i] == o.get(i): good += 1; continue
            print(f'--- {n} {i}: ' + ' | '.join(c)); print('\n'.join('   ' + l for l in list(difflib.unified_diff(w.get(i, []), o.get(i, []), lineterm='', n=0))[2:14] if l[:2] != '@@'))
        if o.get(-1) != w.get(-1): print('before the first case:', o.get(-1))
    print(f'{good} of {all_} cases are the same')


if __name__ == '__main__': main()
