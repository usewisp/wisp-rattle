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
pub struct Hashes {
    pub commitment: Fr,
    pub nullifier: Fr,
}

fn decimal(s: &[u8], limit: usize) -> Option<&str> {
    if s.is_empty() || s.len() > limit || (s.len() > 1 && s[0] == b'0') {
        return None;
    }
    for i in 0..s.len() {
        if s[i] < b'0' || s[i] > b'9' {
            return None;
        }
    }
    std::str::from_utf8(s).ok()
}
fn decode(data: &[u8], index: u32, version: u8) -> Option<Hit> {
    if data.starts_with(b"WiSP") {
        if version != 2 || data.len() != 80 || (data[4] != 1 && data[4] != 2) {
            return None;
        }
        let amount = u64::from_le_bytes(data[5..13].try_into().ok()?);
        let cursor = u32::from_le_bytes(data[44..48].try_into().ok()?);
        if amount > 9007199254740991 || cursor >= 67108864 {
            return None;
        }
        let mut b = [0; 32];
        b[1..].copy_from_slice(&data[13..44]);
        return Some(Hit {
            index,
            version,
            amount,
            blinding: Fr::from_be_bytes_mod_order(b),
            prediction: if data[4] == 1 { cursor as u64 } else { 0 },
            mint: data[48..].try_into().ok()?,
        });
    }
    let mut cuts = [0; 3];
    let mut n = 0;
    for i in 0..data.len() {
        if data[i] == b'|' {
            if n == 3 {
                return None;
            }
            cuts[n] = i;
            n += 1;
        }
    }
    if n != 3 {
        return None;
    }
    let [a, b, c] = cuts;
    Some(Hit {
        index,
        version,
        amount: decimal(&data[..a], 20)?.parse().ok()?,
        blinding: Fr::from_decimal(decimal(&data[a + 1..b], 78)?)?,
        prediction: decimal(&data[b + 1..c], 10)?.parse().ok()?,
        mint: note::decode_address(std::str::from_utf8(&data[c + 1..]).ok()?)?,
    })
}

impl Scanner {
    pub fn new(signature: &[u8; 64]) -> Self {
        let v2 = keccak256(signature);
        let secrets = [
            Fr::from_be_bytes_mod_order(sha256(&signature[..31])),
            Fr::from_be_bytes_mod_order(keccak256(&v2)),
        ];
        Self {
            legacy: Aes::new(&signature[..16]).unwrap(),
            mac: Hmac::new(&signature[16..31]),
            current: Gcm::new(&v2),
            public: [note::public_key(secrets[0]), note::public_key(secrets[1])],
            secrets,
        }
    }

    pub fn trial(&self, index: u32, record: &[u8]) -> Result<Option<Hit>, Error> {
        if index >= 67108864 {
            return Err(Error::InvalidIndex);
        }
        let mut buf = [0; MAX];
        let version;
        let len;
        if record.starts_with(&V2) {
            if record.len() < 36 {
                return Ok(None);
            }
            version = 2;
            let iv = record[8..20].try_into().unwrap();
            let tag = record[20..36].try_into().unwrap();
            let data = &record[36..];
            len = data.len();
            if len > MAX {
                if self.current.authentic(iv, tag, data) {
                    return Err(Error::InvalidOwned(index));
                }
                return Ok(None);
            }
            buf[..len].copy_from_slice(data);
            if !self.current.open(iv, tag, &mut buf[..len]) {
                return Ok(None);
            }
        } else {
            if record.len() < 32 {
                return Ok(None);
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
            if diff != 0 {
                return Ok(None);
            }
            if len > MAX {
                return Err(Error::InvalidOwned(index));
            }
            buf[..len].copy_from_slice(data);
            self.legacy.ctr(iv, &mut buf[..len]);
        }
        decode(&buf[..len], index, version)
            .map(Some)
            .ok_or(Error::InvalidOwned(index))
    }

    /// Concatenated (position LE32, length LE32, envelope). Require strictly
    /// increasing positions. Gaps allow independently filtered worker batches.
    pub fn scan(&self, mut bytes: &[u8]) -> Result<Vec<Hit>, Error> {
        let mut hits = Vec::new();
        let mut next = 0;
        while !bytes.is_empty() {
            if bytes.len() < 8 {
                return Err(Error::Frame);
            }
            let pos = u32::from_le_bytes(bytes[..4].try_into().unwrap());
            let len = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
            bytes = &bytes[8..];
            if len > bytes.len() {
                return Err(Error::Frame);
            }
            if pos < next {
                return Err(Error::InvalidIndex);
            }
            if let Some(hit) = self.trial(pos, &bytes[..len])? {
                hits.push(hit);
            }
            next = pos + 1;
            bytes = &bytes[len..];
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
        out.clear();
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
    for i in 0..hits.len() {
        if hits[i].index >= 67108864 || (i > 0 && hits[i - 1].index >= hits[i].index) {
            return Err(Error::InvalidIndex);
        }
        if hits[i].amount == 0 || hits[i].mint != mint {
            continue;
        }
        for j in 0..i {
            if hashes[i].commitment == hashes[j].commitment {
                return Err(Error::Duplicate);
            }
        }
        if !spent[i][0] && !spent[i][1] {
            total += hits[i].amount as u128;
        }
    }
    Ok(total)
}
