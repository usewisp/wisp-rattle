// Compile separately to check whether portable SIMD is stable.
use std::simd::Simd;
pub fn product(a:Simd<u64,2>,b:Simd<u64,2>)->Simd<u64,2>{a*b}
