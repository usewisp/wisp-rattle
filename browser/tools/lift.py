"""Static translation of specific Rattle -O3 kernels. Only trusted inputs."""
from pathlib import Path
import sys
import re
import subprocess
import llvm
from check import validate, private_stack, require
from disasm import decode, selected

# Both product and vectors build on calls. The low-product trial is isolated.
levels=['baseline','flags','stack','calls','product','vectors']
local_frame=False
fast=False
local_flags=False
live=set()
inputs=('rdi','rsi','rdx','rcx')
outputs=('rdx','rcx','rsi')
flag_names={'@cf':'c','@zf':'z','@lt':'l'}

aliases = {}
for r in ('ax','bx','cx','dx','di','si','bp','sp'):
    for s,w in [('r'+r,64),('e'+r,32),(r,16),(r.rstrip('x')+'l',8)]:
        aliases[s] = ('r'+r,w)
for i in range(8,16):
    for suffix,w in [('',64),('d',32),('w',16),('b',8)]:
        aliases[f'r{i}{suffix}'] = (f'r{i}',w)
for i in range(16):
    for prefix,w in [('x',128),('y',256)]:
        aliases[f'{prefix}mm{i}'] = (f'ymm{i}',w)
sizes = dict(BYTE=8,WORD=16,DWORD=32,QWORD=64,XMMWORD=128,YMMWORD=256)

def width(s):
    return aliases[s][1] if s in aliases else sizes[s.split()[0]]

def emit(line):
    print('  '+line,file=out)

def val(line):
    global seq
    seq += 1
    emit(f'%t{seq} = {line}')
    return f'%t{seq}'

def cast(x,src,dst):
    if src==dst:
        return x
    return val(('trunc' if src>dst else 'zext')+f' i{src} {x} to i{dst}')

def op(name,a,b,w=64):
    return val(f'{name} i{w} {a}, {b}')

def load(p,w):
    if local_flags and p in flag_names:
        p='%'+p[1:]
    return val(f'load i{w}, ptr {p}, align 1')

def store(p,x,w):
    if local_flags and p in flag_names:
        if flag_names[p] not in live:
            return
        p='%'+p[1:]
    emit(f'store i{w} {x}, ptr {p}, align 1')

def address(s):
    a = '0'
    for sign,term in re.findall(r'([+-]?)([^+-]+)',s.split('[')[1].split(']')[0]):
        r,_,scale = term.partition('*')
        x = read(r,64)
        if scale:
            x=op('mul',x,scale)
        a=op('sub' if sign=='-' else 'add',a,x)
    return a

def pointer(s):
    if s in aliases:
        reg=aliases[s][0]
        if level>=5 and reg.startswith('ymm'):
            return '%'+reg
        if local_frame and reg=='rsp' or fast and reg in (*inputs,'rax','r8','r9','r10','r11'):
            return '%'+reg
        return '@'+reg
    if local_frame and '[rsp' in s:
        return val('getelementptr i8, ptr %frame, i32 '+cast(address(s),64,32))
    return val('getelementptr i8, ptr @image, i32 '+cast(address(s),64,32))

def read(s,w=None):
    if s.startswith('0x') or s.isdecimal():
        return str(int(s,0))
    n=width(s)
    return cast(load(pointer(s),n),n,w or n)

def write(s,x):
    w=width(s)
    # 32-bit register writes clear the high half. AVX writes clear upper lanes.
    n = {32:64,128:256}.get(w,w) if s in aliases else w
    store(pointer(s),cast(x,w,n),n)

def cond(cc):
    if cc=='l':
        return load('@lt',1)
    cf,zf=load('@cf',1),load('@zf',1)
    below=op('or',cf,zf,1)
    return dict(b=cf,e=zf,be=below,ae=op('xor',cf,1,1),ne=op('xor',zf,1,1),a=op('xor',below,1,1))[cc]

def flag_z(x,w):
    store('@zf',op('icmp eq',x,0,w),1)

def wide_mul(a,b):
    # Unsigned 64x64, without a compiler runtime import for i128.
    def split(v):
        return op('and',v,4294967295),op('lshr',v,32)
    al,ah=split(a)
    bl,bh=split(b)
    low,carry=split(op('mul',al,bl))
    t,u=split(op('add',op('mul',ah,bl),carry))
    mid,v=split(op('add',op('mul',al,bh),t))
    return op('add',op('mul',ah,bh),op('add',u,v)),(op('or',low,op('shl',mid,32)) if level==4 else op('mul',a,b))

