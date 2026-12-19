"""Reject unimplemented x86 forms, including uses of unmodelled live state."""
import re

ARITY = {}
for count,ops in enumerate((
    'ret int3 ud2 vzeroupper',
    'call jmp je jne jl jb jbe ja jae setb setne push pop not neg inc dec div bswap',
    'mov movabs movzx vmovups vmovq vmovsd lea vpbroadcastq bt shl shr test or xor and blsr cmp sub add sbb adc cmovb cmove cmovae tzcnt',
    'vxorps vpshufd mulx shlx shrx',
)):
    ARITY.update(dict.fromkeys(ops.split(),(count,)))
ARITY['imul']=(2,3)
USES={'a':'cz','be':'cz','l':'l','ne':'z','e':'z','b':'c','ae':'c'}
FLAGS=set('czl')

def require(ok,detail):
    if not ok:
        raise ValueError(detail)

def validate(body,aliases,width):
    # A backwards fixed point also covers consumers beyond branch joins.
    facts={}
    live={pc:set() for pc,_,_ in body}
    for i,(pc,k,a) in enumerate(body):
        where=f'{pc:x}: {k} {a}'
        require(len(a) in ARITY.get(k,()),where)
        if k=='call' or k.startswith('j'):
            require(re.fullmatch('[a-f0-9]+',a[0]),where)
        else:
            for v in a:
                if v in aliases or re.fullmatch(r'0x[0-9a-f]+|[0-9]+',v):
                    continue
                require(re.fullmatch(r'(?:(?:BYTE|WORD|DWORD|QWORD|XMMWORD|YMMWORD) PTR )?\[(?:0x[0-9a-f]+|r[a-z0-9]+(?:\*[1248])?(?:\+r[a-z0-9]+\*[1248])?(?:[+-]0x[0-9a-f]+)?)\]',v),where)
        if k in ('shl','shr'):
            require(a[1].startswith('0x') and 0<int(a[1],0)<width(a[0]),where)
        if k=='bt':
            require(a[0] in aliases,where)
        if k=='vxorps':
            require(a[1]==a[2],where)
        if k=='vpshufd':
            require(width(a[0])==128 and a[2]=='0x44',where)
        if k=='vmovsd':
            require(width(a[0])==64 and width(a[1])==128,where)
        if k in ('mulx','push','pop','bswap','tzcnt'):
            require(width(a[0])==64,where)
        if k in ('pop','push'):
            require(a[0] in aliases and a[0]!='rsp',where)
        if k=='div':
            require(width(a[0]) in (32,64),where)
        if k in ('shrx','shlx'):
            require(width(a[0]) in (32,64),where)
        if k=='imul' and len(a)==3:
            require(a[2].startswith('0x'),where)
        uses=set()
        if k in ('adc','sbb'): uses.add('c')
        if k.startswith(('j','set','cmov')) and k!='jmp':
            uses.update(USES[re.sub('^(j|set|cmov)','',k)])
        writes=set()
        invalid=set()
        if k=='cmp': writes=FLAGS
        elif k in ('or','xor','test','and','neg','sub','add','sbb','adc','blsr','tzcnt'):
            writes=set('cz')
            invalid={'l'}
        elif k in ('inc','dec'):
            writes={'z'}
            invalid={'l'}
        elif k in ('shl','shr'):
            writes={'z'}
            invalid=set('cl')
        elif k=='bt':
            writes={'c'}
            invalid={'l'}
        elif k in ('imul','div','call'): invalid=FLAGS
        # Model each AVX destination as a full definition (VEX-encoded
        # XMM writes also clear the upper half). Reject vector ABI edges.
        if k=='call':
            invalid=invalid|{f'ymm{i}' for i in range(16)}
        if k.startswith('v') and a:
            if k!='vxorps':
                uses.update(aliases[v][0] for v in a[1:] if v in aliases and width(v)>=128)
            if a[0] in aliases and width(a[0])>=128:
                writes={aliases[a[0]][0]}
        successors=[]
        if k not in ('ret','ud2','int3','jmp') and i+1<len(body):
            successors.append(body[i+1][0])
        if k.startswith('j') and int(a[0],16) in live:
            successors.append(int(a[0],16))
        facts[pc]=uses,writes,invalid,successors
    changed=True
    after={}
    while changed:
        changed=False
        for pc,k,a in reversed(body):
            uses,writes,invalid,succ=facts[pc]
            out=set().union(*(live[x] for x in succ))
            require(not out & invalid, f'{pc:x}: unmodelled live state {out & invalid} after {k}')
            after[pc]=out
            new=uses|(out-writes)
            if new!=live[pc]:
                live[pc]=new
                changed=True
    require(not live[body[0][0]],'incoming flags or vectors at '+hex(body[0][0]))
    return after

def private_stack(body):
    # Only leaves with one forward branch over register moves, constant
    # offsets and no escaping stack addresses can use a private frame.
    if not any(k=='mulx' for _,k,_ in body) or any(k=='call' for _,k,_ in body):
        return False
    offset=0
    branch=None
    for pc,k,args in body:
        if k.startswith('j'):
            require(not branch and k=='jne' and int(args[0],16)>pc,'unexpected leaf branch')
            branch=int(args[0],16)
        if branch and pc<branch:
            require('rsp' not in str(args) and k not in ('pop','push','ret'),'conditional stack')
        if k=='push': offset-=8
        if k=='pop': offset+=8
        if k=='lea' and args[0]=='rsp':
            require(args[1] in ('[rsp-0xa8]','[rsp+0xa8]'),'leaf frame')
            offset+=int(args[1][4:-1],0)
        else:
            for a in args:
                if 'rsp' in a:
                    m=re.fullmatch(r'QWORD PTR \[rsp([+-]0x[0-9a-f]+)?\]',a)
                    require(m and -512<=offset+int(m[1] or '0',0)<=-8,'escaping leaf stack '+a)
        require(-512<=offset<=0 and (k!='ret' or offset==0),'unbalanced frame')
    return True
