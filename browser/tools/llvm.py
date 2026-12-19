"""Run the local LLVM C API on textual IR, then link with wasm-ld."""
import ctypes as c
from pathlib import Path
import subprocess

P, S, I = c.c_void_p, c.c_char_p, c.c_int
lib = c.CDLL('libLLVM.so.20.1')

def api(name, result, *types):
    f = getattr(lib, 'LLVM' + name)
    f.restype, f.argtypes = result, types
    return f

def build(base, exports):
    for suffix in ('TargetInfo','Target','TargetMC','AsmPrinter'):
        api('InitializeWebAssembly'+suffix, None)()
    triple = b'wasm32-unknown-unknown'
    target, module, err, buf = P(), P(), S(), P()
    def check(status):
        if status:
            raise RuntimeError(err.value.decode())
    check(api('GetTargetFromTriple', I, S,P,P)(triple,c.byref(target),c.byref(err)))
    machine = api('CreateTargetMachine', P, P,S,S,S,I,I,I)(target,triple,b'generic',b'+bulk-memory',3,0,0)
    check(api('CreateMemoryBufferWithContentsOfFile', I, S,P,P)((base+'.ll').encode(),c.byref(buf),c.byref(err)))
    ctx = api('ContextCreate',P)()
    check(api('ParseIRInContext', I, P,P,P,P)(ctx,buf,c.byref(module),c.byref(err)))
    check(api('VerifyModule', I, P,I,P)(module,2,c.byref(err)))
    opts = api('CreatePassBuilderOptions',P)()
    error = api('RunPasses',P,P,S,P,P)(module,b'default<O2>',machine,opts)
    if error:
        raise RuntimeError(api('GetErrorMessage',S,P)(error))
    check(api('TargetMachineEmitToFile',I,P,P,S,I,P)(machine,module,(base+'.o').encode(),1,c.byref(err)))
    root = Path(subprocess.check_output(['rustc','--print','sysroot'],text=True).strip())
    builtins = next((root/'lib/rustlib/wasm32-unknown-unknown/lib').glob('libcompiler_builtins-*.rlib'))
    subprocess.run([root/'lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld','-flavor','wasm',
                    '--no-entry','--export=run','--export=ram','--export=used',*[f"--export={name}" for name in exports],base+'.o',builtins,'-o',base+'.wasm'],check=True)
    Path(base+'.o').unlink()
