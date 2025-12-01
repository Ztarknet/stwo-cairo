// This file was created by the AIR team.

use crate::components::subroutines::bitwise_xor_num_bits_8::bitwise_xor_num_bits_8_evaluate;
use crate::components::subroutines::bitwise_xor_num_bits_8_b::bitwise_xor_num_bits_8_b_evaluate;
use crate::components::subroutines::split_16_low_part_size_8::split_16_low_part_size_8_evaluate;
use crate::prelude::*;


pub fn xor_rot_64_r_16_evaluate(
    input: [QM31; 8],
    ms_8_bits_col0: QM31,
    ms_8_bits_col1: QM31,
    ms_8_bits_col2: QM31,
    ms_8_bits_col3: QM31,
    ms_8_bits_col4: QM31,
    ms_8_bits_col5: QM31,
    ms_8_bits_col6: QM31,
    ms_8_bits_col7: QM31,
    xor_col8: QM31,
    xor_col9: QM31,
    xor_col10: QM31,
    xor_col11: QM31,
    xor_col12: QM31,
    xor_col13: QM31,
    xor_col14: QM31,
    xor_col15: QM31,
    verify_bitwise_xor_8_lookup_elements: @crate::VerifyBitwiseXor_8Elements,
    verify_bitwise_xor_8_b_lookup_elements: @crate::VerifyBitwiseXor_8_BElements,
    ref verify_bitwise_xor_8_sum_0: QM31,
    ref verify_bitwise_xor_8_sum_1: QM31,
    ref verify_bitwise_xor_8_sum_2: QM31,
    ref verify_bitwise_xor_8_sum_3: QM31,
    ref verify_bitwise_xor_8_b_sum_4: QM31,
    ref verify_bitwise_xor_8_b_sum_5: QM31,
    ref verify_bitwise_xor_8_b_sum_6: QM31,
    ref verify_bitwise_xor_8_b_sum_7: QM31,
    ref sum: QM31,
    domain_vanishing_eval_inv: QM31,
    random_coeff: QM31,
) -> [QM31; 4] {
    let [
        xor_rot_64_r_16_input_limb_0,
        xor_rot_64_r_16_input_limb_1,
        xor_rot_64_r_16_input_limb_2,
        xor_rot_64_r_16_input_limb_3,
        xor_rot_64_r_16_input_limb_4,
        xor_rot_64_r_16_input_limb_5,
        xor_rot_64_r_16_input_limb_6,
        xor_rot_64_r_16_input_limb_7,
    ] =
        input;
    let split_16_low_part_size_8_output_tmp_7a195_1_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_0,
        ms_8_bits_col0,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let split_16_low_part_size_8_output_tmp_7a195_3_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_1,
        ms_8_bits_col1,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let split_16_low_part_size_8_output_tmp_7a195_5_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_2,
        ms_8_bits_col2,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let split_16_low_part_size_8_output_tmp_7a195_7_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_3,
        ms_8_bits_col3,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let split_16_low_part_size_8_output_tmp_7a195_9_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_4,
        ms_8_bits_col4,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let split_16_low_part_size_8_output_tmp_7a195_11_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_5,
        ms_8_bits_col5,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let split_16_low_part_size_8_output_tmp_7a195_13_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_6,
        ms_8_bits_col6,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let split_16_low_part_size_8_output_tmp_7a195_15_limb_0: QM31 =
        split_16_low_part_size_8_evaluate(
        xor_rot_64_r_16_input_limb_7,
        ms_8_bits_col7,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_evaluate(
        [
            split_16_low_part_size_8_output_tmp_7a195_1_limb_0,
            split_16_low_part_size_8_output_tmp_7a195_9_limb_0,
        ],
        xor_col8,
        verify_bitwise_xor_8_lookup_elements,
        ref verify_bitwise_xor_8_sum_0,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_evaluate(
        [ms_8_bits_col0, ms_8_bits_col4],
        xor_col9,
        verify_bitwise_xor_8_lookup_elements,
        ref verify_bitwise_xor_8_sum_1,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_evaluate(
        [
            split_16_low_part_size_8_output_tmp_7a195_3_limb_0,
            split_16_low_part_size_8_output_tmp_7a195_11_limb_0,
        ],
        xor_col10,
        verify_bitwise_xor_8_lookup_elements,
        ref verify_bitwise_xor_8_sum_2,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_evaluate(
        [ms_8_bits_col1, ms_8_bits_col5],
        xor_col11,
        verify_bitwise_xor_8_lookup_elements,
        ref verify_bitwise_xor_8_sum_3,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_b_evaluate(
        [
            split_16_low_part_size_8_output_tmp_7a195_5_limb_0,
            split_16_low_part_size_8_output_tmp_7a195_13_limb_0,
        ],
        xor_col12,
        verify_bitwise_xor_8_b_lookup_elements,
        ref verify_bitwise_xor_8_b_sum_4,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_b_evaluate(
        [ms_8_bits_col2, ms_8_bits_col6],
        xor_col13,
        verify_bitwise_xor_8_b_lookup_elements,
        ref verify_bitwise_xor_8_b_sum_5,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_b_evaluate(
        [
            split_16_low_part_size_8_output_tmp_7a195_7_limb_0,
            split_16_low_part_size_8_output_tmp_7a195_15_limb_0,
        ],
        xor_col14,
        verify_bitwise_xor_8_b_lookup_elements,
        ref verify_bitwise_xor_8_b_sum_6,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    bitwise_xor_num_bits_8_b_evaluate(
        [ms_8_bits_col3, ms_8_bits_col7],
        xor_col15,
        verify_bitwise_xor_8_b_lookup_elements,
        ref verify_bitwise_xor_8_b_sum_7,
        ref sum,
        domain_vanishing_eval_inv,
        random_coeff,
    );
    let xor_rot_16_output_low_tmp_7a195_32_limb_0: QM31 = (xor_col10
        + (xor_col11 * qm31_const::<256, 0, 0, 0>()));
    let xor_rot_16_output_low_tmp_7a195_32_limb_1: QM31 = (xor_col12
        + (xor_col13 * qm31_const::<256, 0, 0, 0>()));
    let xor_rot_16_output_high_tmp_7a195_33_limb_0: QM31 = (xor_col14
        + (xor_col15 * qm31_const::<256, 0, 0, 0>()));
    let xor_rot_16_output_high_tmp_7a195_33_limb_1: QM31 = (xor_col8
        + (xor_col9 * qm31_const::<256, 0, 0, 0>()));
    let xor_rot_16_output_tmp_7a195_34_limb_0: QM31 = xor_rot_16_output_low_tmp_7a195_32_limb_0;
    let xor_rot_16_output_tmp_7a195_34_limb_1: QM31 = xor_rot_16_output_low_tmp_7a195_32_limb_1;
    let xor_rot_16_output_tmp_7a195_34_limb_2: QM31 = xor_rot_16_output_high_tmp_7a195_33_limb_0;
    let xor_rot_16_output_tmp_7a195_34_limb_3: QM31 = xor_rot_16_output_high_tmp_7a195_33_limb_1;

    [
        xor_rot_16_output_tmp_7a195_34_limb_0, xor_rot_16_output_tmp_7a195_34_limb_1,
        xor_rot_16_output_tmp_7a195_34_limb_2, xor_rot_16_output_tmp_7a195_34_limb_3,
    ]
}
