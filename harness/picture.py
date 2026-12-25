"""Shows what a terminal of 24 x 80 has on its screen after the output in a file (or up to byte N of it):

  python harness/picture.py OUT [N]
  python harness/picture.py OUT --marks FILE [FROM [TO]]     one picture for each line typed (session.py --marks), before it was typed; after
                                                                       the first only the lines that changed

Knows the escape sequences that VistA's C-VT100 uses. Unknown ones are listed at the end instead of being ignored in silence.
"""
import re, sys


def picture(b, rows=24, cols=80):
    s = [[' '] * cols for _ in range(rows)]; r = c = 0; top, bot = 0, rows - 1; odd = {}; save = (0, 0); at = 0
    def up(): s.pop(top); s.insert(bot, [' '] * cols)
    def down(): s.pop(bot); s.insert(top, [' '] * cols)
    for m in re.finditer(r'\x1b\[([?0-9;]*)([@-~])|\x1b[()#]([0-9A-B])|\x1b([^\[])|([\x00-\x1f])|([^\x00-\x1f\x1b]+)', b.decode('latin-1')):
        a, k, g, e, ctl, txt = m.groups()
        if txt:
            for ch in txt:
                if c >= cols:
                    c = 0; r += 1
                    if r > bot: r = bot; up()
                s[r][c] = ch; c += 1
        elif ctl:
            if ctl == '\n':
                if r == bot: up()
                else: r = min(r + 1, rows - 1)
            elif ctl == '\r': c = 0
            elif ctl == '\b': c = max(0, c - 1)
            elif ctl == '\t': c = min(cols - 1, c // 8 * 8 + 8)
            elif ctl == '\f': s = [[' '] * cols for _ in range(rows)]; r = c = 0
        elif k:
            if a.startswith('?') or k == 'm': continue
            n = [int(x or 0) for x in a.split(';')]; p = max(n[0], 1); c = min(c, cols - 1)
            if k in 'Hf': r, c = min(max(n[0], 1), rows) - 1, min(max((n + [1])[1] if len(n) > 1 else 1, 1), cols) - 1
            elif k == 'A': r = max(0, r - p)
            elif k == 'B': r = min(rows - 1, r + p)
            elif k == 'C': c = min(cols - 1, c + p)
            elif k == 'D': c = max(0, c - p)
            elif k == 'K':
                lo, hi = {0: (c, cols), 1: (0, c + 1), 2: (0, cols)}[n[0]]; s[r][lo:hi] = [' '] * (hi - lo)
            elif k == 'J':
                if n[0] == 2: s = [[' '] * cols for _ in range(rows)]
                elif n[0] == 0: s[r][c:] = [' '] * (cols - c); s[r + 1:] = [[' '] * cols for _ in range(rows - r - 1)]
                else: s[:r] = [[' '] * cols for _ in range(r)]; s[r][:c + 1] = [' '] * (c + 1)
            elif k == 'r': top, bot = p - 1, (n[1] if len(n) > 1 and n[1] else rows) - 1; r = c = 0
            elif k == 'L':
                for _ in range(p): s.pop(bot); s.insert(r, [' '] * cols)
            elif k == 'M':
                for _ in range(p): s.pop(r); s.insert(bot, [' '] * cols)
            elif k == 'P': s[r] = s[r][:c] + s[r][c + p:] + [' '] * min(p, cols - c)
            elif k == '@': s[r] = (s[r][:c] + [' '] * p + s[r][c:])[:cols]
            else: odd[m.group(0)] = odd.get(m.group(0), 0) + 1
        elif e:
            if e == 'M': (down() if r == top else None); r = r if r == top else max(0, r - 1)
            elif e == 'D': (up() if r == bot else None); r = r if r == bot else min(rows - 1, r + 1)
            elif e == '7': save = (r, c)
            elif e == '8': r, c = save
            elif e not in '=>': odd[m.group(0)] = odd.get(m.group(0), 0) + 1
    return [''.join(x).rstrip() for x in s], (r + 1, c + 1), odd


def show(b, title='', old=None):
    s, at, odd = picture(b)
    if old is not None:
        print('--', title, '-- cursor', at); [print(f'{i + 1:2}|{l}') for i, l in enumerate(s) if l != old[i]]; return s
    print('+' + (' ' + title + ' ' if title else '').center(80, '-') + '+'); [print('|' + l.ljust(80) + '|') for l in s]
    print('+' + '-' * 80 + '+', 'cursor', at, {k.replace('\x1b', '<ESC>'): v for k, v in odd.items()} or ''); return s


def main():
    a = sys.argv[1:]; b = open(a[0], 'rb').read()
    if '--marks' not in a: show(b[:int(a[1])] if len(a) > 1 else b); return
    i = a.index('--marks'); m = [l.rstrip('\n').split('\t', 1) for l in open(a[i + 1], encoding='utf-8')]; lo, hi = (int(x) for x in (a[i + 2:] + ['1', str(len(m))][len(a[i + 2:]):]))
    old = None
    for n, (at, what) in list(enumerate(m, 1))[lo - 1:hi]: old = show(b[:int(at)], f'{n}: before {what}'[:70], old)


if __name__ == '__main__': main()
