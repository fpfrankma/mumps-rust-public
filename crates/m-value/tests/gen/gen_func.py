"""Function answers from YottaDB. data/func.txt: function, arguments..., answer. An optional argument left out is `-`."""
import random
from common import *

R = random.Random(31 + SEED)
AB = 'abca,b;ab '


def word(n=9, chars=AB): return ''.join(R.choice(chars) for _ in range(R.randrange(0, n)))


def pos(n=8):
    k = R.random()
    if k < .8: return str(R.randrange(-2, n))
    if k < .9: return R.choice(['0', '-1', '1.9', '2.5', '-.5', '.9', '', 'x', '2x', '1E1', '-3.7'])
    return R.choice(['99', '1000', '2147483647', '2147483648', '4294967297', '99999999999', '999999999999999999999', '-99999999999', '-2147483648', '-2147483647', '-2147483646', '-2147483645'])


def number():
    k = R.random(); s = '-' if R.random() < .4 else ''
    if k < .25: return s + R.choice(['0', '.5', '.05', '.005', '.4', '.45', '.044', '1.5', '2.5', '9.5', '99.95', '999.995', '.995', '1234.5', '999999.5', '1000', '999', '100', '.0000001'])
    if k < .6: return s + str(R.randrange(0, 10 ** R.randrange(1, 10))) + R.choice(['', '.' + str(R.randrange(0, 10 ** R.randrange(1, 9)))])
    if k < .7: return s + str(R.randrange(10 ** 17, 10 ** 18)) + R.choice(['', '0', '5', '000', '0' * 28])
    if k < .8:
        d = str(R.randrange(10 ** 17, 10 ** 18)); p = R.randrange(0, 18); return s + (d[:p] + '.' + d[p:]).rstrip('.')
    if k < .85: return s + '.' + '0' * R.randrange(0, 43) + str(R.randrange(1, 100))
    if k < .9: return R.choice(['', 'abc', '12abc', '1E3', '--5', '1E46', '1E-43', '999999999999999999', '.999999999999999999', '007', '1E47'])
    return s + '9' * R.randrange(1, 10) + '.' + '9' * R.randrange(1, 9) + R.choice(['', '4', '5'])


def decimals():
    k = R.random()
    if k < .85: return str(R.randrange(0, 6))
    return R.choice(['', '-1', '1.9', '-.5', '10', '17', '18', '19', '25', '43', '50', '100', 'x', '1048500', '1048510', '1048511', '1048580', '99999999999'])


def name():
    k = R.random()
    env = R.choice(['', '', '', '^', '^', '^|"e"|', '^["a"]', '^["a","b"]', '^|"e""f"|', '^||', '^|1|', '^|X|', '^[""]', '|"e"|', '^|$C(65)|', '^|"a"_$C(1)|', '^["a","b","c"]', '^|"a","b"|', '^|-1|', '^[1,2]', '^|01|', '^|1]', '^[1.'])
    base = R.choice(['X', 'X', 'AB1', '%', '%Z', 'x', 'X' * 31, 'X' * 32, 'X' * 40, '1X', 'X.Y', '', 'X_Y', 'X%', '%%', '$X', 'X1A'])
    if R.random() < .7: base = 'X'
    n = R.choice([0, 1, 1, 2, 3])
    sub = lambda: R.choice(['1', '-1', '0', '-0', '.5', '0.5', '1.50', '01', '1E3', '999999999999999999', '1234567890123456789', '"a"', '"a"', '"a,b"', '"a""b"', '""', '"1"', '"01"', '"("', '")"', '$C(1)', '$C(1,2)', '$C(1)_"a"', '"a"_$C(1)', '"a"_$C(1)_"b"', '"a"_"b"', '$C(1)_$C(2)', '$c(9)', '$CHAR(9)', '$ZCH(9)', '$ZCHAR(9)', '$ZC(9)', '$C()', '$C(-1)', '$C(256)', '$C(300)', '$C(01)', '$C(1,)', '$C(1.5)', '$C("a")', 'X', '1 ', ' 1', '"a', 'a"', '+1', '1+1', '"a"_', '', '1.', '$C(65)', '$C(0)', '$CH(9)', '$A(1)', '-.5', '--1', '1e3', '1.05', '0.', '.', '-', '1.5.2', '12345678901234567890123', '$ZCHA(1)', '$C(1)_$C(2)_"a"'])
    s = env + base
    if n: s += '(' + ','.join(sub() for _ in range(n)) + ')'
    if R.random() < .05: s += R.choice([')', ' ', '(', '()', '(1)', ','])
    if R.random() < .03: s = s[:-1]
    return s


