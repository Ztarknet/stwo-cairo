use std::array::from_fn;
use std::simd::{u32x16, u64x16};

use stwo_cairo_common::preprocessed_columns::blake2b::{BLAKE2B_SIGMA, N_BLAKE2B_SIGMA_COLS};
use stwo_cairo_common::prover_types::simd::PackedUInt64;

use crate::stwo::prover::backend::simd::m31::PackedM31;

const NUM_INPUT_WORDS_G: usize = 6;
const NUM_OUTPUT_WORDS_G: usize = 4;

/// State indices for the 8 G-function calls in each round.
/// First 4 calls work on columns, last 4 work on diagonals.
pub const G_STATE_INDICES: [[usize; 4]; 8] = [
    [0, 4, 8, 12],
    [1, 5, 9, 13],
    [2, 6, 10, 14],
    [3, 7, 11, 15],
    [0, 5, 10, 15],
    [1, 6, 11, 12],
    [2, 7, 8, 13],
    [3, 4, 9, 14],
];

/// Applies [`u64::rotate_right(N)`] to each element of the vector
#[inline(always)]
fn rotate64<const N: u64>(x: u64x16) -> u64x16 {
    (x >> u64x16::splat(N)) | (x << u64x16::splat(u64::BITS as u64 - N))
}

#[derive(Debug)]
pub struct PackedBlakeTwobG {}

impl PackedBlakeTwobG {
    /// Blake2b G function for 64-bit words.
    /// Takes 6 inputs: a, b, c, d, m0, m1
    /// Returns 4 outputs: a', b', c', d'
    pub fn deduce_output(
        input: [PackedUInt64; NUM_INPUT_WORDS_G],
    ) -> [PackedUInt64; NUM_OUTPUT_WORDS_G] {
        PackedBlakeTwobG::blake2b_g(input.map(|x| x.simd())).map(PackedUInt64::from_simd)
    }

    fn blake2b_g(input: [u64x16; NUM_INPUT_WORDS_G]) -> [u64x16; NUM_OUTPUT_WORDS_G] {
        let [mut a, mut b, mut c, mut d, m0, m1] = input;

        // Blake2b uses rotations: 32, 24, 16, 63 (vs Blake2s: 16, 12, 8, 7)
        a = a + b + m0;
        d ^= a;
        d = rotate64::<32>(d);

        c += d;
        b ^= c;
        b = rotate64::<24>(b);

        a = a + b + m1;
        d ^= a;
        d = rotate64::<16>(d);

        c += d;
        b ^= c;
        b = rotate64::<63>(b);

        [a, b, c, d]
    }
}

#[derive(Debug)]
pub struct PackedTripleXor64 {}

impl PackedTripleXor64 {
    pub fn deduce_output([a, b, c]: [PackedUInt64; 3]) -> PackedUInt64 {
        a ^ b ^ c
    }
}

#[derive(Debug)]
pub struct PackedBlake2bRoundSigma {}

// Alias for the generated code which uses this name
pub type PackedBlakeTwobRoundSigma = PackedBlake2bRoundSigma;

impl PackedBlake2bRoundSigma {
    /// Deduce the sigma permutation for a given round.
    pub fn deduce_output(round: PackedM31) -> [PackedM31; N_BLAKE2B_SIGMA_COLS] {
        Self::packed_sigma(round.into_simd()).map(|v| unsafe { PackedM31::from_simd_unchecked(v) })
    }

    pub fn packed_sigma(round: u32x16) -> [u32x16; N_BLAKE2B_SIGMA_COLS] {
        from_fn(|i| u32x16::from(round.to_array().map(|x| BLAKE2B_SIGMA[x as usize][i])))
    }
}

#[derive(Debug)]
pub struct PackedBlakeTwobRound {}

impl PackedBlakeTwobRound {
    /// Deduce output for a Blake2b round.
    /// Input: (chain, round, (state[16], message_pointer))
    /// Output: (chain, round+1, (new_state[16], message_pointer))
    ///
    /// For blake2b, the state contains the working variables and the message pointer
    /// is used to track which message block we're processing (incremented each round).
    pub fn deduce_output(
        input: (PackedM31, PackedM31, ([PackedUInt64; 16], PackedM31)),
    ) -> (PackedM31, PackedM31, ([PackedUInt64; 16], PackedM31)) {
        let (chain, round, (state, message_pointer)) = input;
        let (chain, round, (state, message_pointer)) = Self::blake2b_round(
            chain.into_simd(),
            round.into_simd(),
            (state.map(|x| x.simd()), message_pointer.into_simd()),
        );

        unsafe {
            (
                PackedM31::from_simd_unchecked(chain),
                PackedM31::from_simd_unchecked(round),
                (
                    state.map(PackedUInt64::from_simd),
                    PackedM31::from_simd_unchecked(message_pointer),
                ),
            )
        }
    }

    fn blake2b_round(
        chain: u32x16,
        round: u32x16,
        (state, message_pointer): ([u64x16; 16], u32x16),
    ) -> (u32x16, u32x16, ([u64x16; 16], u32x16)) {
        // In the compress opcode, the message words are already read and stored
        // in the input state. The "message_pointer" here tracks round number for sigma.
        // The G function calls are done separately in the generated witness code.
        // This function just increments the round counter.
        (chain, round + u32x16::splat(1), (state, message_pointer))
    }
}
