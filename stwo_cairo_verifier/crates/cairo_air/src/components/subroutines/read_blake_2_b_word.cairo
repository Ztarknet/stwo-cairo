// This file was created by the AIR team.

use crate::components::subroutines::verify_blake_2_b_word::verify_blake_2_b_word_evaluate;
use crate::prelude::*;


pub fn read_blake_2_b_word_evaluate(
    input: QM31,
    low_16_bits_low_col0: QM31,
    low_16_bits_high_col1: QM31,
    high_16_bits_low_col2: QM31,
    high_16_bits_high_col3: QM31,
    low_7_ms_bits_col4: QM31,
    high_14_ms_bits_col5: QM31,
    high_5_ms_bits_col6: QM31,
    id_col7: QM31,
    low_7_ms_bits_col8: QM31,
    high_14_ms_bits_col9: QM31,
    high_5_ms_bits_col10: QM31,
    blake2b_word_high_id_col11: QM31,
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
    let read_blake_2_b_word_input = input;
    verify_blake_2_b_word_evaluate(
        [
            read_blake_2_b_word_input, low_16_bits_low_col0, low_16_bits_high_col1,
            high_16_bits_low_col2, high_16_bits_high_col3,
        ],
        low_7_ms_bits_col4,
        high_14_ms_bits_col5,
        high_5_ms_bits_col6,
        id_col7,
        low_7_ms_bits_col8,
        high_14_ms_bits_col9,
        high_5_ms_bits_col10,
        blake2b_word_high_id_col11,
        range_check_7_2_5_lookup_elements,
        memory_address_to_id_lookup_elements,
        memory_id_to_big_lookup_elements,
        ref range_check_7_2_5_sum_0,
        ref memory_address_to_id_sum_1,
        ref memory_id_to_big_sum_2,
        ref range_check_7_2_5_sum_3,
        ref memory_address_to_id_sum_4,
        ref memory_id_to_big_sum_5,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );

    []
}
