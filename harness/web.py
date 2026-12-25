"""Runs shabiel's M-Web-Server (Apache-2.0, written in M) unchanged on YottaDB and on our engine, sends both the same requests and
compares the answers byte by byte. The server is fetched into reference/webserver and is not part of this repository.

  python harness/web.py --cmd target/m-cli/release/m.exe              the server alone
  python harness/web.py --cmd ... --vista                             on fresh copies of the two VistA databases of vista.py

Different by nature, and therefore masked: the Date line, process numbers, the folder of the web pages, and the name of the database file. To zip its
answers the server calls /bin/sh and gzip. Windows has neither, so there both sides are started with the server's own switch NOGZIP.
Unzipped, the server has a flaw of its own: behind an answer that it keeps in ^TMP it goes on with whatever comes next in ^TMP. That
holds process numbers and file names, so only the fact is compared, not the text.
On a busy PC two more things of the server show, on both engines: it waits one second for the program `date`, so the Date line can be empty, and
when the next thing in ^TMP belongs to another job that is just deleting it, it closes the connection without an answer (counted under "crowd").
"""
import argparse, glob, json, os, re, shutil, subprocess, sys, time
from base64 import b64encode
from concurrent.futures import ThreadPoolExecutor
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace('\\', '/'); V = (os.environ.get('VISTA_WORK') or ROOT + '/work/vista').replace('\\', '/')
SRC, COMMIT, PORT, NOGZIP = ROOT + '/reference/webserver/src', '6c7d140', 19080, '1' if os.name == 'nt' else ''
def wsl(p): return '/mnt/' + p[0].lower() + p[2:]


def fetch(to):
    """The routines exactly as they are in the repository, whatever Git does with line ends here."""
    if not os.path.exists(SRC): subprocess.run(['git', 'clone', '-q', 'https://github.com/shabiel/M-Web-Server.git', SRC], check=True)
    shutil.rmtree(to, ignore_errors=True); os.makedirs(to + '/r'); os.makedirs(to + '/home/sub')
    names = subprocess.run(['git', '-C', SRC, 'ls-tree', '-r', '--name-only', COMMIT, 'src'], capture_output=True, text=True, check=True).stdout.split()
    for n in names:
        if n.endswith('.m'): open(f'{to}/r/{os.path.basename(n)}', 'wb').write(subprocess.run(['git', '-C', SRC, 'show', f'{COMMIT}:{n}'], capture_output=True, check=True).stdout)
    shutil.copy(ROOT + '/harness/web/ZZWEB.m', to + '/r')
    page = b'<!DOCTYPE html>\n<html>\n<body><h1>A page</h1></body>\n</html>\n'
    for n, b in {'index.htm': page, 'page.html': page, 'sub/style.css': b'body { color: red }\r\n' * 400, 'empty.txt': b'', 'bytes.png': bytes(range(256)) * 41, 'noend.js': b'let a = 1;', 'odd': b'\n\n\n'}.items():
        open(f'{to}/home/{n}', 'wb').write(b)


def ask(m, path, body='', head=(), http='HTTP/1.1'):
    if isinstance(body, str): body = body.encode()
    size = [f'Content-Length: {len(body)}'] if body else []
    return '\r\n'.join([f'{m} {path} {http}', 'Host: localhost', *head, *size]) + '\r\n\r\n' + body.decode('latin-1')


