"""Arithmetic answers from YottaDB: data/arith.txt (a, b, then a+b a-b a*b a/b a\\b a#b a<b a>b a=b) and data/pow.txt (a, b, a**b)."""
import random
from common import *

PROG = r'''ARITH ;
 U $P:(WIDTH=1048576:NOWRAP) N L,A,B,I
 F  R L Q:$ZEOF  S A=$P(L,"|"),B=$P(L,"|",2) F I=1:1:9 W:I>1 "|" D ONE W:I=9 !
 Q
ONE N $ET S $ET="G ERR^ARITH"
 I I=1 W A+B Q
 I I=2 W A-B Q
 I I=3 W A*B Q
 I I=4 W A/B Q
 I I=5 W A\B Q
 I I=6 W A#B Q
 I I=7 W A<B Q
 I I=8 W A>B Q
 W A=B Q
ERR W "E:",$P($P($ZS,",",3),"-",3) S $EC=""
 Q
'''
POW = r'''POW ;
 U $P:(WIDTH=1048576:NOWRAP) N L,A,B
 F  R L Q:$ZEOF  S A=$P(L,"|"),B=$P(L,"|",2) D ONE W !
 Q
ONE N $ET S $ET="G ERR^POW"
 W A**B Q
ERR W "E:",$P($P($ZS,",",3),"-",3) S $EC=""
 Q
'''
R = random.Random(11 + SEED)


def text(m, e, neg=False):
    """m * 10**e in M's canonical text."""
    if m == 0: return '0'
    s = str(m)
    if e >= 0: s += '0' * e
    else:
        s = s.rjust(-e, '0'); s = (s[:e] + '.' + s[e:]).rstrip('0').rstrip('.')
    return ('-' if neg else '') + s


def mant(n):
    """An n-digit mantissa, often one with long runs."""
    k = R.random()
    if k < .5: return R.randrange(10 ** (n - 1), 10 ** n)
    if k < .6: return 10 ** n - 1
    if k < .7: return 10 ** (n - 1)
    if k < .8: return 10 ** (n - 1) + R.randrange(0, 10)
    if k < .9: return max(1, 10 ** n - R.randrange(1, 10))
    return int(str(R.randrange(1, 10)) * n)


def operand():
    k = R.random(); neg = R.random() < .35
    if k < .15: return text(R.randrange(0, 30), 0, neg)
    if k < .25: return text(R.randrange(0, 10 ** 7), -R.randrange(0, 5), neg)
    if k < .35: return text(R.choice([999999999, 1000000000, 999999, 1000000, 1000001, 999999999999, 10 ** 9 + 1, 10 ** 12, 10 ** 17, 10 ** 18 - 1]), -R.randrange(0, 7), neg)
    if k < .55: return text(mant(R.randrange(1, 19)), 0, neg)
    if k < .80: return text(mant(R.randrange(1, 19)), R.randrange(-24, 12), neg)
    if k < .90: return text(mant(18), R.randrange(-20, 3), neg)
    n = R.randrange(1, 19)
    if k < .95: return text(mant(n), 47 - n - R.randrange(0, 4), neg)
    return text(mant(n), -43 + R.randrange(0, 6), neg)


def near(a):
    """A number close to `a`, so that subtraction cancels."""
    neg = a[0] == '-'; s = a.lstrip('-'); i, _, f = s.partition('.')
    d = int(i + f or 0) + R.randrange(-12, 13)
    if d < 0: d = -d; neg = not neg
    return text(d if d < 10 ** 18 else d // 10, -len(f) if d < 10 ** 18 else 0, neg)


def pow_pairs():
    out = []
    base = ['0', '1', '2', '3', '5', '7', '9', '10', '99', '100', '.5', '.1', '1.1', '1.5', '.999', '1.0001', '12.5', '1234567', '123456789', '999999999999999999', '3.14159265358979323', '1000000', '999999.999']
    exp = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '10', '15', '16', '17', '20', '31', '32', '33', '62', '63', '64', '100', '127', '128', '141', '142', '143', '156', '157', '500', '1000', '1000000', '1000001', '.5', '.25', '.1', '1.5', '2.5', '.333333333333333333', '10.5', '100.5', '.000001', '1000000.5']
    for a in base:
        for b in exp:
            for sa in ('', '-'):
                for sb in ('', '-'):
                    if (a == '0' and sa) or (b == '0' and sb): continue
                    out.append((sa + a, sb + b))
    while len(out) < 6000:
        k = R.random()
        if k < .35: out.append((operand(), str(R.randrange(-12, 40))))
        elif k < .45: out.append((text(R.randrange(1, 2000), -R.randrange(0, 4), R.random() < .3), str(R.randrange(-50, 150))))
        elif k < .75: out.append((operand().lstrip('-'), text(R.randrange(1, 4000), -R.randrange(1, 4), R.random() < .4)))
        else: out.append((text(mant(R.randrange(1, 19)), -R.randrange(0, 18)), text(mant(R.randrange(1, 19)), -R.randrange(17, 20), R.random() < .4)))
    return out


if __name__ == '__main__':
    pairs = [(a, b) for a in ('0', '1', '-1', '.1', '999999999999999999', '1000000000000000000') for b in ('0', '1', '-1', '.1', '3', '999999999999999999')]
    while len(pairs) < 6000:
        a = operand(); pairs.append((a, near(a) if R.random() < .12 else operand()))
    # large by small: the quotient's fraction may lie past its 18th digit, which decides what \\ and # do
    while len(pairs) < 9000:
        pairs.append((text(mant(R.randrange(15, 19)), -R.choice([0, 0, 0, 1, 2, 9]), R.random() < .5), text(R.choice([R.randrange(1, 13), mant(R.randrange(1, 6)), 2 ** R.randrange(1, 40)]), -R.choice([0, 0, 0, 1, 2]), R.random() < .5)))
    ans = run('ARITH', [f'{a}|{b}' for a, b in pairs], PROG)
    save('arith.txt', [(a, b, *r.split('|')) for (a, b), r in zip(pairs, ans)])
    pairs = pow_pairs()
    save('pow.txt', [(a, b, r) for (a, b), r in zip(pairs, run('POW', [f'{a}|{b}' for a, b in pairs], POW))])
