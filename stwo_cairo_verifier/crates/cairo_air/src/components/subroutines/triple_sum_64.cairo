// This file was created by the AIR team.

use crate::prelude::*;


pub fn triple_sum_64_evaluate(
    input: [QM31; 12],
    triple_sum64_res_limb_0_col0: QM31,
    triple_sum64_res_limb_1_col1: QM31,
    triple_sum64_res_limb_2_col2: QM31,
    triple_sum64_res_limb_3_col3: QM31,
    ref sum: QM31,
    domain_vanishing_eval_inv: QM31,
    random_coeff: QM31,
) -> [QM31; 0] {
    let [
        triple_sum_64_input_a_limb_0,
        triple_sum_64_input_a_limb_1,
        triple_sum_64_input_a_limb_2,
        triple_sum_64_input_a_limb_3,
        triple_sum_64_input_b_limb_0,
        triple_sum_64_input_b_limb_1,
        triple_sum_64_input_b_limb_2,
        triple_sum_64_input_b_limb_3,
        triple_sum_64_input_c_limb_0,
        triple_sum_64_input_c_limb_1,
        triple_sum_64_input_c_limb_2,
        triple_sum_64_input_c_limb_3,
    ] =
        input;
    let carry_0_tmp_46848_1: QM31 = ((((triple_sum_64_input_a_limb_0 + triple_sum_64_input_b_limb_0)
        + triple_sum_64_input_c_limb_0)
        - triple_sum64_res_limb_0_col0)
        * qm31_const::<32768, 0, 0, 0>());

    // Constraint - carry_0 is 0 or 1 or 2
    let constraint_quotient = (((carry_0_tmp_46848_1
        * (carry_0_tmp_46848_1 - qm31_const::<1, 0, 0, 0>()))
        * (carry_0_tmp_46848_1 - qm31_const::<2, 0, 0, 0>())))
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;
    let carry_1_tmp_46848_2: QM31 = (((((triple_sum_64_input_a_limb_1
        + triple_sum_64_input_b_limb_1)
        + triple_sum_64_input_c_limb_1)
        + carry_0_tmp_46848_1)
        - triple_sum64_res_limb_1_col1)
        * qm31_const::<32768, 0, 0, 0>());

    // Constraint - carry_1 is 0 or 1 or 2
    let constraint_quotient = (((carry_1_tmp_46848_2
        * (carry_1_tmp_46848_2 - qm31_const::<1, 0, 0, 0>()))
        * (carry_1_tmp_46848_2 - qm31_const::<2, 0, 0, 0>())))
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;
    let carry_2_tmp_46848_3: QM31 = (((((triple_sum_64_input_a_limb_2
        + triple_sum_64_input_b_limb_2)
        + triple_sum_64_input_c_limb_2)
        + carry_1_tmp_46848_2)
        - triple_sum64_res_limb_2_col2)
        * qm31_const::<32768, 0, 0, 0>());

    // Constraint - carry_2 is 0 or 1 or 2
    let constraint_quotient = (((carry_2_tmp_46848_3
        * (carry_2_tmp_46848_3 - qm31_const::<1, 0, 0, 0>()))
        * (carry_2_tmp_46848_3 - qm31_const::<2, 0, 0, 0>())))
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;
    let carry_3_tmp_46848_4: QM31 = (((((triple_sum_64_input_a_limb_3
        + triple_sum_64_input_b_limb_3)
        + triple_sum_64_input_c_limb_3)
        + carry_2_tmp_46848_3)
        - triple_sum64_res_limb_3_col3)
        * qm31_const::<32768, 0, 0, 0>());

    // Constraint - carry_3 is 0 or 1 or 2
    let constraint_quotient = (((carry_3_tmp_46848_4
        * (carry_3_tmp_46848_4 - qm31_const::<1, 0, 0, 0>()))
        * (carry_3_tmp_46848_4 - qm31_const::<2, 0, 0, 0>())))
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    []
}
