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
    if bytes == native {
        return Fr::from_decimal(SOL_MINT).unwrap();
    }
    let mut value = [0; 32];
    for i in 0..31 {
        value[i + 1] = bytes[i];
    }
    Fr::from_be_bytes_mod_order(value)
}

/// Decode a base58 Solana address, including its leading zero bytes.
pub fn mint_from_address(address: &str) -> Option<Fr> {
    Some(mint_field(decode_address(address)?))
}

pub fn decode_address(address: &str) -> Option<[u8; 32]> {
    let alphabet = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let text = address.as_bytes();
    if text.len() < 32 || text.len() > 44 {
        return None;
    }
    let mut bytes = [0u8; 32];
    let mut leading = 0;
    for i in 0..text.len() {
        let mut digit = 0;
        while digit < 58 && alphabet[digit] != text[i] {
            digit += 1;
        }
        if digit == 58 {
            return None;
        }
        if digit == 0 && leading == i {
            leading += 1;
        }
        let mut carry = digit as u16;
        for j in 0..32 {
            let x = bytes[31 - j] as u16 * 58 + carry;
            bytes[31 - j] = x as u8;
            carry = x >> 8;
        }
        if carry != 0 {
            return None;
        }
    }
    let mut zeros = 0;
    while zeros < 32 && bytes[zeros] == 0 {
        zeros += 1;
    }
    if leading != zeros {
        return None;
    }
    Some(bytes)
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
        for i in 0..DEPTH {
            value = match self.indices[i] {
                0 => hash2(value, self.elements[i]),
                1 => hash2(self.elements[i], value),
                _ => return None,
            };
        }
        Some(value)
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
