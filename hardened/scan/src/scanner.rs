use crate::{
    Fr,
    aes::{Aes, Gcm},
    digest::{Hmac, keccak256, sha256},
    note,
};

const V2: [u8; 8] = 2u64.to_be_bytes();
const MAX: usize = 155; // 20 + 78 + 10 + 44 + delimiters

pub struct Scanner {
    legacy: Aes,
    mac: Hmac,
    current: Gcm,
    secrets: [Fr; 2],
    public: [Fr; 2],
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Frame,
    InvalidOwned(u32),
    InvalidIndex,
    Duplicate,
    Evidence,
}
pub struct Hit {
    pub index: u32,
    pub version: u8,
    pub prediction: u64,
    pub amount: u64,
    pub blinding: Fr,
    pub mint: [u8; 32],
}
/// One result per public frame. Both flags and the hit are private.
/// Only use hit when matched is true. Report invalid_owned as a decoding
/// error to the owner. Never treat an authenticated malformed note as spent.
pub struct Trial {
    pub matched: bool,
    pub invalid_owned: bool,
    pub hit: Hit,
}
impl Trial {
    fn empty(index: u32, version: u8, invalid_owned: bool) -> Self {
        Self {
            matched: false,
            invalid_owned,
            hit: Hit {
                index,
                version,
                amount: 0,
                prediction: 0,
                blinding: Fr::ZERO,
                mint: [0; 32],
            },
        }
    }
    fn release(self) -> Result<Option<Hit>, Error> {
        if self.invalid_owned {
            Err(Error::InvalidOwned(self.hit.index))
        } else if self.matched {
            Ok(Some(self.hit))
        } else {
            Ok(None)
        }
    }
}

pub struct Hashes {
    pub commitment: Fr,
    pub nullifier: Fr,
}

// Run all field accumulators for each public byte offset. No slicing at
// plaintext delimiters. A separator changes masks, never array indices.
fn decode(data: &[u8; MAX], len: usize, index: u32, version: u8) -> (Hit, bool) {
    let mut field = 0;
    let mut counts = [0; 3];
    let mut zero = [false; 3];
    let mut amount = 0u64;
    let mut prediction = 0u64;
    let mut words = [0u64; 4];
    let mut address = note::Address::new();
    let mut valid = true;
    for &byte in &data[..len] {
        let next = byte == b'|';
        let d = byte.wrapping_sub(b'0');
        valid &= next | (field == 3) | (d <= 9);
        for j in 0..3 {
            let active = (field == j) & !next;
            valid &= !(active & zero[j]);
            zero[j] |= active & (counts[j] == 0) & (d == 0);
            counts[j] += active as usize;
        }
        let active = (field == 0) & !next;
        let value = amount as u128 * 10 + d as u128;
        valid &= !active | (value <= u64::MAX as u128);
        amount = select(amount, value as u64, active);
        let active = (field == 1) & !next;
        let mut carry = d as u128;
        for word in &mut words {
            let v = *word as u128 * 10 + carry;
            *word = select(*word, v as u64, active);
            carry = v >> 64;
        }
        valid &= !active | (carry == 0);
        prediction = select(
            prediction,
            prediction.wrapping_mul(10).wrapping_add(d as u64),
            (field == 2) & !next,
        );
        address.push(byte, (field == 3) & !next);
        field += next as usize;
    }
    let (mut mint, address_ok) = address.finish();
    valid &= address_ok & (field == 3);
    for i in 0..3 {
        valid &= (counts[i] > 0) & (counts[i] <= [20, 78, 10][i]);
    }
    let mut bytes = [0; 32];
    let (blind, canonical) = Fr::checked_words(words);
    valid &= canonical;

    // Decode both layouts. The buffer always holds MAX bytes, zero padded.
    let mut diff = 0;
    for i in 0..4 {
        diff |= data[i] ^ b"WiSP"[i];
    }
    let binary = diff == 0;
    let value = u64::from_le_bytes(data[5..13].try_into().unwrap());
    let cursor = u32::from_le_bytes(data[44..48].try_into().unwrap());
    let layout = data[4];
    let ok = (version == 2)
        & (len == 80)
        & ((layout == 1) | (layout == 2))
        & (value <= 9007199254740991)
        & (cursor < 67108864);
    bytes[0] = 0;
    bytes[1..].copy_from_slice(&data[13..44]);
    let blinding = blind.select(Fr::from_be_bytes_mod_order(bytes), binary);
    for i in 0..32 {
        mint[i] ^= (mint[i] ^ data[48 + i]) & 0u8.wrapping_sub(binary as u8);
    }
    let hit = Hit {
        index,
        version,
        amount: select(amount, value, binary),
        prediction: select(prediction, select(0, cursor as u64, layout == 1), binary),
        mint,
        blinding,
    };
    (hit, (binary & ok) | (!binary & valid))
}

