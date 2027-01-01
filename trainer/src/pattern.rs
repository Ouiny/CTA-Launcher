//! Code of the game found by its bytes (`Pattern`) or by where its fixed bytes are and their hash (`Shape`).
//!
//! `Shape` and its hash follow Mandy 2.2.6 `crates/leonida-core/src/title_code.rs` (GPL-3.0-or-later).

/// A run of bytes to look for; `None` is any byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern(Vec<Option<u8>>);

impl Pattern {
    /// From text like `"8B 86 ?? ?? 00 00"`.
    pub fn parse(text: &str) -> Option<Pattern> {
        let bytes = text
            .split_ascii_whitespace()
            .map(|t| match t {
                "??" => Some(None),
                t if t.len() == 2 => u8::from_str_radix(t, 16).ok().map(Some),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        bytes.iter().any(Option::is_some).then_some(Pattern(bytes))
    }

    fn matches(&self, code: &[u8]) -> bool {
        code.len() >= self.0.len() && self.0.iter().zip(code).all(|(want, have)| want.is_none_or(|w| w == *have))
    }

    /// Where it is in `code`, in order, `limit` places at most.
    pub fn find(&self, code: &[u8], limit: usize) -> Vec<usize> {
        let mut found = Vec::new();
        let Some((lead, byte)) = self.0.iter().enumerate().find_map(|(i, b)| b.map(|b| (i, b))) else { return found };
        let mut from = lead;
        while found.len() < limit && from < code.len() {
            let Some(step) = code[from..].iter().position(|&b| b == byte) else { break };
            let start = from + step - lead;
            if self.matches(&code[start..]) {
                found.push(start);
            }
            from += step + 1;
        }
        found
    }
}

/// `len` bytes, of which those of `fixed` (from where, how many; in order) have the FNV-1a `hash`; eight of them at
/// `lead` are looked at first, by sixteen bits mixed from them.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub len: usize,
    pub fixed: &'static [(usize, usize)],
    pub hash: u64,
    pub lead: usize,
    pub mixed: u16,
}

pub fn fnv1a(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

pub fn mix(eight: [u8; 8]) -> u16 {
    (u64::from_le_bytes(eight).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 48) as u16
}

impl Shape {
    pub fn hash_of(fixed: &[(usize, usize)], code: &[u8]) -> u64 {
        fnv1a(fixed.iter().flat_map(|&(at, many)| code[at..at + many].iter().copied()))
    }

    pub fn find(&self, code: &[u8], limit: usize) -> Vec<usize> {
        let Some(last) = code.len().checked_sub(self.len) else { return Vec::new() };
        code[self.lead..self.lead + last + 8]
            .windows(8)
            .enumerate()
            .filter(|(_, eight)| mix((*eight).try_into().unwrap_or_default()) == self.mixed)
            .map(|(start, _)| start)
            .filter(|&start| Self::hash_of(self.fixed, &code[start..start + self.len]) == self.hash)
            .take(limit)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_is_found_with_any_byte_in_it() {
        let p = Pattern::parse("?? 10 ?? 30").unwrap();
        assert_eq!(p.find(&[9, 0x10, 7, 0x30, 0x10, 0x10, 0, 0x30], 9), [0, 4]);
        assert_eq!(p.find(&[9, 0x10, 7, 0x30, 0x10, 0x10, 0, 0x30], 1), [0]);
        assert_eq!(p.find(&[0x10, 0x10, 0x30], 9), []);
        for bad in ["", "?? ??", "1", "GG", "123"] {
            assert!(Pattern::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_shape_is_its_fixed_bytes_and_no_other() {
        assert_eq!(fnv1a(b"foobar".iter().copied()), 0x8594_4171_f739_67e8);
        let ours = *b"leonida--of ours--!!";
        const FIXED: &[(usize, usize)] = &[(0, 3), (6, 10), (18, 1)];
        let shape = Shape { len: 20, fixed: FIXED, hash: Shape::hash_of(FIXED, &ours), lead: 7, mixed: mix(*b"--of our") };
        for at in 0..ours.len() {
            let mut other = ours;
            other[at] ^= 1;
            let fixed = FIXED.iter().any(|&(from, many)| (from..from + many).contains(&at));
            assert_eq!(shape.find(&other, 2).len(), usize::from(!fixed), "{at}");
        }
        assert_eq!(shape.find(&[&[0u8; 5][..], &ours, &ours].concat(), 9), [5, 25]);
        assert!(shape.find(&ours[..19], 9).is_empty());
    }
}