def instruction(k,args):
    d=args[0]
    w=width(d)
    if k in ('mov','movabs','vmovups','movzx','vmovq','vmovsd'):
        write(d,read(args[1],w))
    elif k=='lea':
        write(d,cast(address(args[1]),64,w))
    elif k=='vxorps':
        write(d,0)
    elif k in ('vpshufd','vpbroadcastq'):
        x=cast(read(args[1],64),64,w)
        for bits in (64,128):
            if w>bits:
                x=op('or',x,op('shl',x,bits,w),w)
        write(d,x)
    elif k=='mulx':
        hi,lo=wide_mul(read('rdx'),read(args[2]))
        write(args[1],lo)
        write(d,hi)
    elif k=='imul':
        a,b=args[-2:]
        write(d,op('mul',read(a,w),read(b,w),w))
    elif k=='div':
        # All divisions in this image have a zero high word.
        a,b=('rax','rdx') if w==64 else ('eax','edx')
        x,y=read(a),read(d)
        emit('call void @check(i1 '+op('icmp eq',read(b),0,w)+')')
        emit('call void @check(i1 '+op('icmp ne',y,0,w)+')')
        write(a,op('udiv',x,y,w))
        write(b,op('urem',x,y,w))
    elif k in ('bt','shl','shr','shlx','shrx'):
        x=read(args[-2],w)
        c=op('and',read(args[-1],w),w-1,w)
        z=op('shl' if k.startswith('shl') else 'lshr',x,c,w)
        if k=='bt':
            store('@cf',cast(z,w,1),1)
        else:
            write(d,z)
            if not k.endswith('x'):
                flag_z(z,w)
    elif k in ('test','or','xor','and','blsr'):
        if k=='blsr':
            x=read(args[1])
            z=op('and',x,op('sub',x,1,w),w)
            store('@cf',op('icmp eq',x,0,w),1)
        else:
            z=op('and' if k=='test' else k,read(d),read(args[1],w),w)
            store('@cf',0,1)
        flag_z(z,w)
        if k!='test':
            write(d,z)
    elif k in ('cmp','sub','add','sbb','adc','inc','dec','neg'):
        sub=k in ('cmp','sub','sbb','dec','neg')
        x=read(d)
        y=read(args[1],w) if len(args)>1 else '1'
        if k=='neg':
            x,y='0',x
        if k=='cmp':
            store('@lt',op('icmp slt',x,y,w),1)
        kind='sub' if sub else 'add'
        z=op(kind,x,y,w)
        carry=op('icmp ult',x if sub else z,y,w)
        if k in ('adc','sbb'):
            cin=cast(load('@cf',1),1,w)
            prev=z
            z=op(kind,z,cin,w)
            carry=op('or',carry,op('icmp ult',prev if sub else z,cin,w),1)
        if k not in ('inc','dec'):
            store('@cf',carry,1)
        flag_z(z,w)
        if k!='cmp':
            write(d,z)
    elif k=='not':
        write(d,op('xor',read(d),-1,w))
    elif k.startswith('set'):
        write(d,cast(cond(k[3:]),1,w))
    elif k.startswith('cmov'):
        write(d,val(f'select i1 {cond(k[4:])}, i{w} {read(args[1])}, i{w} {read(d)}'))
    elif k=='push':
        x=read(d)
        adjust(-8)
        write('QWORD PTR [rsp]',x)
    elif k=='pop':
        write(d,read('QWORD PTR [rsp]'))
        adjust(8)
    elif k=='tzcnt':
        x=read(args[1])
        store('@cf',op('icmp eq',x,0,w),1)
        z=val(f'call i{w} @llvm.cttz.i{w}(i{w} {x}, i1 false)')
        write(d,z)
        flag_z(z,w)
    elif k=='bswap':
        write(d,val(f'call i{w} @llvm.bswap.i{w}(i{w} {read(d)})'))
    else:
        raise ValueError(k)

def adjust(delta):
    write('rsp',op('add',read('rsp'),delta))