fn select(a: u64, b: u64, choice: bool) -> u64 {
    a ^ ((a ^ b) & 0u64.wrapping_sub(choice as u64))
}

// A successful step always consumes at least the eight-byte header.
fn frame<'a>(bytes: &mut &'a [u8]) -> Result<(u32, &'a [u8]), Error> {
    let data = *bytes;
    if data.len() < 8 {
        return Err(Error::Frame);
    }
    let pos = u32::from_le_bytes(data[..4].try_into().unwrap());
    let len = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
    if len > data.len() - 8 {
        return Err(Error::Frame);
    }
    let (row, tail) = data[8..].split_at(len);
    *bytes = tail;
    Ok((pos, row))
}

fn frame_count(mut bytes: &[u8]) -> Result<usize, Error> {
    let mut count = 0;
    let mut next = 0;
    while !bytes.is_empty() {
        let (pos, _) = frame(&mut bytes)?;
        if pos < next || pos >= 67108864 {
            return Err(Error::InvalidIndex);
        }
        next = pos + 1;
        count += 1;
    }
    Ok(count)
}

impl Scanner {
    pub fn new(signature: &[u8; 64]) -> Self {
        let mut v2 = keccak256(signature);
        let secrets = [
            Fr::from_be_bytes_mod_order(sha256(&signature[..31])),
            Fr::from_be_bytes_mod_order(keccak256(&v2)),
        ];
        let scanner = Self {
            legacy: Aes::new(&signature[..16]).unwrap(),
            mac: Hmac::new(&signature[16..31]),
            current: Gcm::new(&v2),
            public: [note::public_key(secrets[0]), note::public_key(secrets[1])],
            secrets,
        };
        v2.fill(0);
        std::hint::black_box(&v2);
        scanner
    }

    pub fn trial(&self, index: u32, record: &[u8]) -> Result<Option<Hit>, Error> {
        self.trial_padded(index, record)?.release()
    }

    /// Keep the ownership and decode verdicts in data until the caller
    /// explicitly consumes them. Frame index, version and length are public.
    pub fn trial_padded(&self, index: u32, record: &[u8]) -> Result<Trial, Error> {
        if index >= 67108864 {
            return Err(Error::InvalidIndex);
        }
        let mut buf = [0; MAX];
        let authenticated;
        let version;
        let len;
        if record.starts_with(&V2) {
            if record.len() < 36 {
                return Ok(Trial::empty(index, 2, false));
            }
            version = 2;
            let iv = record[8..20].try_into().unwrap();
            let tag = record[20..36].try_into().unwrap();
            let data = &record[36..];
            len = data.len();
            if len > MAX {
                return Ok(Trial::empty(
                    index,
                    2,
                    self.current.authentic(iv, tag, data),
                ));
            }
            buf[..len].copy_from_slice(data);
            authenticated = self.current.open(iv, tag, &mut buf[..len]);
        } else {
            if record.len() < 32 {
                return Ok(Trial::empty(index, 1, false));
            }
            version = 1;
            let iv = record[..16].try_into().unwrap();
            let data = &record[32..];
            len = data.len();
            let tag = self.mac.tag_iv(iv, data);
            let mut diff = 0;
            for i in 0..16 {
                diff |= tag[i] ^ record[i + 16];
            }
            authenticated = diff == 0;
            if len > MAX {
                return Ok(Trial::empty(index, 1, authenticated));
            }
            buf[..len].copy_from_slice(data);
            self.legacy.ctr_masked(iv, &mut buf[..len], authenticated);
        }
        let (mut hit, valid) = decode(&buf, len, index, version);
        buf.fill(0);
        std::hint::black_box(&buf);
        let matched = authenticated & valid;
        hit.amount = select(0, hit.amount, matched);
        hit.prediction = select(0, hit.prediction, matched);
        hit.blinding = Fr::ZERO.select(hit.blinding, matched);
        for byte in &mut hit.mint {
            *byte &= 0u8.wrapping_sub(matched as u8);
        }
        Ok(Trial {
            matched,
            invalid_owned: authenticated & !valid,
            hit,
        })
    }

