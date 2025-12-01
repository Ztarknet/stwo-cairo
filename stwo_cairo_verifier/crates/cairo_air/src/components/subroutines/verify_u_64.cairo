// This file was created by the AIR team.

use crate::components::subroutines::mem_verify::mem_verify_evaluate;
use crate::prelude::*;


pub fn verify_u_64_evaluate(
    input: [QM31; 5],
    u16_0_7_ms_col0: QM31,
    u16_1_14_ms_col1: QM31,
    u16_1_5_ms_col2: QM31,
    u16_2_12_ms_col3: QM31,
    u16_2_3_ms_col4: QM31,
    u16_3_10_ms_col5: QM31,
    u16_3_1_ms_col6: QM31,
    id_col7: QM31,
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
    let [
        verify_u_64_input_limb_0,
        verify_u_64_input_limb_1,
        verify_u_64_input_limb_2,
        verify_u_64_input_limb_3,
        verify_u_64_input_limb_4,
    ] =
        input;
    let u16_1_2_ls_tmp_110a2_2: QM31 = (verify_u_64_input_limb_2
        - (u16_1_14_ms_col1 * qm31_const::<4, 0, 0, 0>()));
    let u16_2_4_ls_tmp_110a2_5: QM31 = (verify_u_64_input_limb_3
        - (u16_2_12_ms_col3 * qm31_const::<16, 0, 0, 0>()));
    let u16_3_6_ls_tmp_110a2_8: QM31 = (verify_u_64_input_limb_4
        - (u16_3_10_ms_col5 * qm31_const::<64, 0, 0, 0>()));

    range_check_7_2_5_sum_0 = range_check_7_2_5_lookup_elements
        .combine_qm31([u16_0_7_ms_col0, u16_1_2_ls_tmp_110a2_2, u16_1_5_ms_col2]);

    range_check_4_3_sum_1 = range_check_4_3_lookup_elements
        .combine_qm31([u16_2_4_ls_tmp_110a2_5, u16_2_3_ms_col4]);

    range_check_6_sum_2 = range_check_6_lookup_elements.combine_qm31([u16_3_6_ls_tmp_110a2_8]);

    // Constraint - u16_3_1_ms is 0 or 1
    let constraint_quotient = ((u16_3_1_ms_col6 * (u16_3_1_ms_col6 - qm31_const::<1, 0, 0, 0>())))
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;
    mem_verify_evaluate(
        [
            verify_u_64_input_limb_0,
            (verify_u_64_input_limb_1 - (u16_0_7_ms_col0 * qm31_const::<512, 0, 0, 0>())),
            (u16_0_7_ms_col0 + (u16_1_2_ls_tmp_110a2_2 * qm31_const::<128, 0, 0, 0>())),
            (u16_1_14_ms_col1 - (u16_1_5_ms_col2 * qm31_const::<512, 0, 0, 0>())),
            (u16_1_5_ms_col2 + (u16_2_4_ls_tmp_110a2_5 * qm31_const::<32, 0, 0, 0>())),
            (u16_2_12_ms_col3 - (u16_2_3_ms_col4 * qm31_const::<512, 0, 0, 0>())),
            (u16_2_3_ms_col4 + (u16_3_6_ls_tmp_110a2_8 * qm31_const::<8, 0, 0, 0>())),
            (u16_3_10_ms_col5 - (u16_3_1_ms_col6 * qm31_const::<512, 0, 0, 0>())), u16_3_1_ms_col6,
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
        ],
        id_col7,
        memory_address_to_id_lookup_elements,
        memory_id_to_big_lookup_elements,
        ref memory_address_to_id_sum_3,
        ref memory_id_to_big_sum_4,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );

    []
}
