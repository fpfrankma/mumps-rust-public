"""Pattern answers from YottaDB. data/pattern.txt: string, pattern, 1 or 0 or the error."""
import random
from common import *

R = random.Random(41 + SEED)


def rep(tight=False):
    k = R.random()
    if k < .45: return str(R.choice([1, 1, 1, 2, 2, 3, 0, 4]))
    if k < .75: return '.'
    if k < .85: return f'{R.randrange(0, 3)}.'
    if k < .92: return f'.{R.randrange(0, 5)}'
    a = R.randrange(0, 4); return f'{a}.{a + R.randrange(0, 4) if R.random() < .97 else 0}'


def atom(depth=0):
    k = R.random()
    if k < .62:
        c = ''.join(R.sample('ANPULEC', R.choice([1, 1, 1, 2]))); return rep() + (c.lower() if R.random() < .15 else c)
    if k < .85 or depth > 2: return rep() + '"' + R.choice(['a', 'b', 'ab', 'aa', 'aba', '1', '-', '', '""', 'A', 'abab', ' ']) + '"'
    return rep() + '(' + ','.join(pattern(depth + 1, R.choice([1, 1, 2])) for _ in range(R.choice([1, 2, 2, 3]))) + ')'


def pattern(depth=0, n=None): return ''.join(atom(depth) for _ in range(n or R.choice([1, 2, 2, 3, 3, 4, 5])))


def sample(p):
    """A string that has a chance to match `p`, by walking its text."""
    import re
    out = ''; i = 0
    while i < len(p):
        m = re.match(r'(\d*)(\.?)(\d*)', p[i:]); i += m.end()
        lo = int(m[1] or 0); hi = (int(m[3]) if m[3] else lo + 3) if m[2] else lo
        n = R.randrange(lo, max(lo, hi) + 1)
        if i >= len(p): break
        if p[i] == '"':
            m = re.match(r'"((?:[^"]|"")*)"', p[i:]); i += m.end(); out += m[1].replace('""', '"') * n
        elif p[i] == '(':
            d = 0; j = i; cuts = [i]; q = False
            while True:
                if p[j] == '"': q = not q
                elif not q:
                    if p[j] == '(': d += 1
                    elif p[j] == ')':
                        d -= 1
                        if d == 0: break
                    elif p[j] == ',' and d == 1: cuts.append(j)
                j += 1
            cuts.append(j); alts = [p[a + 1:b] for a, b in zip(cuts, cuts[1:])]
            for _ in range(n): out += sample(R.choice(alts))
            i = j + 1
        else:
            m = re.match(r'[A-Za-z]+', p[i:])
            if not m: break
            i += m.end()
            for _ in range(n): out += {'A': 'aZb', 'N': '019', 'P': ' -"', 'U': 'AB', 'L': 'ab', 'E': 'a1-\xe9', 'C': '\0\t'}[R.choice(m[0].upper())][R.randrange(0, 2)]
    return out


REAL = ['1N.N', '1.3N', '1.N', '3N1"-"2N1"-"4N', '1A.AN', '1.2N1"/"1.2N1"/"2.4N', '.N1".".2N', '1.8UN', '1"^"1.8UN', '1(1"Y",1"N",1"y",1"n").E', '.E1"a".E1"a".E', '1.E', '1U.7UN', '7N', '7N1"."1.6N', '1"-".N', '.1"-"1.N', '.1"-".N.1".".N', '.1(1"+",1"-")1.N.1(1"."1.N)', '1P.E', '.E1C.E', '1.15N.1".".2N', '3.30UNP', '.ANP', '1(1A,1"%").AN']
REALS = ['', '0', '7', '12', '123', '1234', '123-45-6789', '12/25/2026', '1/2/99', 'A1', 'ABC123', '3261224', '3261224.1530', 'Yes', 'no', 'maybe', '^DPT', '-5', '-5.25', '+.5', '.', '1.', '%ZIS', '$X', 'banana', 'aa', 'a\tb', 'Smith,John', 'ABCDEFGH', 'ABCDEFGHI', ' ', '123.45', 'a' * 40]
BAD = ['', 'A', '1', '1.', '.', '1Y', '1Z', '1AY', '2.1A', '1"a', '1()', '1(1A', '1(1A,)', '1(,1A)', '1(A)', "1'N", "'1N", '1A)', '1A 1N', '1.2.3A', '1..A', '(1A)', '1(1A', '1((1A))', '1"a""', '1A1', '1A.', '99999999999A', '1.99999999999A', '1A"b"', '1A+1', '1A_1', '1(1A)N', '1"a"N', '1(1A 1N)', '1 A', '1(1A;1N)']

if __name__ == '__main__':
    C = [(s, p) for p in REAL for s in REALS]
    # what follows a complete pattern on the line is not the pattern's business, so these go through @
    C += [(s, p) for p in BAD for s in ('', 'a', 'a1')]
    while len(C) < 9000:
        p = pattern(); k = R.random()
        s = sample(p) if k < .75 else ''.join(R.choice('aabAB1 -\t"') for _ in range(R.randrange(0, 9)))
        if k < .25 and s: i = R.randrange(len(s)); s = s[:i] + R.choice(['', 'a', '1', '-', 'x']) + s[i + 1:]
        C.append((s[:24], p))  # YottaDB itself can need minutes for a long string
    # Repeated groups against strings of every length: YottaDB forgets the length of some (see pattern.rs)
    one = ['2L', '3"a"', '2"aa"', '3.4L', '2.L', '1(2L)', '2(1L)', '1L1L', '2L2.L', '1"a"2"a"', '2L1""', '2L0N', '2L,3N', '2.3(2L)', '3.4(1L)', '2E', '2(1L1L)']
    for inner in one + [f'{a}({b})' for a in ('1.', '.', '2', '1.2') for b in one[:9]]:
        for outer in ('.', '1.', '2.', '2', '1.2', '.2', '3.3', '0.'):
            p = f'{outer}({inner})' + R.choice(['', '', '', '1L', '.N', '1"a"', '1E', '1U'])
            C += [('a' * n, p) for n in range(0, 14)]
    # one string against every code, byte by byte
    C += [(chr(c), '1' + k) for k in 'ACELNPU' for c in range(256)]
    A = ask_exprs([f'{mstr(s)}?@{mstr(p)}' for s, p in C])
    save('pattern.txt', [(s, p, a) for (s, p), a in zip(C, A)])
