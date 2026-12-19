"""Build a conservative source index for the manual review in PANICS.md."""
import csv
from pathlib import Path
import re

categories = {
    'index or slice': r'[\w)\]]\[|\.split_at\(|\.swap\(|\.copy_from_slice\(',
    'arithmetic': r'[-+*/%]|<<|>>|\.step_by\(|\.chunks|\.div_ceil\(',
    'assertion or extraction': r'\b(?:panic|assert|assert_eq|unreachable|todo)!|\.(?:expect|unwrap)\(',
    'allocation or growth': r'\b(?:vec!|format!|String::|Vec::)|\.(?:push|push_str|try_reserve_exact|extend_from_slice|to_vec|resize|collect)\(',
}

def argument(crate, module, function):
    if module == 'field':
        if function in ('from_decimal', 'decimal_fixed', 'write_decimal', 'to_decimal'):
            return 'Decimal and binary conversion'
        return 'Groth16 field' if crate == 'groth16' else 'Poseidon field'
    if module == 'prove':
        if function in ('evaluations','check','h_scalars','scalars','make_h','prove_with_threads'):
            return 'evaluations and scalars'
        if function in ('new','count','run','finish','assemble'):
            return 'queries'
        return 'JSON'
    if module == 'note':
        return 'tree' if function in ('new','path','root') else 'address, mint and path'
    if module == 'aes' and function in ('step','product','hash','open','authentic'):
        return 'GHASH'
    if module == 'scanner':
        if function in ('balance','hashes','encode'):
            return 'hashes, encode, balance'
        if function == 'decode':
            return 'decode'
        return 'frame and trial'
    return module+'.rs'

with Path('measurements/panic-sites.csv').open('w', newline='') as file:
    rows=csv.writer(file)
    rows.writerow(['module','line','function','candidates','PANICS.md topic','source'])
    for crate in ['groth16','poseidon','scan']:
        for path in sorted(Path(crate,'src').glob('*.rs')):
            if path.name == 'params.rs':  # literal arrays only
                continue
            function=''
            for i,line in enumerate(path.read_text().splitlines(),1):
                code=line.partition('//')[0].strip()
                if not code or code.startswith('#'):
                    continue
                match=re.search(r'\bfn (\w+)',code)
                if match:
                    function=match[1]
                candidate=code.replace('->','')
                hits=[label for label,pattern in categories.items() if re.search(pattern,candidate)]
                if hits:
                    topic=argument(crate,path.stem,function)
                    if path.stem=='aes' and function=='new' and i>250:
                        topic='GHASH'
                    rows.writerow([str(path),i,function,', '.join(hits),topic,code])
