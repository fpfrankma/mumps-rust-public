"""Number text and collation from YottaDB.
data/numtext.txt: s, +s, and whether s collates as a string by ]] , by a local's $ORDER and by a global's $ORDER.
data/order.txt:   a, b, a]]b, b]]a, local order, global order (1: a comes first, 2: b, 0: same node).
data/names.txt:   subscripts..., $NAME(^AB(...))."""
import random
from common import *

R = random.Random(21 + SEED)
MAX = '9' * 18 + '0' * 29
NUMTEXT = r'''NUMTEXT ;
 U $P:(WIDTH=1048576:NOWRAP) N L,S,M,I,A,X S M="%s"
 F  R L Q:$ZEOF  S @("S="_L) D ONE
 Q
ONE F I=1:1:4 W:I>1 "|" D PART W:I=4 !
 Q
PART N $ET S $ET="G ERR^NUMTEXT"
 I I=1 W S]]M Q
 I I=2 K X S X(S)=1,X(M)=1 W $O(X(M))=S Q
 I I=3 K ^X S ^X(M)=1,^X(S)=1 W $O(^X(M))=S Q
 W $ZWRITE(+S)
 Q
ERR W "E:",$P($P($ZS,",",3),"-",3) S $EC=""
 Q
''' % MAX
ORDER = r'''ORDER ;
 U $P:(WIDTH=1048576:NOWRAP) N L,A,B,X,I
 F  R L Q:$ZEOF  S @("A="_L) R L S @("B="_L) D ONE W !!
 Q
ONE F I=1:1:4 W:I>1 "|" D PART
 Q
PART N $ET S $ET="G ERR^ORDER"
 I I=1 W A]]B Q
 I I=2 W B]]A Q
 I I=3 K X S X(A)=1,X(B)=1 W $$FIRST($S(A=""!(B=""):$D(X("")),1:0),$O(X(""))) Q
 K ^X S ^X(A)=1,^X(B)=1 W $$FIRST($S(A=""!(B=""):$D(^X("")),1:0),$O(^X("")))
 Q
FIRST(E,O) I A=B Q 0
 I E Q $S(A="":1,1:2)
 Q $S(O=A:1,1:2)
ERR W "E:",$P($P($ZS,",",3),"-",3) S $EC=""
 Q
'''


def numstr():
    """Text that is, or nearly is, a number."""
    k = R.random()
    if k < .3:
        n = R.randrange(1, 23); s = str(R.randrange(10 ** (n - 1), 10 ** n))
        if R.random() < .5: p = R.randrange(0, n + 1); s = s[:p] + '.' + s[p:]
        if R.random() < .2: s = s + '0' * R.randrange(1, 6)
        if R.random() < .15: s = '0' * R.randrange(1, 3) + s
        return ('-' if R.random() < .4 else '') + s
    if k < .45:
        return ('-' if R.random() < .3 else '') + str(R.randrange(1, 10 ** R.randrange(1, 18))) + '0' * R.randrange(0, 47)
    if k < .55:
        return ('-' if R.random() < .3 else '') + R.choice(['.', '0.']) + '0' * R.randrange(0, 45) + str(R.randrange(1, 10 ** R.randrange(1, 19)))
    if k < .8:
        m = R.choice(['1', '0', '.5', '5.', '12.50', '-3', '--3', '+-7', '+4', '999999999999999999', '1234567890123456789', '.', '', '-', '0.0', '000', '00.001', '1.5.2'])
        return m + R.choice(['E', 'E', 'E', 'e', 'E+', 'E-', 'E ', 'EE', 'D']) + R.choice(['', '0', '1', '5', '05', '+3', '-3', '--3', '3.5', '18', '28', '29', '30', '43', '44', '45', '46', '47', '48', '60', '99', '100', '255', '256', '300', '65535', '65536', '99999', '4294967296', '99999999999999999999'])
    return ''.join(R.choice('0123456789.+-E 0011') for _ in range(R.randrange(0, 9)))


FIXED = ['', '0', '-0', '1', '-1', '+1', '01', '1.', '.1', '0.1', '.10', '-.1', '-0.1', '.', '-', '+', 'E', '1E1', ' 1', '1 ', '1\0', '\0', '\0\0', '\x01', '\xff', '\xff\xff', '\x00\xff', '\x00\x01', '\x01\x00', '\x01\x01', '\x02', 'A', 'a', 'A\0', 'A\x01', 'A\0B', 'AB', 'A\xff', 'A B', '"', '""', '$', '%', '9' * 18, '9' * 19, '1' + '0' * 17, '1' + '0' * 18, '1' + '0' * 46, '1' + '0' * 47, '9' * 18 + '0' * 28, MAX, '-' + MAX,
         '123456789012345678', '1234567890123456789', '1234567890123456780', '-123456789012345678', '.' + '0' * 42 + '1', '.' + '0' * 43 + '1', '.' + '0' * 42 + '123456789012345678', '-.' + '0' * 42 + '1', '.123456789012345678', '.1234567890123456789', '1.23456789012345678', '1.234567890123456789', '1000000', '999999', '999999.999', '1000000.001', '-1000000', '-999999.999']


def any_str():
    k = R.random()
    if k < .3: return R.choice(FIXED)
    if k < .6: return numstr()
    if k < .7: return str(R.randrange(-200, 200))
    return ''.join(R.choice('\0\x01\x02 !09AZaz~\x7f\x80\xfe\xff.-') for _ in range(R.randrange(0, 5)))


def neighbour(a):
    """Something that ought to sort close to `a`."""
    k = R.random()
    if k < .3 and a: return a[:-1]
    if k < .6: return a + R.choice(['0', '\0', '\x01', '\xff', '1', '.', ' '])
    if a and k < .8: return a[:-1] + chr((ord(a[-1]) + R.choice([-1, 1])) % 256)
    return ('-' + a) if a[:1] != '-' else a[1:]


if __name__ == '__main__':
    S = FIXED + [numstr() for _ in range(3500)]
    rows = []
    for s, a in zip(S, run('NUMTEXT', [mstr(s) for s in S], NUMTEXT)):
        c, l, g, n = a.split('|')
        rows.append((s, n if n.startswith('E:') else unzwrite(n), c, l, g))
    save('numtext.txt', rows)
    P = []
    for _ in range(4200):
        a = any_str(); P.append((a, neighbour(a) if R.random() < .4 else any_str()))
    A = run('ORDER', [mstr(x) for p in P for x in p], ORDER)[::2]
    save('order.txt', [(a, b, *r.split('|')) for (a, b), r in zip(P, A)])
    subs = [s for s in FIXED if s] + [any_str() for _ in range(3000)]
    N = [[R.choice(subs) for _ in range(R.choice([1, 1, 1, 2, 3]))] for _ in range(1500)]
    N += [[chr(c)] for c in range(256)] + [['a' + chr(c) + chr(c) + 'b'] for c in (0, 1, 10, 34, 127, 128, 200, 255)]
    A = ask_exprs(['$NA(^AB(' + ','.join(mstr(s) for s in n) + '))' for n in N])
    save('names.txt', [(*n, a if a.startswith('E:') else unzwrite(a)) for n, a in zip(N, A)])
