// Works with a compiled WebAssembly.Module in a browser or Node.
export class Prover {
  constructor(module) {
    this.api=new WebAssembly.Instance(module).exports;
  }
  clear() { this.api.clear(); }
  put(slot,bytes) {
    const p=this.api.reserve(slot,bytes.length);
    if(!p) throw Error("invalid prover buffer");
    new Uint8Array(this.api.memory.buffer,p,bytes.length).set(bytes);
  }
  read(p,n=this.api.output_len()) {
    if(!p) throw Error('invalid prover input');
    return new Uint8Array(this.api.memory.buffer,p,n).slice();
  }
  result(p) {
    return {proof:this.read(p),publicSignals:this.read(this.api.public_ptr(),this.api.public_len())};
  }
  prove(z,w,r,s) {
    this.put(0,z); this.put(1,w); this.put(2,r); this.put(3,s);
    return this.result(this.api.prove(0,1,2,3));
  }
  prepare() {
    if(!this.api.prepare(0,1)) throw Error('invalid zkey or witness');
  }
  compute(r,s) {
    this.put(2,r); this.put(3,s);
    return this.result(this.api.compute(2,3));
  }
}
