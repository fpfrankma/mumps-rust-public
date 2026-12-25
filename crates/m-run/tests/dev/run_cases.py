"""How the program starts, ends and treats a principal device that is not a terminal.

  python run_cases.py [--save]    plays CASES with our engine and compares; --save asks YottaDB first.

runs/routines.txt and runs/cases.txt hold what crates/m-cli/tests/devices.rs needs: name, arguments, standard input, exit code
and output (standard error included, the folder's name as <D>), one case per line, separated by tabs; \\n and \\xNN stand for other characters."""
import os, re, shutil, subprocess, sys, tempfile
os.environ['M_MESSAGES'] = '1'  # YottaDB compiled these routines when it ran them

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(HERE + '/../../../..'); sys.path.insert(0, ROOT + '/harness')
EXE = os.environ.get('M_EXE', ROOT + '/target/m-cli/debug/m.exe')
R = {
 'B': 'B ;\n S $ET="W $ZS,! H"\n R X W "1:",$ZEOF,! R X W "2:",$ZEOF,!\n Q\n',
 'C': 'C ;\n R X W "1:",$ZEOF,! U 0 R X W "2:",$ZEOF,!\n',
 'D': 'D ;\n W "abc" R X W X,1/0 W "z"\n',
 'E': 'E ;\n W $ZCMDLINE,"|",$P,"|",$I,"|",$ZMODE,"|",$ZEOF,!\n ZHALT 7\nX W "x"\n W $ZCMDLINE,"y" S A=1/0\nY W "last"\n',
 'H': 'H ;\n U 0:EXCEPTION="W ""ex"",$ZS,! H"\n R X W "1:",$ZEOF,! R X W "2:",$ZEOF,!\n ',
 'HA': 'HA ;\n W "abc"\n H\n', 'PG': 'PG ;\n W "a",#,"b",#,!,#\n', 'PH': 'PH ;\n W "a",#,"b",#,!,"abc"\n',
 'ET': 'ET ;\n S $ET="W $ZS,! H" W "abc",A\n',
 'G': 'G ;\n F  R X Q:$ZEOF  W X,"|",$X,"|",$Y,"|",$ZWRITE($KEY),"|",$ZWRITE($ZB),"|",$ZA,"|",$ZEOF,"|",$DEVICE,"|",$T,!\n W X,"|",$X,"|",$ZWRITE($KEY),$ZA,$DEVICE\n U 0 R X\n',
 'G1': 'G1 ;\n F I=1:1:4 R X#2 W X,"|",$X,"|",$ZWRITE($KEY),"|",$T,!\n R *X W X,! R *X:0 W X,$T,! R X:0 W X,$T,!\n',
 'I': 'I ;\n S A=5 W "x" B  W "y",!\n',
 'K': 'K ;\n S $ZT="W ""zt"",! ZG 1:XX" W A\n Q\nXX W "xx",! ZHALT 3\n',
 'L': 'L ;\n W $J("",32760),"abcdefghijklmnop",!\n W $X,!\n ZSHOW "D"\n U $P:WIDTH=20 W $J("",25),"x",!\n',
 'W': 'W ;\n U $P:NOWRAP W $J("x",40000),! W $X," ",$Y,! W "a",$C(13),"b",$C(8),"c",$C(9),"d",$X,! W ?5,"e",*65,*7,$X,!\n',
 'Z': 'Z ;\n ZHALT 300\n', 'ZN': 'ZN ;\n ZHALT 256\n', 'ZM': 'ZM ;\n ZHALT -1\n',
}
CASES = [
 ('eof-1', '-run B', b''), ('eof-2', '-run C', b''), ('eof-3', '-run D', b''), ('eof-4', '-run H', b''), ('eof-5', '-run D', b'in'),
 ('args', "-run E a 'b c' d", b''), ('args-none', '-run E', b''), ('args-offset', '-run X+1^E q', b''), ('error', '-run X^E  a   b', b''), ('last-line', '-run Y^E', b''),
 ('no-routine', '-run NOSUCH', b''), ('no-label', '-run Q^E', b''), ('halt-column', '-run HA', b''), ('pages', '-run PG', b''), ('pages-column', '-run PH', b''),
 ('etrap', '-run ET', b''), ('ztrap', '-run K', b''), ('lines', '-run G', b'a\nb'), ('lines-cr', '-run G', b'a\r\nb\tc\r\n\n'), ('counts', '-run G1', b'abc\nd\nefgh\nx\n'),
 ('break', '-run I', b'W A,!\nZC\nW 5'), ('width', '-run L', b''), ('nowrap', '-run W', b''),
 ('zhalt-300', '-run Z', b''), ('zhalt-256', '-run ZN', b''), ('zhalt-neg', '-run ZM', b''),
 ('direct', '-direct', b'W 1\nW 2,!\nD ^PG\nW 3,!\n'), ('direct-error', '-direct', b'W 1\nS A=1\nW 1/0\nW "ab" W 1/0\nZHALT 4\nW 3,!'), ('direct-halt', '-direct', b'W 1\nH\nW 3\n'),
 ('direct-read', '-direct', b'R X W "<",X,">"\nabc\nW X\n'), ('direct-empty', '-direct', b''), ('direct-loop', '-direct', b'F I=1:1:3 W I,!\n\n ; note\nW $ZLEVEL\n'),
]