def cases():
    for _ in range(700):
        yield ('extract', word(), pos(), pos()), lambda a, b, c: f'$E({a},{b},{c})'
        yield ('piece', word(12), R.choice([',', 'a', 'ab', 'b', ';', '', 'aa', 'abc']), pos(6), pos(6)), lambda a, b, c, d: f'$P({a},{b},{c},{d})'
        yield ('set_piece', word(12), R.choice([',', 'a', 'ab', 'b', ';', '', 'aa', 'abc']), pos(6), pos(6), word(3)), lambda a, b, c, d, v: f'{a},$P(R,{b},{c},{d})={v}'
        yield ('set_extract', word(), pos(), pos(), word(4)), lambda a, b, c, v: f'{a},$E(R,{b},{c})={v}'
        yield ('find', word(12, 'aab,'), word(4, 'aab,'), pos(14)), lambda a, b, c: f'$F({a},{b},{c})'
        yield ('translate', word(12), word(5), word(5)), lambda a, b, c: f'$TR({a},{b},{c})'
        yield ('qlength', name()), lambda a: f'$QL({a})'
        yield ('qsubscript', name(), str(R.choice([-2, -1, 0, 1, 1, 1, 2, 3, 4, '1.9', '-.9', '', 99]))), lambda a, b: f'$QS({a},{b})'
    for _ in range(1300):
        f = ''.join(R.choice('+-,TPtp.') for _ in range(R.choice([0, 1, 1, 1, 2, 2, 3]))) if R.random() < .95 else word(3, '+-,TPxE 0')
        d = decimals() if R.random() < .6 else '-'
        yield ('fnumber', number(), f, d), lambda a, b, c: f'$FN({a},{b}' + (')' if c == '"-"' else f',{c})')
        d = decimals() if R.random() < .75 else '-'
        w = R.choice(['0', '5', '12', '30', '-3', '2.9', '', 'x']) if R.random() < .97 else R.choice(['1048504', '1048510', '1048576', '1048577', '99999999999'])
        yield ('justify', number() if R.random() < .85 else word(), w, d), lambda a, b, c: f'$J({a},{b}' + (')' if c == '"-"' else f',{c})')
    for _ in range(300):
        yield ('ascii', word(), pos()), lambda a, b: f'$A({a},{b})'
        yield ('pieces', word(12), R.choice([',', 'a', 'ab', 'b', ';', '', 'aa'])), lambda a, b: f'$L({a},{b})'
        yield ('reverse', word(14, 'ab\0\xffz')), lambda a: f'$RE({a})'
        c = [R.choice(['65', '0', '255', '256', '-1', '97', '1.9', '-.5', '', 'x', '99999999999', '128', '44']) for _ in range(R.randrange(1, 5))]
        yield ('chars', *c), lambda *a: '$C(' + ','.join(a) + ')'


if __name__ == '__main__':
    C = list(cases()); A = ask_exprs([f(*(mstr(x) for x in c[1:])) for c, f in C]); rows = []
    for (c, _), a in zip(C, A):
        rows.append((*c, a if a.startswith(('E:', 'length ')) else unzwrite(a)))
    save('func.txt', rows)