def cases(codes=None):
    out = []
    def add(name, *send, **more): out.append(dict(name=name, send=list(send), **more))
    def get(p, **k): add('GET ' + p, ask('GET', p), crowd=p not in ('/', '/glo', '/test/utf8/get') and 'error' not in p and 'ping' not in p.lower(), **k)
    J = ('Content-Type: application/json',)
    for p in ['/', '/ping', '/test/xml', '/test/empty', '/test/customerror', '/test/error', '/test/utf8/get?foo=bar', '/test/utf8/get', '/test/utf8/get?foo=%E7%9B%B4%E6%8E%A5', '/big', '/glo', '/num/123', '/num/123456',
              '/num/abc', '/%25webapi/x%20y/z?q=1&r=a%2Bb', '/r/%25weburl', '/r/%25webapi', '/r/NOSUCH', '/page.html', '/sub/style.css', '/empty.txt', '/bytes.png', '/noend.js', '/odd', '/nothing', '/no/such/thing', '/PING', '/ping/', '//ping', '/ping?a=1&a=2&=3&b']: get(p)
    add('HEAD /ping', ask('HEAD', '/ping'), head=True); add('HEAD /page.html', ask('HEAD', '/page.html'), head=True)
    add('OPTIONS /r/x', ask('OPTIONS', '/r/kbbotest.m'))
    add('DELETE', ask('DELETE', '/ping')); add('unknown method', ask('BREW', '/ping'))
    add('POST json', ask('POST', '/test/post', '{ "random" : "12345", "n": [1, 2.50, -3e4, true, null, {"a": {}}], "u": "\\u00e9\\n\\"x\\"" } ', J))
    add('POST bad json', ask('POST', '/test/post', '{"a": [1, 2', J)); add('POST form', ask('POST', '/test/post', 'a=1&b=two+words&c=%41%zz')); add('POST nothing', ask('POST', '/test/post'))
    add('POST utf8', ask('POST', '/test/utf8/post?foo=%E7%9B%B4%E6%8E%A5', '{"直接": "人人生而自由"}', J))
    add('POST in parts', *[p for p in re.findall(r'[\s\S]{1,17}', ask('POST', '/test/post', '{"part": "' + 'x' * 200 + '"}', J))], pause=.01)
    add('POST long', ask('POST', '/test/post', '{"long": "' + 'abcdefghij' * 9000 + '"}', J)); add('POST many', ask('POST', '/test/post', json.dumps({f'k{i}': [i, str(i) * 3] for i in range(700)}), J))
    add('three on one connection', ask('GET', '/ping'), ask('GET', '/num/12'), ask('GET', '/test/customerror'), answers=3, pause=.05)
    add('two at once', ask('GET', '/ping') + ask('GET', '/page.html'), answers=2)
    add('POST, then GET', ask('POST', '/test/post', '{"a": 1}', J) + ask('GET', '/ping'), answers=2)
    add('close', ask('GET', '/ping', head=['Connection: close'])); add('HTTP/1.0', ask('GET', '/ping', http='HTTP/1.0'))
    add('headers', ask('GET', '/ping', head=['X-Long: ' + 'v' * 3000, 'accept: */*', 'Odd', 'Empty:', 'Colon: a:b:c']))
    for p in ['/ping', '/big', '/bytes.png', '/test/xml', '/test/empty', '/r/%25webapi']: add('gzip ' + p, ask('GET', p, head=['Accept-Encoding: gzip, deflate']))
    if codes:
        auth = 'Authorization: Basic ' + b64encode(':'.join(codes).encode()).decode(); no = 'Authorization: Basic ' + b64encode(b'WRONG99:WRONG99!').decode()
        for p in ['/fileman/200/.5', '/fileman/200/1/.01', '/fileman/4/1', '/fileman/5/1', '/fileman/5/1/.01', '/fileman/5/1/1', '/fileman/5/B', '/fileman/5/B/M', '/fileman/80/5', '/fileman/50.68/1', '/fileman/9.4/5', '/fileman/19/9', '/fileman/19/9/3.5', '/fileman/2/1',
                  '/fileman/5/99999', '/fileman/99999/1', '/fileman/5/1/99', '/fileman/11/B', '/fileman/1/B/A', '/r/DIQ', '/r/XUS']: get(p)
        for n, h in [('without a name', ()), ('wrong codes', (no,)), ('signed on', (auth,))]:
            add('private, ' + n, ask('GET', '/private/5/1', head=h))
            for r, b in [('ORWU%20NEWPERS', '["A","1"]'), ('XUS%20INTRO%20MSG', ''), ('ORWU%20DT', '["NOW-1"]'), ('NO%20SUCH', '[]'), ('ORWU%20NEWPERS', '["A"')]: add(f'rpc {r} {b}, {n}', ask('POST', '/rpc/' + r, b, J + h))
            add('rpc2, ' + n, ask('POST', '/rpc2/ORWU%20NEWPERS', 'start=A&direction=1', h))
    if codes: out += [dict(c, name='again: ' + c['name'], crowd=False) for c in out if 'wrong codes' in c['name']] + [dict(c, name='locked out: ' + c['name']) for c in out if c['name'].startswith('private')]
    return out


