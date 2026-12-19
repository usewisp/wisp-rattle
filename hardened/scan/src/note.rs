//! Privacycash 1.2.3 note hashes and fixed-depth binary Merkle proofs.
use crate::Fr;
use crate::poseidon::{hash1, hash2, hash3, hash4};

pub const DEPTH: usize = 26;
pub const CAPACITY: usize = 67_108_864;
pub const SOL_MINT: &str = "11111111111111111111111111111112";

/// Native SOL uses the address text as decimal. SPL uses the first 31
/// bytes of the decoded public key as a big-endian integer.
pub fn mint_field(bytes: [u8; 32]) -> Fr {
    let mut native = [0; 32];
    native[31] = 1;
    let mut diff = 0;
    for i in 0..32 {
        diff |= bytes[i] ^ native[i];
    }
    let sol = Fr::from_decimal(SOL_MINT).unwrap_or(Fr::ZERO);
    let mut value = [0; 32];
    for i in 0..31 {
        value[i + 1] = bytes[i];
    }
    Fr::from_be_bytes_mod_order(value).select(sol, diff == 0)
}

/// Decode a base58 Solana address, including its leading zero bytes.
pub fn mint_from_address(address: &str) -> Option<Fr> {
    Some(mint_field(decode_address(address)?))
}

pub fn decode_address(address: &str) -> Option<[u8; 32]> {
    let mut state = Address::new();
    for &byte in address.as_bytes() {
        state.push(byte, true);
    }
    let (bytes, valid) = state.finish();
    valid.then_some(bytes)
}

// Accumulate active base58 bytes without using their positions as addresses.
pub(crate) struct Address {
    bytes: [u8; 32],
    count: usize,
    leading: usize,
    valid: bool,
}
impl Address {
    pub(crate) fn new() -> Self {
        Self {
            bytes: [0; 32],
            count: 0,
            leading: 0,
            valid: true,
        }
    }
    pub(crate) fn push(&mut self, byte: u8, active: bool) {
        let alphabet = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
        let mut digit = 0u16;
        let mut found = false;
        for i in 0..58 {
            let hit = alphabet[i] == byte;
            digit |= (i as u16) & 0u16.wrapping_sub(hit as u16);
            found |= hit;
        }
        self.leading += (active & (digit == 0) & (self.leading == self.count)) as usize;
        self.count += active as usize;
        let mask = 0u8.wrapping_sub(active as u8);
        let mut carry = digit;
        for j in (0..32).rev() {
            let x = self.bytes[j] as u16 * 58 + carry;
            self.bytes[j] ^= (self.bytes[j] ^ x as u8) & mask;
            carry = x >> 8;
        }
        self.valid &= !active | (found & (carry == 0));
    }
    pub(crate) fn finish(self) -> ([u8; 32], bool) {
        let mut zeros = 0;
        for i in 0..32 {
            zeros += ((self.bytes[i] == 0) & (zeros == i)) as usize;
        }
        (
            self.bytes,
            self.valid & (self.count >= 32) & (self.count <= 44) & (zeros == self.leading),
        )
    }
}

pub fn public_key(private: Fr) -> Fr {
    hash1(private)
}

pub fn signature(private: Fr, commitment: Fr, index: u32) -> Fr {
    hash3(private, commitment, Fr::from_u64(index as u64))
}

pub fn nullifier(private: Fr, commitment: Fr, index: u32) -> Fr {
    signature_and_nullifier(private, commitment, index).1
}

pub fn signature_and_nullifier(private: Fr, commitment: Fr, index: u32) -> (Fr, Fr) {
    let sig = signature(private, commitment, index);
    (sig, hash3(commitment, Fr::from_u64(index as u64), sig))
}

pub struct Utxo {
    pub amount: Fr,
    pub blinding: Fr,
    pub mint: Fr,
    pub index: u32,
}

impl Utxo {
    pub fn commitment(&self, public: Fr) -> Fr {
        hash4(self.amount, public, self.blinding, self.mint)
    }

    pub fn nullifier(&self, private: Fr) -> Fr {
        nullifier(private, self.commitment(public_key(private)), self.index)
    }
}

/// zeros[0] is the empty leaf. zeros[26] is the empty root.
pub fn zero_values() -> [Fr; DEPTH + 1] {
    let mut zeros = [Fr::ZERO; DEPTH + 1];
    for i in 0..DEPTH {
        zeros[i + 1] = hash2(zeros[i], zeros[i]);
    }
    zeros
}

/// Siblings and direction bits in leaf-to-root order. Bit 1 puts the
/// current node on the right. Non-binary path indices are invalid.
pub struct MerklePath {
    pub elements: [Fr; DEPTH],
    pub indices: [u8; DEPTH],
}

impl MerklePath {
    pub fn root(&self, leaf: Fr) -> Option<Fr> {
        let mut value = leaf;
        let mut valid = true;
        for i in 0..DEPTH {
            let mut other = self.elements[i];
            valid &= self.indices[i] <= 1;
            Fr::conditional_swap(&mut value, &mut other, self.indices[i] == 1);
            value = hash2(value, other);
        }
        valid.then_some(value)
    }

    pub fn verify(&self, leaf: Fr, root: Fr) -> bool {
        self.root(leaf) == Some(root)
    }
}

pub struct MerkleTree {
    layers: Vec<Vec<Fr>>,
    zeros: [Fr; DEPTH + 1],
}

impl MerkleTree {
    /// Consume a dense prefix of the leaves. Empty subtrees need no storage.
    pub fn new(leaves: Vec<Fr>) -> Option<Self> {
        if leaves.len() > CAPACITY {
            return None;
        }
        let zeros = zero_values();
        let mut layers = Vec::with_capacity(DEPTH + 1);
        layers.push(leaves);
        for level in 0..DEPTH {
            let prev = &layers[level];
            let mut parents = Vec::with_capacity((prev.len() + 1) / 2);
            let mut i = 0;
            while i < prev.len() {
                let right = if i + 1 < prev.len() {
                    prev[i + 1]
                } else {
                    zeros[level]
                };
                parents.push(hash2(prev[i], right));
                i += 2;
            }
            layers.push(parents);
        }
        Some(Self { layers, zeros })
    }

    pub fn root(&self) -> Fr {
        if self.layers[DEPTH].is_empty() {
            self.zeros[DEPTH]
        } else {
            self.layers[DEPTH][0]
        }
    }

    pub fn path(&self, mut index: usize) -> Option<MerklePath> {
        if index >= self.layers[0].len() {
            return None;
        }
        let mut path = MerklePath {
            elements: [Fr::ZERO; DEPTH],
            indices: [0; DEPTH],
        };
        for i in 0..DEPTH {
            let other = index ^ 1;
            path.indices[i] = (index & 1) as u8;
            path.elements[i] = if other < self.layers[i].len() {
                self.layers[i][other]
            } else {
                self.zeros[i]
            };
            index >>= 1;
        }
        Some(path)
    }
}
