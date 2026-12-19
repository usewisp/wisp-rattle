#!/bin/bash
set -eu
mkdir -p run/base/wasm
cp -r ../groth16/{Cargo.*,src} run/base/
cp -r ../groth16/wasm/{src,Cargo.*} run/base/wasm/
build() {
 cargo build --manifest-path run/base/wasm/Cargo.toml --release --target wasm32-unknown-unknown
 cp run/base/wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm "run/$1.wasm"
}
build previous
cat >> run/base/src/prove.rs <<'RS'
impl Queries<'_>{
 pub fn lengths(&self)->[usize;5]{[self.h.windows(),self.b2.windows(),self.c.windows(),self.a.windows(),self.b1.windows()]}
}
RS
sed -i '/    public: Vec<u8>,/a\    abc:[Vec<Fr>;3],h:Vec<prove::Scalar>,sums:Vec<prove::Window>,' run/base/wasm/src/lib.rs
cat >> run/base/wasm/src/lib.rs <<'RS'
#[unsafe(no_mangle)]
pub extern "C" fn phase(i:usize)->usize{
 STATE.with_borrow_mut(|state|{
 let (z,w)=state.parsed.as_ref().unwrap();
 match i{
 0=>{state.sums.clear();state.abc=prove::evaluations(z,w).unwrap()},
 1..=3=>wisp_groth16::ntt::odd_coset(&mut state.abc[i-1]).unwrap(),
 4=>state.h=prove::h_scalars(&state.abc).unwrap(),
 _=>{
 let k=prove::scalars(w);
 let q=prove::Queries::new(z,&k,&state.h).unwrap();
 if i==10{
 let p=q.finish(z,w,Fr::ONE,Fr::ONE,&state.sums).unwrap();
 state.emit(p);
 }else{
 let n=q.lengths()[i-5];
 for j in state.sums.len()..state.sums.len()+n {state.sums.push(q.run(j))}
 return n
 }
 }
 }
 0
 })
}
RS
build stages
python3 tools/sampling.py
build profile
node tools/lab.mjs profile
