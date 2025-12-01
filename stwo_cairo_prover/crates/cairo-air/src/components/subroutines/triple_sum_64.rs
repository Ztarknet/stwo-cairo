// This file was created by the AIR team.

use crate::components::prelude::*;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct TripleSum64 {}

impl TripleSum64 {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [triple_sum_64_input_a_limb_0, triple_sum_64_input_a_limb_1, triple_sum_64_input_a_limb_2, triple_sum_64_input_a_limb_3, triple_sum_64_input_b_limb_0, triple_sum_64_input_b_limb_1, triple_sum_64_input_b_limb_2, triple_sum_64_input_b_limb_3, triple_sum_64_input_c_limb_0, triple_sum_64_input_c_limb_1, triple_sum_64_input_c_limb_2, triple_sum_64_input_c_limb_3]: [E::F; 12],
        triple_sum64_res_limb_0_col0: E::F,
        triple_sum64_res_limb_1_col1: E::F,
        triple_sum64_res_limb_2_col2: E::F,
        triple_sum64_res_limb_3_col3: E::F,
        eval: &mut E,
    ) -> [E::F; 0] {
        let M31_1 = E::F::from(M31::from(1));
        let M31_2 = E::F::from(M31::from(2));
        let M31_32768 = E::F::from(M31::from(32768));

        let carry_0_tmp_46848_1 = eval.add_intermediate(
            ((((triple_sum_64_input_a_limb_0.clone() + triple_sum_64_input_b_limb_0.clone())
                + triple_sum_64_input_c_limb_0.clone())
                - triple_sum64_res_limb_0_col0.clone())
                * M31_32768.clone()),
        );
        // carry_0 is 0 or 1 or 2.
        eval.add_constraint(
            ((carry_0_tmp_46848_1.clone() * (carry_0_tmp_46848_1.clone() - M31_1.clone()))
                * (carry_0_tmp_46848_1.clone() - M31_2.clone())),
        );
        let carry_1_tmp_46848_2 = eval.add_intermediate(
            (((((triple_sum_64_input_a_limb_1.clone() + triple_sum_64_input_b_limb_1.clone())
                + triple_sum_64_input_c_limb_1.clone())
                + carry_0_tmp_46848_1.clone())
                - triple_sum64_res_limb_1_col1.clone())
                * M31_32768.clone()),
        );
        // carry_1 is 0 or 1 or 2.
        eval.add_constraint(
            ((carry_1_tmp_46848_2.clone() * (carry_1_tmp_46848_2.clone() - M31_1.clone()))
                * (carry_1_tmp_46848_2.clone() - M31_2.clone())),
        );
        let carry_2_tmp_46848_3 = eval.add_intermediate(
            (((((triple_sum_64_input_a_limb_2.clone() + triple_sum_64_input_b_limb_2.clone())
                + triple_sum_64_input_c_limb_2.clone())
                + carry_1_tmp_46848_2.clone())
                - triple_sum64_res_limb_2_col2.clone())
                * M31_32768.clone()),
        );
        // carry_2 is 0 or 1 or 2.
        eval.add_constraint(
            ((carry_2_tmp_46848_3.clone() * (carry_2_tmp_46848_3.clone() - M31_1.clone()))
                * (carry_2_tmp_46848_3.clone() - M31_2.clone())),
        );
        let carry_3_tmp_46848_4 = eval.add_intermediate(
            (((((triple_sum_64_input_a_limb_3.clone() + triple_sum_64_input_b_limb_3.clone())
                + triple_sum_64_input_c_limb_3.clone())
                + carry_2_tmp_46848_3.clone())
                - triple_sum64_res_limb_3_col3.clone())
                * M31_32768.clone()),
        );
        // carry_3 is 0 or 1 or 2.
        eval.add_constraint(
            ((carry_3_tmp_46848_4.clone() * (carry_3_tmp_46848_4.clone() - M31_1.clone()))
                * (carry_3_tmp_46848_4.clone() - M31_2.clone())),
        );
        []
    }
}
