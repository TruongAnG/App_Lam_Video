//! The AAC-LC analysis filter bank: sine windows, the four window sequences,
//! and a forward MDCT computed through a quarter-length complex FFT.
//!
//! The MDCT is the one ISO/IEC 14496-3 defines (subpart 4, 4.6.11), scaled so
//! that the specification's inverse transform, windowing and overlap-add give
//! back the input exactly:
//! `X[k] = 2 * sum(z[n] * cos(2 * pi / N * (n + n0) * (k + 1/2)))` with
//! `n0 = (N / 2 + 1) / 2`.

use std::f64::consts::PI;

/// The four AAC window sequences, numbered as `window_sequence` codes them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WindowSequence {
    OnlyLong = 0,
    LongStart = 1,
    EightShort = 2,
    LongStop = 3,
}

impl WindowSequence {
    /// Whether the block's right half overlaps a short window, so the next
    /// block has to start with one.
    pub(super) fn ends_short(self) -> bool {
        matches!(self, Self::LongStart | Self::EightShort)
    }

    /// The sequence for a block, given the previous block's, whether this
    /// block holds a transient, and whether the next one does.
    pub(super) fn choose(previous: Self, short: bool, next_short: bool) -> Self {
        if short || (previous.ends_short() && next_short) {
            // A block between two short ones cannot both stop and start a
            // short run, so it stays short itself.
            Self::EightShort
        } else if previous.ends_short() {
            Self::LongStop
        } else if next_short {
            Self::LongStart
        } else {
            Self::OnlyLong
        }
    }
}

/// Long frame length: 1024 coefficients from 2048 windowed samples.
pub(super) const LONG: usize = 1024;
/// Short window length: 128 coefficients from 256 windowed samples.
pub(super) const SHORT: usize = 128;
/// Where the first of the eight short windows starts inside a 2048-sample
/// block (and where a start window's flat top ends).
const SHORT_OFFSET: usize = (LONG - SHORT) / 2;

/// One MDCT size: `n` windowed input samples to `n / 2` coefficients.
struct Mdct {
    n: usize,
    /// Pre-twiddles `exp(-i * pi * (4j + 1) / (4M))`, `M = n / 2`.
    pre: Vec<(f64, f64)>,
    /// Post-twiddles `exp(-i * pi * k / M)`.
    post: Vec<(f64, f64)>,
    fft: Fft,
}

impl Mdct {
    fn new(n: usize) -> Self {
        let m = n / 2;
        let quarter = n / 4;
        let pre = (0..quarter)
            .map(|j| {
                let angle = -PI * (4 * j + 1) as f64 / (4 * m) as f64;
                (angle.cos(), angle.sin())
            })
            .collect();
        let post = (0..quarter)
            .map(|k| {
                let angle = -PI * k as f64 / m as f64;
                (angle.cos(), angle.sin())
            })
            .collect();
        Self { n, pre, post, fft: Fft::new(quarter) }
    }

    /// Transforms `input` (already windowed, `n` samples) into `output`
    /// (`n / 2` coefficients).
    fn forward(&self, input: &[f32], output: &mut [f32]) {
        let n = self.n;
        let m = n / 2;
        let half = m / 2;
        debug_assert_eq!(input.len(), n);
        debug_assert_eq!(output.len(), m);
        // Fold the four quarters (a, b, c, d) into the DCT-IV input
        // (-c_reversed - d, a - b_reversed).
        let mut folded = vec![0.0_f64; m];
        for j in 0..half {
            folded[j] = -f64::from(input[m + half - 1 - j]) - f64::from(input[m + half + j]);
            folded[half + j] = f64::from(input[j]) - f64::from(input[m - 1 - j]);
        }
        // DCT-IV of length M through an M/2-point complex FFT.
        let mut buffer: Vec<(f64, f64)> = (0..half)
            .map(|j| {
                let (re, im) = (folded[2 * j], folded[m - 1 - 2 * j]);
                let (c, s) = self.pre[j];
                (re * c - im * s, re * s + im * c)
            })
            .collect();
        self.fft.forward(&mut buffer);
        for k in 0..half {
            let (re, im) = buffer[k];
            let (c, s) = self.post[k];
            let (out_re, out_im) = (re * c - im * s, re * s + im * c);
            output[2 * k] = (2.0 * out_re) as f32;
            output[m - 1 - 2 * k] = (-2.0 * out_im) as f32;
        }
    }
}

