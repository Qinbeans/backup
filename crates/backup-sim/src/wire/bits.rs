//! Numbers as few bits, one after the other.

use crate::enemies::Kind;

/// As many bits of a number go together, and one more says whether others follow.
const GROUP: u32 = 4;

#[derive(Clone, Debug, Default)]
pub(crate) struct Writer {
    bytes: Vec<u8>,
    /// Bits written so far.
    at: usize,
    /// The kinds of enemies that the other side has heard of. All about one is only said once.
    pub kinds: Vec<Kind>,
}

impl Writer {
    pub fn bit(&mut self, is: bool) {
        if self.at % 8 == 0 {
            self.bytes.push(0);
        }
        if let Some(last) = self.bytes.last_mut() {
            *last |= u8::from(is) << (self.at % 8);
        }
        self.at += 1;
    }

    /// The lowest so many bits of a number.
    pub fn bits(&mut self, number: u32, count: u32) {
        for i in 0..count {
            self.bit(number >> i & 1 == 1);
        }
    }

    /// Any number. The smaller, the shorter.
    pub fn number(&mut self, mut number: u64) {
        loop {
            self.bits(number as u32, GROUP);
            number >>= GROUP;
            self.bit(number > 0);
            if number == 0 {
                return;
            }
        }
    }

    pub fn done(self) -> Vec<u8> {
        self.bytes
    }

    /// Something that has to be there before anything else.
    pub fn byte(&mut self, byte: u8) {
        self.bits(byte.into(), u8::BITS);
    }
}

/// Reads the same again. Whoever wrote the bytes cannot break anything with them: if they end too
/// soon or make no sense, there is no answer.
#[derive(Clone, Debug)]
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    pub kinds: Vec<Kind>,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            at: 0,
            kinds: Vec::new(),
        }
    }

    pub fn bit(&mut self) -> Option<bool> {
        let byte = self.bytes.get(self.at / 8)?;
        let is = byte >> (self.at % 8) & 1 == 1;
        self.at += 1;
        Some(is)
    }

    pub fn bits(&mut self, count: u32) -> Option<u32> {
        (0..count).try_fold(0, |all, i| Some(all | u32::from(self.bit()?) << i))
    }

    pub fn number(&mut self) -> Option<u64> {
        let mut number = 0u64;
        for shift in (0..u64::BITS).step_by(GROUP as usize) {
            number |= u64::from(self.bits(GROUP)?) << shift;
            if !self.bit()? {
                return Some(number);
            }
        }
        None
    }

    /// Whether all of it has been read, but for what fills the last byte.
    pub fn is_done(&self) -> bool {
        self.at.div_ceil(8) == self.bytes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_come_back() {
        let numbers = [0, 1, 15, 16, 255, 70_000, u64::from(u32::MAX), u64::MAX];
        let mut to = Writer::default();
        for number in numbers {
            to.bit(true);
            to.number(number);
        }
        let bytes = to.done();
        let mut from = Reader::new(&bytes);
        for number in numbers {
            assert_eq!((from.bit(), from.number()), (Some(true), Some(number)));
        }
        assert!(from.is_done());
        assert_eq!(from.bits(9), None);
    }

    #[test]
    fn a_number_without_an_end_is_none() {
        assert_eq!(Reader::new(&[0xff; 64]).number(), None);
    }
}
