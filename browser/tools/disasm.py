"""Decode the linked Rattle image with GNU binutils."""
import re
import subprocess
from collections import Counter
from pathlib import Path

def decode(path):
    dump = subprocess.check_output(['objdump', '-d', '-z', '-Mintel', '--no-show-raw-insn', path], text=True)
    names, code = {}, {}
    for line in dump.splitlines():
        if m := re.fullmatch(r'([0-9a-f]+) <(.+)>:', line):
            start = int(m[1], 16)
            if start in names: raise ValueError(f"duplicate address {start:x}")
            names[start] = m[2]
            body = code[start] = []
        elif m := re.match(r'\s+([0-9a-f]+):\s+(\S+)\s*(.*)', line):
            addr, op, text = int(m[1],16), m[2], m[3]
            if '[rip' in text:
                absolute = text.split('# ')[1].split()[0]
                text = re.sub(r'\[rip[^\]]*\]', '[0x'+absolute+']', text)
            args = text.split('#')[0].split(' <')[0].strip()
            body.append((addr,op,args.split(',') if args else []))
        elif line.strip() and not ('file format' in line or line.startswith('Disassembly of section ')):
            raise ValueError('undecoded objdump line: '+line)
    return names, code

def selected(names):
    return {a for a,n in names.items() if n in ('driver::entry','driver::prepare','driver::number','driver::fuzz') or n.startswith('wisp_')}

if __name__ == '__main__':
    import sys
    names, code = decode(Path('out') / sys.argv[1])
    keep = selected(names)
    stats, external = Counter(), Counter()
    for a in sorted(keep):
        for pc,op,args in code[a]:
            stats[op]+=1
            if op=='call' or op.startswith('j'):
                try:
                    dest = int(args[0],16)
                except ValueError:
                    external['indirect '+str(args)] += 1
                    continue
                if dest in names and dest not in keep:
                    external[names[dest]]+=1
            if op in sys.argv[2:]:
                print(hex(pc),op,*args)
    print(len(keep),stats,external)
