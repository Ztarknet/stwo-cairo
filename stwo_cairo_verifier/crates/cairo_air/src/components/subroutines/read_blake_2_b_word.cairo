// This file was created by the AIR team.

use crate::components::subroutines::verify_blake_2_b_word::verify_blake_2_b_word_evaluate;
use crate::prelude::*;


pub fn read_blake_2_b_word_evaluate(
    input: QM31,
    low_16_bits_low_col0: QM31,
    low_16_bits_high_col1: QM31,
    high_16_bits_low_col2: QM31,
    high_16_bits_high_col3: QM31,
    u16_0_7_ms_bits_col4: QM31,
    u16_1_shifted_2_col5: QM31,
    u16_1_5_ms_bits_col6: QM31,
    u16_2_shifted_4_col7: QM31,
    u16_2_3_ms_bits_col8: QM31,
    u16_3_shifted_6_col9: QM31,
    u16_3_1_ms_bit_col10: QM31,
    id_col11: QM31,
    range_check_7_2_5_lookup_elements: @crate::RangeCheck_7_2_5Elements,
    range_check_4_3_6_lookup_elements: @crate::RangeCheck_4_3_6Elements,
    range_check_1_lookup_elements: @crate::RangeCheck_1Elements,
    memory_address_to_id_lookup_elements: @crate::MemoryAddressToIdElements,
    memory_id_to_big_lookup_elements: @crate::MemoryIdToBigElements,
    ref range_check_7_2_5_sum_0: QM31,
    ref range_check_4_3_6_sum_1: QM31,
    ref range_check_1_sum_2: QM31,
    ref memory_address_to_id_sum_3: QM31,
    ref memory_id_to_big_sum_4: QM31,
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
        u16_0_7_ms_bits_col4,
        u16_1_shifted_2_col5,
        u16_1_5_ms_bits_col6,
        u16_2_shifted_4_col7,
        u16_2_3_ms_bits_col8,
        u16_3_shifted_6_col9,
        u16_3_1_ms_bit_col10,
        id_col11,
        range_check_7_2_5_lookup_elements,
        range_check_4_3_6_lookup_elements,
        range_check_1_lookup_elements,
        memory_address_to_id_lookup_elements,
        memory_id_to_big_lookup_elements,
        ref range_check_7_2_5_sum_0,
        ref range_check_4_3_6_sum_1,
        ref range_check_1_sum_2,
        ref memory_address_to_id_sum_3,
        ref memory_id_to_big_sum_4,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );

    []
}
