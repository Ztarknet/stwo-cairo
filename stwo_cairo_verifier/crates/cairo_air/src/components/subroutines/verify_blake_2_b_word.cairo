// This file was created by the AIR team.

use crate::components::subroutines::mem_verify::mem_verify_evaluate;
use crate::prelude::*;


pub fn verify_blake_2_b_word_evaluate(
    input: [QM31; 5],
    low_7_ms_bits_col0: QM31,
    high_14_ms_bits_col1: QM31,
    high_5_ms_bits_col2: QM31,
    id_col3: QM31,
    low_7_ms_bits_col4: QM31,
    high_14_ms_bits_col5: QM31,
    high_5_ms_bits_col6: QM31,
    blake2b_word_high_id_col7: QM31,
    range_check_7_2_5_lookup_elements: @crate::RangeCheck_7_2_5Elements,
    memory_address_to_id_lookup_elements: @crate::MemoryAddressToIdElements,
    memory_id_to_big_lookup_elements: @crate::MemoryIdToBigElements,
    ref range_check_7_2_5_sum_0: QM31,
    ref memory_address_to_id_sum_1: QM31,
    ref memory_id_to_big_sum_2: QM31,
    ref range_check_7_2_5_sum_3: QM31,
    ref memory_address_to_id_sum_4: QM31,
    ref memory_id_to_big_sum_5: QM31,
    ref sum: QM31,
    domain_vanishing_eval_inv: QM31,
    random_coeff: QM31,
) -> [QM31; 0] {
    let [
        verify_blake_2_b_word_input_limb_0,
        verify_blake_2_b_word_input_limb_1,
        verify_blake_2_b_word_input_limb_2,
        verify_blake_2_b_word_input_limb_3,
        verify_blake_2_b_word_input_limb_4,
    ] =
        input;

    range_check_7_2_5_sum_0 = range_check_7_2_5_lookup_elements
        .combine_qm31(
            [
                low_7_ms_bits_col0,
                (verify_blake_2_b_word_input_limb_2
                    - (high_14_ms_bits_col1 * qm31_const::<4, 0, 0, 0>())),
                high_5_ms_bits_col2,
            ],
        );
    mem_verify_evaluate(
        [
            verify_blake_2_b_word_input_limb_0,
            (verify_blake_2_b_word_input_limb_1
                - (low_7_ms_bits_col0 * qm31_const::<512, 0, 0, 0>())),
            (low_7_ms_bits_col0
                + ((verify_blake_2_b_word_input_limb_2
                    - (high_14_ms_bits_col1 * qm31_const::<4, 0, 0, 0>()))
                    * qm31_const::<128, 0, 0, 0>())),
            (high_14_ms_bits_col1 - (high_5_ms_bits_col2 * qm31_const::<512, 0, 0, 0>())),
            high_5_ms_bits_col2, qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(),
        ],
        id_col3,
        memory_address_to_id_lookup_elements,
        memory_id_to_big_lookup_elements,
        ref memory_address_to_id_sum_1,
        ref memory_id_to_big_sum_2,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );

    range_check_7_2_5_sum_3 = range_check_7_2_5_lookup_elements
        .combine_qm31(
            [
                low_7_ms_bits_col4,
                (verify_blake_2_b_word_input_limb_4
                    - (high_14_ms_bits_col5 * qm31_const::<4, 0, 0, 0>())),
                high_5_ms_bits_col6,
            ],
        );
    mem_verify_evaluate(
        [
            (verify_blake_2_b_word_input_limb_0 + qm31_const::<1, 0, 0, 0>()),
            (verify_blake_2_b_word_input_limb_3
                - (low_7_ms_bits_col4 * qm31_const::<512, 0, 0, 0>())),
            (low_7_ms_bits_col4
                + ((verify_blake_2_b_word_input_limb_4
                    - (high_14_ms_bits_col5 * qm31_const::<4, 0, 0, 0>()))
                    * qm31_const::<128, 0, 0, 0>())),
            (high_14_ms_bits_col5 - (high_5_ms_bits_col6 * qm31_const::<512, 0, 0, 0>())),
            high_5_ms_bits_col6, qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(),
        ],
        blake2b_word_high_id_col7,
        memory_address_to_id_lookup_elements,
        memory_id_to_big_lookup_elements,
        ref memory_address_to_id_sum_4,
        ref memory_id_to_big_sum_5,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );

    []
}