def masked(answers, home, head_only):
    out = []
    for a in answers:
        head, _, body = a.partition('\r\n\r\n'); size = re.search(r'Content-Length: (\d+)', head)
        right = not size or not body or int(size.group(1)) == len(body)
        head = re.sub(r'(?m)^Date: (\w{3}, \d\d \w{3} \d{4} \d\d:\d\d:\d\d GMT)?(?=\r?$)', 'Date: D', head)
        b = re.sub(r'(status": *"|\$JOB=)\d+ ', r'\1N ', body); gone = head_only and re.search(r'json|html', head)  # process numbers are not all of the same length
        b = re.sub(r'database file: [^,]*?(m|mumps)\.dat', 'database file: <file>', b)
        for h in (home, home.replace('/', '\\/')): b = b.replace(h, '<home>')
        if b != body or gone: head = re.sub(r'(Content-Length: )\d+', r'\1N', head)
        out.append((head + '\n\n' + b).replace('\r', '\\r') + ('' if right else '\n<the length is wrong>'))
    return out


THEIRS = r'''
M=~/mrust; W=%(w)s; S=/dev/shm/mrust-web; rm -rf $S; mkdir -p $S/o $S/home/sub; cp -r $W/r $S/; cp -r $W/home/. $S/home/; cd $S
export ydb_dist=$M/yottadb gtm_dist=$M/yottadb ydb_lct_stdnull=1 ydb_tmp=/tmp TERM=xterm LC_ALL=C PATH=$M/yottadb:/usr/bin:/bin WEBHOME=$S/home/ WEBPORT=%(port)d WEBNOGZIP=%(nogzip)s
if [ -n "%(vista)s" ]; then  V=$M/vista; cp $V/db/m.dat $V/w/m.dat; cp %(root)s/harness/vista-sessions/ZZ*.m $V/l/; cd $V/w; export ydb_gbldir=$V/w/m.gld ydb_routines="$S/o($S/r) $V/lo($V/l) $V/o($V/r) $M/yottadb/libyottadbutil.so"
else cp -r $M/base/. $S/; export ydb_gbldir=$S/m.gld ydb_routines="$S/o($S/r) $M/yottadb/libyottadbutil.so"; fi
(cd $S/o; yottadb $S/r/*.m > /dev/null 2>&1)
[ -n "%(vista)s" ] && mupip rundown -region '*' > /dev/null 2>&1
yottadb -run %(setup)s^ZZWEB < $W/answers.txt > $W/setup.ydb 2>&1; yottadb -run START^ZZWEB < /dev/null > /dev/null 2>&1
python3 $W/client.py %(port)d $W/cases.json > $S/out.json 2> $S/err; cat $S/err; cp $S/out.json $W/ydb.json
yottadb -run STOP^ZZWEB < /dev/null; sleep 1; yottadb -run LEFT^ZZWEB < /dev/null > $W/left.ydb 2>&1; cd /; rm -rf $S
'''