def call(dest,pc,tail=False):
    require(dest in names, f'{pc:x}: call to unknown address {dest:x}')
    name=names[dest]
    if dest in keep:
        if level>=3 and dest in leaves:
            args=', '.join('i64 '+read(r) for r in inputs)
            write('rax',val(f'call fastcc i64 @f{dest:x}({args})'))
            return
        if not tail: adjust(-8)
        emit(f'call void @f{dest:x}()')
        if not tail: adjust(8)
    elif name=='core::cmp::scalars::impl-Runs-for-u8::are_equal':
        a,b,n=pointer('[rdi]'),pointer('[rdx]'),read('esi')
        write('rax',val(f'call i64 @equal(ptr {a}, ptr {b}, i32 {n})'))
    elif name=='heap::alloc::impl-Allocator-for-Heap::allocate' or name=='alloc::vec::buffer::resize_or_abort#860bcf57ce3e7fa5':
        grow=name.startswith('alloc::')
        size=op('mul',read('rcx'),read('r8')) if grow else read('rsi')
        old=load('@top',64)
        end=op('and',op('add',op('add',old,size),63),-64)
        emit('call void @check(i1 '+op('icmp ule',end,capacity)+')')
        align=read('r9' if grow else 'rdx')
        emit('call void @check(i1 '+op('icmp ule',align,64)+')')
        store('@top',end,64)
        if grow:
            length=op('mul',read('rdx'),read('r8'))
            emit('call void @check(i1 '+op('icmp ule',length,size)+')')
            dst=val('getelementptr i8, ptr @image, i32 '+cast(old,64,32))
            src=pointer('[rsi]')
            emit(f'call void @llvm.memcpy.p0.p0.i32(ptr {dst}, ptr {src}, i32 {cast(length,64,32)}, i1 false)')
            write('rax',old)
            return
        write('rax',0)
        write('rdx',old)
        write('rcx',size)
    elif name=='heap::alloc::impl-Allocator-for-Heap::deallocate' or re.fullmatch(r'alloc::vec::impl-Drop-for-Vec-T-A::drop#(c2fc705b4ca20f0c|ef7c83e7664d03a9|2b183f8afc389df7)',name):
        pass # Single-use arena, discarded as a whole.
    elif name in {'core::slice::out_of_bounds','alloc::alloc::out_of_memory',
                  'core::panicking::failed_operator_at','core::panicking::abort',
                  'std::rt::panic','std::rt::assertion_failed',
                  'std::rt::plain_comparison_failed#5e8a8dfb29333ee0',
                  'std::rt::expect::failed#c15f906d1dcbf764'}:
        store('@top',-pc,64)
        emit('call void @llvm.trap() ; '+name)
    else:
        raise ValueError(f'{pc:x}: unmodelled call to {name}')

def translate(start):
    global local_frame,fast,local_flags,live
    body=code[start]
    after=validate(body,aliases,width)
    local_frame=level>=2 and start in leaves
    fast=level>=3 and local_frame
    local_flags=level>=1
    params=', '.join('i64 %in_'+r for r in inputs) if fast else ''
    result='fastcc i64' if fast else 'void'
    emit(f'define internal {result} @f{start:x}({params}) {{ ; {names[start]}')
    if level>=5:
        for i in range(16):
            emit(f'%ymm{i} = alloca i256')
    if local_flags:
        for f in flag_names:
            emit('%'+f[1:]+' = alloca i1')
    if local_frame:
        emit('%frame = alloca [512 x i8], align 16')
        emit('%rsp = alloca i64')
        write('rsp',512)
    if fast:
        # Rattle returns four limbs in rax,rdx,rcx,rsi. Other volatile
        # registers are scratch. The guest stack is entirely private.
        for r in (*inputs,'rax','r8','r9','r10','r11'):
            emit(f'%{r} = alloca i64')
            write(r,'%in_'+r if r in inputs else load('@'+r,64))
    targets={int(a[0],16) for _,k,a in body if k.startswith('j')}
    addresses={pc for pc,_,_ in body}
    require(targets<=addresses | names.keys(),f'{start:x}: unknown branch target')
    ended=False
    for i,(pc,k,a) in enumerate(body):
        live=after[pc]
        if pc in targets:
            if not ended:
                emit(f'br label %b{pc:x}')
            emit(f'b{pc:x}:')
            ended=False
        if ended:
            if k!="int3": raise ValueError(f"{pc:x}: unexpected dead instruction {k} {a}")
            continue
        if fast and k=='ret':
            for r in outputs:
                store('@'+r,read(r),64)
            emit('ret i64 '+read('rax'))
            ended=True
        elif k in ('ret','ud2','int3'):
            emit('ret void' if k=='ret' else 'call void @llvm.trap()\n  unreachable')
            ended=True
        elif k.startswith('j'):
            dest=int(a[0],16)
            if k=='jmp':
                if dest in names and dest!=start:
                    call(dest,pc,True)
                    emit('ret void')
                else:
                    emit(f'br label %b{dest:x}')
                ended=True
            else:
                require(dest in addresses or names.get(dest)=='_overflow',f'{pc:x}: unsupported branch')
                target='fault' if names.get(dest)=='_overflow' else f'b{dest:x}'
                emit(f'br i1 {cond(k[1:])}, label %{target}, label %next{i}')
                emit(f'next{i}:')
        elif k=='call':
            call(int(a[0],16),pc)
        elif k=='vzeroupper':
            for r in range(16):
                if (level<5 and staged) or f'ymm{r}' in live:
                    write(f'xmm{r}',read(f'xmm{r}'))
        else:
            try:
                instruction(k,a)
            except Exception:
                print(hex(pc),k,a)
                raise
    if not ended: raise ValueError(f"fallthrough from {start:x}")
    emit('fault:\n  call void @llvm.trap()\n  unreachable\n}')

