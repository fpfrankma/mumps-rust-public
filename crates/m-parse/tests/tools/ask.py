"""Ask YottaDB about single lines: what the compiler says and what happens when the line runs.

ask_lines(lines) -> list of (compile errors [(col, mnemonic)], output bytes or None)
A case is one string (one line without its leading space) or a list of lines. Saved answers are used by the tests.
"""
import os, re, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '..', 'harness'))
import oracle

# A few damaged lines put YottaDB's compiler into an endless loop, where it ignores the polite signal of `timeout`. The
# kernel's limit on processor time always works.
SECONDS = 30
SETUP = oracle.SETUP


def ask(files, run, seconds=None):
    oracle.SETUP = SETUP + 'ulimit -t %d\n' % (seconds or SECONDS)
    try: return oracle.ask(files, run, timeout=300)
    finally: oracle.SETUP = SETUP

ERR = re.compile(rb'At column (\d+), line (\d+), source module (\S+)\r?\n%YDB-[EWIF]-(\w+)')
ANY = re.compile(rb'%YDB-[EWIF]-(\w+)')


def errors(raw):
    """[(module, line, col, mnemonic)] of a compile listing. A message without a position gets line 0."""
    out = []
    # Errors in calls come first and their place follows
    raw = re.sub(rb'(%YDB-E-(?:FMLLST|ACTLST)\w+, [^\n]*\n)%YDB-I-SRCLOC, (\s*At column[^\n]*\n)', rb'\2\1', raw)
    for m in ERR.finditer(raw):
        out.append((os.path.basename(m.group(3).decode('latin-1')), int(m.group(2)), int(m.group(1)), m.group(4).decode()))
    return out


def compile_lines(lines, chunk=60, seconds=None):
    """Compile only. Every case is one full source line. Returns a list of [(col, mnemonic)] per line, or None for a line
    that crashes YottaDB's compiler or never lets it end (there are some). Small modules, because it stops listing after 127 errors in one."""
    lines = [x if isinstance(x, bytes) else x.encode('latin-1') for x in lines]
    res = [None] * len(lines)
    todo = [range(k, min(k + chunk, len(lines))) for k in range(0, len(lines), chunk)]
    while todo:
        files = {'C%d' % n: b'ZZZZZZZC ;\n' + b'\n'.join(lines[i] for i in r) + b'\n' for n, r in enumerate(todo)}
        names = list(files)
        files['ZGO'] = 'ZGO ;\n' + ''.join(' ZCOMPILE "%s.m" W "<<DONE %s>>",!\n' % (n, n) for n in names) + ' Q\n'
        raw = ask(files, 'ZGO', seconds)
        done = {int(n) for n in re.findall(rb'<<DONE C(\d+)>>', raw)}
        for n in done:
            for i in todo[n]: res[i] = []
        for mod, ln, col, e in errors(raw):
            n = int(mod[1:-2]) if mod.startswith('C') else -1
            if n in done and ln >= 2: res[todo[n][ln - 2]].append((max(col, 1), e))
        # It died in the first module that is not done: try the lines of that one alone, and go on with the others.
        left = [n for n in range(len(todo)) if n not in done]
        if not left: break
        bad = todo[left[0]]
        todo = ([range(i, i + 1) for i in bad] if len(bad) > 1 else []) + [todo[n] for n in left[1:]]
    return res


def run_cases(cases, seconds=None):
    """Each case runs under its own error trap. Returns (compile errors by (line in case, col, name), output)."""
    out = ['ORACLE ;', ' N I F I=1:1:%d W "<<",I,">>" D @("L"_I)' % len(cases), ' W "<<END>>" Q']; where = {}
    for i, c in enumerate(cases):
        out += ['L%d N $ET S $ET="W ""ERR "",$P($ZS,"","",2),"" "",$P($P($ZS,"","",3),""-"",3),"" "",$ECODE,! S $EC="""" Q"' % (i + 1)]
        body = [c] if isinstance(c, str) else c
        for k, l in enumerate(body):
            out.append(l if l[:1] in ' \t' or (not isinstance(c, str) and re.match(r'[%A-Za-z0-9]+[ (\t]', l) and k) else ' ' + l); where[len(out)] = (i, k)
        out.append(' Q')
    raw = ask({'ORACLE': '\n'.join(out) + '\n'}, 'ORACLE', seconds)
    ce = [[] for _ in cases]
    for mod, ln, col, e in errors(raw):
        if ln in where: ce[where[ln][0]].append((where[ln][1], col, e))
    parts = re.split(rb'<<(\d+|END)>>', raw); o = [None] * len(cases)
    for k in range(1, len(parts) - 1, 2):
        if parts[k] != b'END': o[int(parts[k]) - 1] = parts[k + 1]
    return list(zip(ce, o)), raw


if __name__ == '__main__':
    cs = [l.rstrip('\n') for l in open(sys.argv[1], encoding='latin-1') if l.strip()] if len(sys.argv) == 2 else sys.argv[2:]
    cs = [c.split('\\n') if '\\n' in c else c for c in cs]
    r, raw = run_cases(cs)
    if all(o is None for _, o in r): print(raw[-3000:].decode('latin-1'))
    for c, (ce, o) in zip(cs, r): print(c, '\n      ', ce, '\n      ', None if o is None else o.decode('latin-1'))