/// An iterative radix-2 complex FFT of a fixed power-of-two size.
struct Fft {
    size: usize,
    twiddles: Vec<(f64, f64)>,
    bit_reverse: Vec<usize>,
}

impl Fft {
    fn new(size: usize) -> Self {
        assert!(size.is_power_of_two());
        let bits = size.trailing_zeros();
        let bit_reverse =
            (0..size).map(|index| if bits == 0 { 0 } else { index.reverse_bits() >> (usize::BITS - bits) }).collect();
        let twiddles = (0..size / 2)
            .map(|k| {
                let angle = -2.0 * PI * k as f64 / size as f64;
                (angle.cos(), angle.sin())
            })
            .collect();
        Self { size, twiddles, bit_reverse }
    }

    fn forward(&self, data: &mut [(f64, f64)]) {
        debug_assert_eq!(data.len(), self.size);
        for (index, &target) in self.bit_reverse.iter().enumerate() {
            if target > index {
                data.swap(index, target);
            }
        }
        let mut length = 2;
        while length <= self.size {
            let stride = self.size / length;
            for start in (0..self.size).step_by(length) {
                for offset in 0..length / 2 {
                    let (c, s) = self.twiddles[offset * stride];
                    let (re, im) = data[start + offset + length / 2];
                    let rotated = (re * c - im * s, re * s + im * c);
                    let even = data[start + offset];
                    data[start + offset] = (even.0 + rotated.0, even.1 + rotated.1);
                    data[start + offset + length / 2] = (even.0 - rotated.0, even.1 - rotated.1);
                }
            }
            length *= 2;
        }
    }
}

/// The analysis filter bank for one channel configuration: both MDCT sizes
/// and both sine windows.
pub(super) struct FilterBank {
    long: Mdct,
    short: Mdct,
    long_window: Vec<f32>,
    short_window: Vec<f32>,
}

impl FilterBank {
    pub(super) fn new() -> Self {
        let sine = |length: usize| -> Vec<f32> {
            (0..length).map(|n| (PI / length as f64 * (n as f64 + 0.5)).sin() as f32).collect()
        };
        Self {
            long: Mdct::new(2 * LONG),
            short: Mdct::new(2 * SHORT),
            long_window: sine(2 * LONG),
            short_window: sine(2 * SHORT),
        }
    }

    /// Windows one 2048-sample block for `sequence` and transforms it into
    /// 1024 coefficients: one long spectrum, or for
    /// [`WindowSequence::EightShort`] eight consecutive 128-coefficient
    /// short spectra.
    pub(super) fn analyze(&self, block: &[f32], sequence: WindowSequence, output: &mut [f32]) {
        debug_assert_eq!(block.len(), 2 * LONG);
        debug_assert_eq!(output.len(), LONG);
        if sequence == WindowSequence::EightShort {
            let mut windowed = [0.0_f32; 2 * SHORT];
            for window in 0..8 {
                let start = SHORT_OFFSET + window * SHORT;
                for (n, sample) in windowed.iter_mut().enumerate() {
                    *sample = block[start + n] * self.short_window[n];
                }
                self.short.forward(&windowed, &mut output[window * SHORT..(window + 1) * SHORT]);
            }
            return;
        }
        let mut windowed = vec![0.0_f32; 2 * LONG];
        for n in 0..2 * LONG {
            windowed[n] = block[n] * self.long_window_value(sequence, n);
        }
        self.long.forward(&windowed, output);
    }

    /// The long-block window `sequence` applies at sample `n` of 2048.
    fn long_window_value(&self, sequence: WindowSequence, n: usize) -> f32 {
        let short_start = SHORT_OFFSET;
        let short_end = SHORT_OFFSET + SHORT;
        match (sequence, n < LONG) {
            (WindowSequence::LongStop, true) => {
                if n < short_start {
                    0.0
                } else if n < short_end {
                    self.short_window[n - short_start]
                } else {
                    1.0
                }
            }
            (WindowSequence::LongStart, false) => {
                let m = n - LONG;
                if m < short_start {
                    1.0
                } else if m < short_end {
                    self.short_window[SHORT + m - short_start]
                } else {
                    0.0
                }
            }
            _ => self.long_window[n],
        }
    }
}
