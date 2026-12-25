"""Asks YottaDB on a pseudo-terminal what it writes for a typed scenario. Runs ptyrun.py in WSL; see there for the format."""
import json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))


def text(v): return v.decode('latin-1') if isinstance(v, bytes) else v


def run(scenarios, timeout=120):
    js = [dict(s, files={n: text(x) for n, x in s.get('files', {}).items()}, steps=[[k, text(v)] for k, v in s['steps']]) for s in scenarios]
    here = HERE.replace('\\', '/'); here = '/mnt/' + here[0].lower() + here[2:]
    p = subprocess.run(['wsl.exe', '-d', 'Ubuntu', '-e', 'nice', '-n', '19', 'python3', here + '/ptyrun.py'], input=json.dumps(js).encode(),
                       capture_output=True, timeout=timeout)
    if p.stderr: sys.stderr.write(p.stderr.decode(errors='replace')[-2000:])
    return [x.encode('latin-1') for x in json.loads(p.stdout)]
