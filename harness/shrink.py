"""Make random programs smaller while YottaDB and our engine still disagree about them.

  python harness/shrink.py work/fuzz/T4242001411.m [...] [--cmd "target/m-cli/release/m.exe"] [--skip FNNAMENEG] [--rounds 40]

Takes programs that harness/fuzz.py kept. Every round asks both engines about all smaller versions at once and goes on with the
smallest that still differs. --skip leaves out versions where our output has that text (a bug that is known already).
"""
import argparse, os, re, sys, time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fuzz, oracle


def spans(s):
    """Pieces of a line that can go: whole words between blanks, arguments between commas, parentheses with what is in them."""
    q = False; open_ = []; cuts = [0]; out = []
    for i, c in enumerate(s):
        if c == '"': q = not q
        elif q: continue
        elif c == '(': open_.append(i)
        elif c == ')' and open_: out.append((open_.pop(), i + 1))
        elif c == ' ' and not open_: cuts.append(i + 1)
    cuts.append(len(s) + 1); w = list(zip(cuts, cuts[1:])); out += [(a, b) for a, b in w] + [(w[i][0], w[i + 1][1]) for i in range(len(w) - 1)]
    return [(a, min(b, len(s))) for a, b in out if b > a]


ENDS = re.compile(r'F I\d+=(?:\d:1:\d|3:-1:1|1,2,"x"|\.5:\.5:2|0:2:4,9)(?= )')  # loops that end; a smaller program must not run for ever
TOKEN = re.compile(r'"(?:[^"]|"")*"|\$?[%A-Za-z][A-Za-z0-9]*|\d*\.?\d+(?:E-?\d+)?|\]\]|\*\*|.')


def smaller(src):
    L = src.rstrip('\n').split('\n'); out = set()
    def add(M): out.add('\n'.join(M) + '\n')
    n = len(L)
    for k in (n // 2, n // 4, 3, 2, 1):
        for i in range(4, n - k + 1) if k else (): add(L[:i] + L[i + k:])
    for i in range(4, n):
        s = L[i]; head = re.match(r'(\w*(\([^)]*\))? ?(\. ?)*)', s).end(); body = s[head:]
        for a, b in spans(body):
            for new in ('', '1', '""', 'X') if body[a:a + 1] == '(' else ('',): add(L[:i] + [s[:head] + body[:a] + new + body[b:]] + L[i + 1:])
            if body[a:a + 1] == '(': add(L[:i] + [s[:head] + body[:a] + body[a + 1:b - 1] + body[b:]] + L[i + 1:])
        t = TOKEN.findall(body)
        for k in (1, 2, 3, 4):
            for j in range(len(t) - k + 1): add(L[:i] + [s[:head] + ''.join(t[:j] + t[j + k:])] + L[i + 1:])
    out.discard(src); return sorted((x for x in out if x.split('\n')[:4] == L[:4] and not re.search(r'(?<![\w$^%])F[ :]', ENDS.sub('', re.sub(r'""', '', x)))), key=len)


def differs(cases, cmd, skip):
    names = ['T%d' % (i + 1) for i in range(len(cases))]; files = {n: re.sub(r'^T\d+', n, c) for n, c in zip(names, cases)}
    parts = [names[i:i + 400] for i in range(0, len(names), 400)]
    def theirs(c): return fuzz.split(oracle.ask({'FUZZ': fuzz.FUZZ, **{x: files[x] for x in c}}, 'FUZZ', stdin=('\n'.join(c) + '\n\n').encode(), timeout=15))
    with ThreadPoolExecutor(4) as ex: y = {k: v for d in ex.map(theirs, parts) for k, v in d.items()}
    o = fuzz.ours(cmd, {**files, 'FUZZ': fuzz.FUZZ}, names, timeout=15)
    return [(n in y and n in o and y[n] != o[n] and not (skip and skip.encode() in o[n]) and b'STOPPED' not in o[n], y.get(n, b''), o.get(n, b'')) for n in names]


def main():
    a = argparse.ArgumentParser(); a.add_argument('files', nargs='+'); a.add_argument('--cmd', default='target/m-cli/release/m.exe'); a.add_argument('--skip', default='')
    a.add_argument('--rounds', type=int, default=40); a.add_argument('--each', type=int, default=250); a.add_argument('--seconds', type=int, default=60); a = a.parse_args(); t0 = time.time()
    cur = {f: open(f, encoding='latin-1').read() for f in a.files}; done = set(); last = dict(zip(cur, differs(list(cur.values()), a.cmd, a.skip)))
    for f in list(cur):
        if not last[f][0]: print(f, 'gives the same output now'); done.add(f)
    skip = {f: 0 for f in cur}
    for _ in range(a.rounds):
        todo = [f for f in cur if f not in done]
        if not todo or time.time() - t0 > a.seconds: break
        c = {f: smaller(cur[f])[skip[f]:skip[f] + a.each] for f in todo}; flat = [(f, s) for f in todo for s in c[f]]; r = differs([s for _, s in flat], a.cmd, a.skip)
        hit = {}
        for (f, s), x in zip(flat, r):
            if x[0] and f not in hit: hit[f] = s; last[f] = x
        print('round', _ + 1, '%.0f s,' % (time.time() - t0), len(flat), 'asked, sizes', *(len(hit.get(f, cur[f])) for f in todo), file=sys.stderr, flush=True)
        for f in todo:
            if f in hit: cur[f] = hit[f]; skip[f] = 0
            elif len(c[f]) < a.each: done.add(f)
            else: skip[f] += a.each
    for f in cur:
        if last[f][0]:
            y, o = last[f][1:]; print('=====', os.path.basename(f), '' if f in done else '(not finished)'); print('\n'.join(cur[f].rstrip('\n').split('\n')[3:])); print('  YottaDB', y.decode('latin-1')[:300].replace('\n', ' / ')); print('  ours   ', o.decode('latin-1')[:300].replace('\n', ' / '))
    print('%.0f s' % (time.time() - t0))


if __name__ == '__main__': main()
