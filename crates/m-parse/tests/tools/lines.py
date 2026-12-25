"""Ask YottaDB's compiler about every line of tests/data/lines.txt, and about every command, function and special variable
with every shape below. Writes tests/data/lines-ydb.tsv: the errors (`column:MNEMONIC`, `-` for none) and the line.

  python crates/m-parse/tests/tools/lines.py
"""
import os, re
from ask import compile_lines

DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'data')
FUNCTION = '''() (1) (A) (^A) (A(1)) (@A) (1,1) (A,1) (^A,1) (A(1),1) (@A,1) (A,1,1) (A,1,1,1) (A,1,1,1,1) (A,1,1,1,1,1) (A,1,1,1,1,1,1)
(A,) (A,,1) (,1) (A,1,) (A,,1,1) (A,1,,1) (A,1,1,) (A,1,,1,1) (A,1,1,,1) (.A) (A,.A) (A,A) (A,B,C) (*A) ("A") ("A",1) (A:1)
(A:1,1:2) (A^B) (,) (,,) (,,,) ("E") ("Z",1,1) (1 (A( (A" )'''.split()
VARIABLE = ['S $%s=1', 'N $%s', 'S $P($%s,1)=1', 'K $%s', 'N ($%s)', 'R $%s', 'M $%s=A', 'S ($%s,A)=1', 'S $E($%s)=1', 'W $%s', 'N $%s(1)', 'S A=1,$%s=2']
COMMAND = '''| | 1| A| ^A| @A| "A"| $$A| A,B| 1,2| A:1| A:1,B:2| ^A:1| A=1| @A=1| A=1,B=2| (A)| (A,B)| (A)=1| *A| *1| *| !| #| ?1| ^A(1)| A(1)
| A(1):1| A^B| A+1^B| ^B(1)| A^B(1)| A^B(1):1| A^B:1| A^B::1| A^B:(X):1| A:B| 1:2| 1:2:3| 1:(2)| 1:(A=1:B):1| 1:(A:B):1:"X"| 1::1
| 1:::"X"| +A| -A| +A,-B| +^A:1| A:B:C| 0:A^B| "A":B| "A":B:C| ():A=1| ():SERIAL| *:SERIAL| ():(S:T="B")| I=1:1:2| I=1:1| I=1,2,3
| INTO| INTO:"A"| OVER| $X| $X=1| $ZT| $ZT="A"| A,,B| ,A| A,| @A:1| @A@(1)| @A^B| A^@B| @A,@B| .A| "A",A| A:@B| 1:1:"A"| A#1| A#1:1
| *A:1| A(1:2)| A(*)| A?1"B"| ?1"A"| -1| $T| (A,@B)| (^A)| (A(1))|:1|:1 A|: A|:A,B|:@A A| 1_2| 1=1| 1=1,2=2| A=1:1| A=B,C| :A| @A:@B
| @A,1| /A| /A(1)| !!?1,"A"| !"A"| *A=B| *A(1)=B|(A)|;A|  ;A|  A|  S A=1| $&A.B(1)| &A.B(1)| ^|A|B| ^|A|B(1)=1| A(.B)| ^A(.B,1)| @A(1)
| @A@(1)=2| A(1,2)=^(3)| ^(1)| ^A(1,*)| ^A(1:2,?1N)| ?1"A"(1)| -A^B| -*| A^B:"W 1":2'''.replace('\n', '')


def names(kind):
    """Full names, from the lists of accepted words: those that no longer accepted word begins with."""
    words = [w for f in ('words.txt', 'long-words.txt') for r in open(os.path.join(DATA, f)) if r.startswith(kind + ' known') for w in r.split()[2:]]
    return sorted(w for w in set(words) if not any(o != w and o.startswith(w) for o in words))


lines = open(os.path.join(DATA, 'lines.txt'), encoding='latin-1').read().split('\n')[:-1]
lines += [f' {c}{s}' for c in names('C') for s in re.split(r'\|(?=[ :(;]|$)', COMMAND)[1:]]
lines += [f' W ${f}{s}' for f in names('F') for s in FUNCTION]
lines += [' ' + s % v for v in names('V') for s in VARIABLE]
lines = list(dict.fromkeys(lines))
DROP = {'DUPLICATENEW', 'DONOBLOCK', 'LITNONGRAPH', 'BLKTOODEEP', 'FALLINTOFLST'}
with open(os.path.join(DATA, 'lines-ydb.tsv'), 'w', encoding='latin-1', newline='\n') as f:
    n = crash = 0
    labels = [l for l in lines if l[0] not in ' \t']  # one to a module, or they would be the same label twice
    lines = [l for l in lines if l[0] in ' \t']
    for l, e in zip(labels + lines, compile_lines(labels, 1, 4) + compile_lines(lines, 40, 4)):
        if e is None: crash += 1; continue
        n += 1
        f.write((' '.join('%d:%s' % x for x in sorted(e) if x[1] not in DROP) or '-') + '\t' + l + '\n')
print(n, 'lines,', crash, 'more crash the compiler')
