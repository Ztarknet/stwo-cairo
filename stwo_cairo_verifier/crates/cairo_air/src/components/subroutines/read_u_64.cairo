// This file was created by the AIR team.

use crate::components::subroutines::verify_u_64::verify_u_64_evaluate;
use crate::prelude::*;


pub fn read_u_64_evaluate(
    input: QM31,
    u16_0_col0: QM31,
    u16_1_col1: QM31,
    u16_2_col2: QM31,
    u16_3_col3: QM31,
    u16_0_7_ms_col4: QM31,
    u16_1_14_ms_col5: QM31,
    u16_1_5_ms_col6: QM31,
    u16_2_12_ms_col7: QM31,
    u16_2_3_ms_col8: QM31,
    u16_3_10_ms_col9: QM31,
    u16_3_1_ms_col10: QM31,
    id_col11: QM31,
    range_check_7_2_5_lookup_elements: @crate::RangeCheck_7_2_5Elements,
    range_check_4_3_lookup_elements: @crate::RangeCheck_4_3Elements,
    range_check_6_lookup_elements: @crate::RangeCheck_6Elements,
    memory_address_to_id_lookup_elements: @crate::MemoryAddressToIdElements,
    memory_id_to_big_lookup_elements: @crate::MemoryIdToBigElements,
    ref range_check_7_2_5_sum_0: QM31,
    ref range_check_4_3_sum_1: QM31,
    ref range_check_6_sum_2: QM31,
    ref memory_address_to_id_sum_3: QM31,
    ref memory_id_to_big_sum_4: QM31,
    ref sum: QM31,
    domain_vanishing_eval_inv: QM31,
    random_coeff: QM31,
) -> [QM31; 0] {
    let read_u_64_input = input;
    verify_u_64_evaluate(
        [read_u_64_input, u16_0_col0, u16_1_col1, u16_2_col2, u16_3_col3],
        u16_0_7_ms_col4,
        u16_1_14_ms_col5,
        u16_1_5_ms_col6,
        u16_2_12_ms_col7,
        u16_2_3_ms_col8,
        u16_3_10_ms_col9,
        u16_3_1_ms_col10,
        id_col11,
        range_check_7_2_5_lookup_elements,
        range_check_4_3_lookup_elements,
        range_check_6_lookup_elements,
        memory_address_to_id_lookup_elements,
        memory_id_to_big_lookup_elements,
        ref range_check_7_2_5_sum_0,
        ref range_check_4_3_sum_1,
        ref range_check_6_sum_2,
        ref memory_address_to_id_sum_3,
        ref memory_id_to_big_sum_4,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );

    []
}