    /// One slot per frame, including misses and malformed owned notes.
    pub fn scan_padded(&self, bytes: &[u8]) -> Result<Vec<Trial>, Error> {
        let count = frame_count(bytes)?;
        let mut out = Vec::new();
        out.try_reserve_exact(count).map_err(|_| Error::Frame)?;
        let mut rest = bytes;
        while !rest.is_empty() {
            let (index, record) = frame(&mut rest)?;
            out.push(self.trial_padded(index, record)?);
        }
        Ok(out)
    }

    /// Compact output exposes match positions, count and the first owned error.
    pub fn scan(&self, bytes: &[u8]) -> Result<Vec<Hit>, Error> {
        let count = frame_count(bytes)?;
        let mut hits = Vec::new();
        hits.try_reserve_exact(count).map_err(|_| Error::Frame)?;
        let mut rest = bytes;
        while !rest.is_empty() {
            let (index, record) = frame(&mut rest)?;
            if let Some(hit) = self.trial(index, record)? {
                hits.push(hit);
            }
        }
        Ok(hits)
    }

    /// Caller supplies an authenticated/confirmed insertion position in hit.index.
    pub fn hashes(&self, hit: &Hit) -> Result<Hashes, Error> {
        if hit.index >= 67108864 || (hit.version != 1 && hit.version != 2) {
            return Err(Error::InvalidIndex);
        }
        let k = (hit.version - 1) as usize;
        let u = note::Utxo {
            amount: Fr::from_u64(hit.amount),
            blinding: hit.blinding,
            mint: note::mint_field(hit.mint),
            index: hit.index,
        };
        let commitment = u.commitment(self.public[k]);
        Ok(Hashes {
            commitment,
            nullifier: note::nullifier(self.secrets[k], commitment, hit.index),
        })
    }

    pub fn encode(&self, hits: &[Hit], out: &mut Vec<u8>) -> Result<(), Error> {
        out.fill(0);
        out.clear();
        let size = hits.len().checked_mul(149).ok_or(Error::Frame)?;
        out.try_reserve_exact(size).map_err(|_| Error::Frame)?;
        for h in hits {
            let pair = self.hashes(h)?;
            out.extend_from_slice(&h.index.to_le_bytes());
            out.push(h.version);
            out.extend_from_slice(&h.prediction.to_le_bytes());
            out.extend_from_slice(&h.amount.to_le_bytes());
            out.extend_from_slice(&h.blinding.to_le_bytes());
            out.extend_from_slice(&h.mint);
            out.extend_from_slice(&pair.commitment.to_le_bytes());
            out.extend_from_slice(&pair.nullifier.to_le_bytes());
        }
        Ok(())
    }
}

/// Input is the combined, ordered set of owned notes and externally
/// checked account-existence pairs, in the same order. Sum one mint.
pub fn balance(
    hits: &[Hit],
    hashes: &[Hashes],
    spent: &[[bool; 2]],
    mint: [u8; 32],
) -> Result<u128, Error> {
    if hits.len() != hashes.len() || hits.len() != spent.len() {
        return Err(Error::Evidence);
    }
    let mut total = 0u128;
    let mut duplicate = false;
    for i in 0..hits.len() {
        if hits[i].index >= 67108864 || (i > 0 && hits[i - 1].index >= hits[i].index) {
            return Err(Error::InvalidIndex);
        }
        let mut diff = 0;
        for j in 0..32 {
            diff |= hits[i].mint[j] ^ mint[j];
        }
        let relevant = (diff == 0) & (hits[i].amount != 0);
        for j in 0..i {
            duplicate |= relevant & (hashes[i].commitment == hashes[j].commitment);
        }
        let include = relevant & !spent[i][0] & !spent[i][1];
        total += select(0, hits[i].amount, include) as u128;
    }
    if duplicate {
        Err(Error::Duplicate)
    } else {
        Ok(total)
    }
}

impl Drop for Scanner {
    fn drop(&mut self) {
        self.secrets.fill(Fr::ZERO);
        std::hint::black_box(&self.secrets);
    }
}
impl Drop for Hit {
    fn drop(&mut self) {
        self.blinding = Fr::ZERO;
        self.amount = 0;
        self.prediction = 0;
        self.mint.fill(0);
        std::hint::black_box(self);
    }
}