import prompt_cases
R.update(prompt_cases.R); CASES += [(n, '-direct', '\n'.join(q + ['']).encode()) for n, q in prompt_cases.CASES]


def esc(b): return ''.join(chr(c) if 32 <= c < 127 and c != 92 else '\\n' if c == 10 else '\\x%02x' % c for c in b)


def ydb():
    import oracle
    q = lambda b: ''.join('\\%03o' % c for c in b)
    l = [f"printf '{q(i)}' | env -u ydb_etrap yottadb {a} 2>&1; echo \"@@$?@@\"" for _, a, i in CASES]
    src = 'A ;\n' + ''.join(' ZSY "%s"\n' % x.replace('"', '""') for x in l) + ' Q\n'
    parts = re.split(rb'@@(\d+)@@\n', oracle.ask(dict(R, A=src), 'A', timeout=50))
    return [(int(c), re.sub(rb'/dev/shm/mq-[0-9a-f]+', b'<D>', o)) for c, o in zip(parts[1::2], parts[0::2])]


def ours():
    d = tempfile.mkdtemp(prefix='mdev'); out = []
    import shlex
    for n, s in R.items(): open(f'{d}/{n}.m', 'w', newline='\n').write(s)
    for _, a, i in CASES:
        try: p = subprocess.run([EXE] + shlex.split(a), input=i, cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=3)
        except subprocess.TimeoutExpired as e: out.append(("time", (e.stdout or b"")[:300])); continue
        out.append((p.returncode & 255 if p.returncode & 255 else p.returncode and 255, p.stdout.replace(d.replace('\\', '/').encode(), b'<D>')))
    shutil.rmtree(d, ignore_errors=True); return out


def main():
    f = HERE + '/runs/cases.txt'; os.makedirs(HERE + '/runs', exist_ok=True)
    if '--save' in sys.argv:
        open(HERE + '/runs/routines.txt', 'w', newline='\n').write(''.join(f'{n}\t{esc(s.encode())}\n' for n, s in R.items()))
        r = ydb(); assert len(r) == len(CASES)
        open(f, 'w', newline='\n').write(''.join(f'{n}\t{a}\t{esc(i)}\t{c}\t{esc(o)}\n' for (n, a, i), (c, o) in zip(CASES, r)))
    want = [l.split('\t') for l in open(f).read().split('\n')[:-1]]; ok = 0
    for w, (c, o) in zip(want, ours()):
        if [str(c), esc(o)] == w[3:]: ok += 1; continue
        print(f'--- {w[0]}: {w[1]}   exit YottaDB {w[3]} ours {c}'); x, y = w[4].split('\\n'), esc(o).split('\\n')
        for i in range(max(len(x), len(y))):
            u, v = (x[i] if i < len(x) else '(nothing)'), (y[i] if i < len(y) else '(nothing)')
            if u != v: print('  ydb  ', u[:200]); print('  ours ', v[:200])
    print(f'{ok} of {len(want)} runs are the same')


if __name__ == '__main__': main()
