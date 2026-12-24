//! A most-significant-bit-first bit writer for AAC raw data blocks.

#[derive(Clone, Debug, Default)]
pub(super) struct BitWriter {
    bytes: Vec<u8>,
    /// Bits accumulated but not yet flushed to `bytes`, right-aligned.
    accumulator: u64,
    /// How many bits of `accumulator` are live.
    pending: u32,
}

impl BitWriter {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Clears the writer while keeping its allocation.
    pub(super) fn clear(&mut self) {
        self.bytes.clear();
        self.accumulator = 0;
        self.pending = 0;
    }

    /// Writes the low `count` bits of `value`, most significant first.
    /// `count` is at most 32.
    pub(super) fn write(&mut self, value: u32, count: u32) {
        debug_assert!(count <= 32);
        if count == 0 {
            return;
        }
        let masked = u64::from(value) & ((1_u64 << count) - 1);
        self.accumulator = (self.accumulator << count) | masked;
        self.pending += count;
        while self.pending >= 8 {
            self.pending -= 8;
            self.bytes.push((self.accumulator >> self.pending) as u8);
        }
        self.accumulator &= (1_u64 << self.pending) - 1;
    }

    pub(super) fn write_bool(&mut self, value: bool) {
        self.write(u32::from(value), 1);
    }

    /// Total bits written so far.
    pub(super) fn bit_len(&self) -> usize {
        self.bytes.len() * 8 + self.pending as usize
    }

    /// Pads with zero bits up to the next byte boundary.
    pub(super) fn byte_align(&mut self) {
        let remainder = self.pending % 8;
        if remainder != 0 {
            self.write(0, 8 - remainder);
        }
    }

    /// The written bytes, padding a partial final byte with zero bits.
    pub(super) fn into_bytes(mut self) -> Vec<u8> {
        self.byte_align();
        self.bytes
    }
}
