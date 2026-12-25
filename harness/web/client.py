"""Sends the same requests to a web server and prints the answers in a form that can be compared. client.py PORT CASES.json"""
import json, re, socket, sys, time
port, cases = int(sys.argv[1]), json.load(open(sys.argv[2], encoding='utf-8'))
def one(c, out):
    s = None
    for _ in range(100):
        try: s = socket.create_connection(('127.0.0.1', port), 20); break
        except OSError: time.sleep(.1)
    if s is None: return b'NO CONNECTION'
    s.settimeout(20)
    got = b''
    try:
        for part in c['send']: s.sendall(part.encode('latin-1')); time.sleep(c.get('pause', 0))
        for _ in range(c.get('answers', 1)):
            while b'\r\n\r\n' not in got: 
                b = s.recv(65536)
                if not b: return got + b'<closed>'
                got += b
            head, rest = got.split(b'\r\n\r\n', 1)
            n = int(re.search(rb'(?i)content-length: (\d+)', head).group(1)) if b'ength' in head and not c.get('head') else 0
            while len(rest) < n:
                b = s.recv(65536)
                if not b: return got + b'<closed>'
                rest += b
            body = rest[:n]
            out.append(head + b'\r\n\r\n' + body); got = rest[n:]
    except TimeoutError: return got + b'<no answer in 20 s>'
    except ConnectionError as e: return got + b'<%s>' % type(e).__name__.encode()
    s.close(); return got
res = {}
for c in cases:
    out = []; left = one(c, out); res[c['name']] = [b.decode('latin-1') for b in out] + ([left.decode('latin-1')] if left else [])
# Eight clients at the same time, each on its own connections: every one must get what a single client gets.
from concurrent.futures import ThreadPoolExecutor
same = [c for c in cases if c.get('crowd')]
unlike = []
def client(n):
    plain = lambda bs: [re.sub(rb'(?m)^Date.*$', b'', b).decode('latin-1') for b in bs]; wrong = 0
    for c in same[n:] + same[:n]:
        out = []; left = one(c, out); alone = plain(a.encode('latin-1') for a in res[c['name']][:max(len(out), c.get('answers', 1))])  # without what may follow the last answer
        if plain(out) != alone: wrong += 1; unlike.append([c['name'], alone, plain(out), left.decode('latin-1')])
    return wrong
with ThreadPoolExecutor(8) as ex: res['crowd'] = [f'{8 * len(same)} requests by 8 clients at once, {sum(ex.map(client, range(8)))} answers unlike the first']
res['unlike'] = unlike
json.dump(res, sys.stdout)