def module():
    emit('target triple = "wasm32-unknown-unknown"')
    emit(f'@image = internal global [{capacity} x i8] zeroinitializer, align 64')
    for reg,w in sorted(set(aliases.values())):
        if w in (64,256):
            emit(f'@{reg} = internal global i{w} 0')
    for flag in ('cf','zf','lt'):
        emit(f'@{flag} = internal global i1 0')
    emit('''@top = internal global i64 0
declare void @llvm.trap()
declare void @llvm.memcpy.p0.p0.i32(ptr,ptr,i32,i1)
declare i64 @llvm.cttz.i64(i64, i1)
declare i64 @llvm.bswap.i64(i64)
define internal void @check(i1 %ok) {
  br i1 %ok, label %yes, label %no
no:
  call void @llvm.trap()
  unreachable
yes:
  ret void
}
define internal i64 @equal(ptr %a, ptr %b, i32 %n) {
entry:
  br label %loop
loop:
  %i = phi i32 [ 0, %entry ], [ %next, %diff ]
  %done = icmp eq i32 %i, %n
  br i1 %done, label %yes, label %diff
diff:
  %x = getelementptr i8, ptr %a, i32 %i
  %y = getelementptr i8, ptr %b, i32 %i
  %u = load i8, ptr %x
  %v = load i8, ptr %y
  %same = icmp eq i8 %u, %v
  %next = add i32 %i, 1
  br i1 %same, label %loop, label %no
no:
  ret i64 0
yes:
  ret i64 1
}
define ptr @ram() { ret ptr @image }
define i64 @used() {
  %n = load i64, ptr @top
  ret i64 %n
}
''')
    if staged:
        emit('@mark = internal global i64 0')
        for label in ('prepare','entry','fuzz'):
            target=next(a for a in keep if names[a]=='driver::'+label)
            export='run' if label=='entry' else label
            emit(f'define i32 @{export}(i32 %offset, i32 %size) {{')
            top=load('@mark',64) if label=='entry' else 40<<20
            if label=='entry':
                emit('call void @check(i1 '+op('icmp ne',top,0)+')')
            store('@top',top,64)
            write('rsp',4194296)
            write('r15',1048576)
            write('rdi',cast('%offset',32,64))
            write('rsi',cast('%size',32,64))
            write('r11' if label=='prepare' else 'rdx',524288)
            emit(f'call void @f{target:x}()')
            if label=='prepare':
                store('@mark',load('@top',64),64)
            emit('ret i32 '+(read('eax') if label=='entry' else '0')+'\n}')
    else:
        legacy()
    for fn in sorted(keep):
        translate(fn)

def legacy():
    emit('''define void @run(i32 %offset, i32 %size) {
  store i64 8388608, ptr @top''')
    write('rsp',4194296)
    write('r15',1048576)
    write('rdi',cast('%offset',32,64))
    write('rsi',cast('%size',32,64))
    emit(f'call void @f{entry:x}()')
    emit('ret void\n}')

if __name__=='__main__':
    base='out/'+sys.argv[1]
    names,code=decode(base)
    keep=selected(names) | {a for a,n in names.items() if n.startswith(('alloc::vec::from_elem#','core::lang::rust::impls::impl-LoosePartialEq'))}
    entry=next(a for a in keep if names[a]=='driver::entry')
    staged=sys.argv[1]=='staged'
    capacity=(256 if staged else 8 if sys.argv[1]=='poseidon' else 16)<<20
    level=levels.index(sys.argv[2]) if len(sys.argv)>2 else (5 if staged else 0)
    leaves={a for a in keep if staged and private_stack(code[a])}
    for a in leaves:
        require(names[a].startswith(('wisp_groth16::fr::','wisp_groth16::fq::'))
                and names[a].endswith(('::square','::mul','::limbs','::from_u64','::mul_sums')),
                'unknown leaf ABI '+names[a])
    seq=0
    with open(base+'.ll','w') as out:
        module()
    with open(base+'.map','w') as symbols:
        for fn in sorted(keep):
            print(f'{fn:08x}',names[fn],file=symbols)
    print(base,len(keep),'functions',file=sys.stderr)
    # Only immutable bytes are needed, mapped at their actual ELF addresses.
    section=subprocess.check_output(['readelf','-WS',base],text=True)
    match=re.search(r'\.rodata\s+PROGBITS\s+(\w+)\s+(\w+)\s+(\w+)',section)
    addr,off,size=(int(x,16) for x in match.groups())
    Path(base+'.data').write_bytes(bytes(addr)+Path(base).read_bytes()[off:off+size])
    llvm.build(base, ['prepare','fuzz'] if staged else [])
    if staged:
        Path('out/'+levels[level]+'.wasm').write_bytes(Path(base+'.wasm').read_bytes())
