"""Asks YottaDB the questions in LOCKQ.m and saves the answers: python crates/m-store/tests/data/ask_locks.py"""
import os, sys
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, '..', '..', '..', '..', 'harness'))
from oracle import ask
src = {'LOCKQ': open(os.path.join(here, 'LOCKQ.m'), 'rb').read()}
parts = sys.argv[1:] or ['LOCKQ', 'TWO^LOCKQ', 'FAIR^LOCKQ', 'SELF^LOCKQ', 'TIMES^LOCKQ', 'MANY^LOCKQ', 'NEG^LOCKQ']
out = b''
for p in parts:
    r = b'-- ' + p.encode() + b'\n' + ask(src, p, timeout=25)
    sys.stdout.buffer.write(r); sys.stdout.flush(); out += r
if not sys.argv[1:]: open(os.path.join(here, 'locks.txt'), 'wb').write(out)
