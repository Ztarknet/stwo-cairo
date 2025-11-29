// This file was created by the AIR team.

use crate::prelude::*;


pub fn split_16_low_part_size_15_evaluate(
    input: QM31,
    ms_1_bits_col0: QM31,
    ref sum: QM31,
    domain_vanishing_eval_inv: QM31,
    random_coeff: QM31,
) -> QM31 {
    let split_16_low_part_size_15_input = input;

    (split_16_low_part_size_15_input - (ms_1_bits_col0 * qm31_const::<32768, 0, 0, 0>()))
}