def main():
    a = argparse.ArgumentParser(); a.add_argument('--cmd', default='target/m-cli/release/m.exe'); a.add_argument('--vista', action='store_true'); a.add_argument('-v', action='store_true', help='show every answer'); a = a.parse_args()
    t = time.time(); w = ROOT + '/work/web/' + ('vista' if a.vista else 'plain'); m = os.path.abspath(a.cmd); fetch(w); shutil.copy(ROOT + '/harness/web/client.py', w)
    codes = open(V + '/user.txt').read().split()[:2] if a.vista else None; cs = cases(codes)
    json.dump(cs, open(w + '/cases.json', 'w')); open(w + '/answers.txt', 'w', newline='\n').write(typed := ('\n'.join(codes) + '\n' if codes else '') + 'Y\n' * 12); setup = 'VISTA' if a.vista else 'PLAIN'; said = {}

    def theirs():
        script = THEIRS % dict(w=wsl(w), port=PORT, nogzip=NOGZIP, root=wsl(ROOT), vista='1' if a.vista else '', setup=setup)
        said['ydb'] = subprocess.run(['wsl.exe', '-d', 'Ubuntu', '-e', 'bash'], input=script.encode(), env=dict(os.environ, MSYS_NO_PATHCONV='1'), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=400).stdout.decode(errors='replace')

    def ours():
        db = V + '/w/db' if a.vista else w + '/db'; routines = f'{w}/r' + (f';{V}/l;{V}/r' if a.vista else '') + f';{ROOT}/mlib'
        if a.vista:
            for p in glob.glob(db + '/*'): os.remove(p)
            for p in glob.glob(V + '/db/*'): shutil.copy(p, db)
            for p in glob.glob(ROOT + '/harness/vista-sessions/ZZ*.m'): shutil.copy(p, V + '/l')
        env = dict(os.environ, WEBHOME=w + '/home/', WEBPORT=str(PORT + 1), WEBNOGZIP=NOGZIP); run = lambda tag, inp=None: subprocess.run([m, '--db', db, '--routines', routines, '-run', tag + '^ZZWEB'], cwd=w, env=env, input=inp, stdin=subprocess.DEVNULL if inp is None else None, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=200).stdout
        open(w + '/setup.ours', 'wb').write(run(setup, typed.encode())); q = subprocess.Popen([m, '--db', db, '--routines', routines, '-run', 'START^ZZWEB'], cwd=w, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)  # runs as long as its jobs
        c = subprocess.run([sys.executable, w + '/client.py', str(PORT + 1), w + '/cases.json'], stdout=open(w + '/ours.json', 'wb'), stderr=subprocess.PIPE, timeout=300)
        said['ours'] = c.stderr.decode() + run('STOP').decode(errors='replace')
        try: q.wait(30)
        except subprocess.TimeoutExpired: q.kill(); said['ours'] += ' the server did not stop'
        open(w + '/left.ours', 'wb').write(run('LEFT'))
    with ThreadPoolExecutor(2) as ex: [f.result() for f in (ex.submit(theirs), ex.submit(ours))]
    if not all(os.path.getsize(f'{w}/{n}.json') for n in ('ydb', 'ours')): sys.exit(f'a client ended early: {said}')
    y, o = (json.load(open(f'{w}/{n}.json')) for n in ('ydb', 'ours')); hide = lambda s: s if not codes else s.replace(codes[0], '<access>').replace(codes[1], '<verify>')
    homes = '/dev/shm/mrust-web/home/', w + '/home/'; bad = 0; good = 0
    for c in cs:
        p, q = (masked(e[c['name']], h, c.get('head')) for e, h in zip((y, o), homes)); n = c.get('answers', 1); p, q = (x[:n] + ['<and more>'] * (len(x) > n) for x in (p, q)); same = p == q; bad += not same; good += same and p[0].startswith('HTTP/1.1 2')
        if not same or a.v: print(('= ' if same else '! ') + c['name']); [print('   Y', repr(hide(x))[:700]) for x in p]; [] if same else [print('   O', repr(hide(x))[:700]) for x in q]
    print('crowd:', y['crowd'][0], '|', o['crowd'][0]); bad += y['crowd'] != o['crowd'] or ' 0 answers' not in o['crowd'][0]
    for who, r in ('YottaDB', y), ('ours', o):
        for name, alone, crowd, left in r['unlike'][:9]: print(f'  {who} {name}\n    alone ', repr(hide(str(alone)))[:400], '\n    crowd ', repr(hide(str(crowd)))[:400], repr(hide(left))[:200])
    for n in ('setup', 'left'):
        p, q = (re.sub(r'\.\.\.[^.]+(\.{8,})', r'...PLEASE WAIT\1', open(f'{w}/{n}.{e}', encoding='latin-1', newline='').read().replace('\r', '').replace(h, '<home>')).split('\n') for e, h in zip(('ydb', 'ours'), homes))
        d = [i for i in range(max(len(p), len(q))) if p[i:i + 1] != q[i:i + 1]]; bad += bool(d); print(f'{n}: {len(p)} lines, different {len(d)}'); [print('   Y', p[i:i + 1], '\n   O', q[i:i + 1]) for i in d[:5]]
    print('said:', {k: hide(v.strip()) for k, v in said.items()}); print(f'{len(cs)} requests, {good} answered with 2xx by both. ' + ('ALL THE SAME' if not bad else f'{bad} parts differ') + f', {time.time() - t:.0f} s'); sys.exit(bool(bad))


main()
