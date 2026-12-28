//! Numbers and names as bytes.

use crate::Wrong;

const FIRST: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a, to tell things apart that nobody has made alike on purpose.
pub fn hash(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(FIRST, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The longest name, and the most of anything in a list.
const LONGEST: usize = 64;

/// Whole numbers are written in as few bytes as they need, seven bits in each.
pub fn number(to: &mut Vec<u8>, mut number: u64) {
    while number > 0x7f {
        to.push(number as u8 | 0x80);
        number >>= 7;
    }
    to.push(number as u8);
}

/// Cut off where it is too long, which none is.
pub fn name(to: &mut Vec<u8>, name: &str) {
    let name = &name.as_bytes()[..name.len().min(LONGEST)];
    to.push(name.len() as u8);
    to.extend(name);
}

/// Small differences in either direction become small numbers.
pub fn difference(to: &mut Vec<u8>, before: u16, now: u16) {
    let by = now.wrapping_sub(before) as i16;
    number(to, u64::from((by << 1 ^ by >> 15) as u16));
}

/// Goes over bytes once. What is missing is an error, never a panic.
#[derive(Clone, Debug)]
pub struct Reader<'a> {
    all: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(all: &'a [u8]) -> Self {
        Self { all, at: 0 }
    }

    /// Everything that has been read.
    pub fn read(&self) -> &'a [u8] {
        &self.all[..self.at]
    }

    pub fn is_done(&self) -> bool {
        self.at == self.all.len()
    }

    pub fn take(&mut self, count: usize) -> Result<&'a [u8], Wrong> {
        let end = self.at.checked_add(count);
        let taken = end.and_then(|end| self.all.get(self.at..end));
        let taken = taken.ok_or(Wrong::Broken("it is cut short"))?;
        self.at += count;
        Ok(taken)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], Wrong> {
        let mut array = [0; N];
        array.copy_from_slice(self.take(N)?);
        Ok(array)
    }

    pub fn byte(&mut self) -> Result<u8, Wrong> {
        self.array().map(|[byte]| byte)
    }

    pub fn u64(&mut self) -> Result<u64, Wrong> {
        self.array().map(u64::from_le_bytes)
    }

    /// A number that has to fit.
    pub fn number<T: TryFrom<u64>>(&mut self) -> Result<T, Wrong> {
        let mut number = 0u64;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            let part = u64::from(byte & 0x7f);
            if shift == 63 && part > 1 {
                break;
            }
            number |= part << shift;
            if byte & 0x80 == 0 {
                return T::try_from(number).map_err(|_| Wrong::Broken("a number is too large"));
            }
        }
        Err(Wrong::Broken("a number is too long"))
    }

    pub fn is(&mut self) -> Result<bool, Wrong> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Wrong::Broken("neither yes nor no")),
        }
    }

    /// How many of something come next.
    pub fn count(&mut self, most: usize) -> Result<usize, Wrong> {
        let count = self.number::<usize>()?;
        let fits = (count <= most).then_some(count);
        fits.ok_or(Wrong::Broken("there are too many of something"))
    }

    pub fn name(&mut self) -> Result<String, Wrong> {
        let count = self.count(LONGEST)?;
        let name = self.take(count)?;
        let plain = |c: &u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'/' | b':');
        if name.is_empty() || !name.iter().all(plain) {
            return Err(Wrong::Broken("a name is none"));
        }
        Ok(name.iter().map(|c| char::from(*c)).collect())
    }

    pub fn difference(&mut self, before: u16) -> Result<u16, Wrong> {
        let by = self.number::<u16>()?;
        Ok(before.wrapping_add(by >> 1 ^ (by & 1).wrapping_neg()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_come_back() {
        let all = [0, 1, 127, 128, 300, u64::from(u32::MAX), u64::MAX];
        let mut bytes = Vec::new();
        for n in all {
            number(&mut bytes, n);
        }
        let mut reader = Reader::new(&bytes);
        assert_eq!(all.map(|_| reader.number::<u64>().unwrap()), all);
        assert!(reader.is_done());
        assert!(reader.number::<u64>().is_err());
        assert!(Reader::new(&[0xff; 20]).number::<u64>().is_err());
        assert!(Reader::new(&[0x80, 0x02]).number::<u8>().is_err());
    }

    #[test]
    fn differences_come_back_and_small_ones_are_short() {
        for (before, now) in [(0, 0), (5, 3), (3, 5), (0, 65535), (65535, 0), (0, 32768)] {
            let mut bytes = Vec::new();
            difference(&mut bytes, before, now);
            assert_eq!(Reader::new(&bytes).difference(before), Ok(now));
            assert!(bytes.len() <= 3);
        }
    }
}
