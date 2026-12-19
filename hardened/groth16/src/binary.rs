pub(crate) type Parsed<T> = Result<T, &'static str>;
pub(crate) struct Reader<'a>(pub &'a [u8]);
impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Parsed<&'a [u8]> {
        if n > self.0.len() {
            return Err("truncated binary");
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    pub fn count(&mut self) -> Parsed<usize> {
        let mut b = [0; 4];
        b.copy_from_slice(self.take(4)?);
        Ok(u32::from_le_bytes(b) as usize)
    }
    pub fn modulus(&mut self, p: [u64; 4]) -> Parsed<()> {
        if self.count()? != 32 || crate::field::decode(self.take(32)?) != Some(p) {
            return Err("wrong field");
        }
        Ok(())
    }
    pub fn size(&self, count: usize, width: usize) -> Parsed<()> {
        if count.checked_mul(width) != Some(self.0.len()) {
            return Err("section size mismatch");
        }
        Ok(())
    }
}

pub(crate) fn sections<'a>(bytes: &'a [u8], magic: &[u8], last: usize) -> Parsed<[&'a [u8]; 10]> {
    let mut f = Reader(bytes);
    if f.take(4)? != magic {
        return Err("wrong file magic");
    }
    let version = f.count()?;
    if version != 1 && version != 2 {
        return Err("unsupported format version");
    }
    let mut sections: [&[u8]; 10] = [&[]; 10];
    let mut seen = [false; 10];
    for _ in 0..f.count()? {
        let id = f.count()?;
        let mut b = [0; 8];
        b.copy_from_slice(f.take(8)?);
        let n = u64::from_le_bytes(b);
        if n > f.0.len() as u64 {
            return Err("invalid section length");
        }
        let data = f.take(n as usize)?;
        if id > 0 && id <= last {
            if seen[id] {
                return Err("duplicate section");
            }
            seen[id] = true;
            sections[id] = data;
        }
    }
    f.size(0, 1)?;
    for &present in &seen[1..=last] {
        if !present {
            return Err("missing section");
        }
    }
    Ok(sections)
}
