#![forbid(unsafe_code)]
// Compile the read-only prover modules in this crate so the compact reader
// can construct the very same crate-private tables as the zkey reader.
#[macro_use]
#[path = "../../groth16/src/field.rs"]
mod field;
#[path = "../../groth16/src/binary.rs"]
pub mod binary;
#[path = "../../groth16/src/fq.rs"]
pub mod fq;
#[path = "../../groth16/src/fr.rs"]
pub mod fr;
#[path = "../../groth16/src/g1.rs"]
pub mod g1;
#[path = "../../groth16/src/g2.rs"]
pub mod g2;
#[path = "../../groth16/src/msm.rs"]
pub mod msm;
#[path = "../../groth16/src/ntt.rs"]
pub mod ntt;
#[path = "../../groth16/src/prove.rs"]
pub mod prove;
#[path = "../../groth16/src/wtns.rs"]
pub mod wtns;
#[path = "../../groth16/src/zkey.rs"]
pub mod zkey;
pub mod wkey;
pub mod jobs;
