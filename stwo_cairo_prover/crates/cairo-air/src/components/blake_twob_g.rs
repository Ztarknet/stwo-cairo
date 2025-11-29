// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::triple_sum_64::TripleSum64;
use crate::components::subroutines::xor_rot_64_r_16::XorRot64R16;
use crate::components::subroutines::xor_rot_64_r_24::XorRot64R24;
use crate::components::subroutines::xor_rot_64_r_32::XorRot64R32;
use crate::components::subroutines::xor_rot_64_r_63::XorRot64R63;

pub const N_TRACE_COLUMNS: usize = 109;
pub const RELATION_USES_PER_ROW: [RelationUse; 2] = [
    RelationUse {
        relation_id: "VerifyBitwiseXor_8",
        uses: 16,
    },
    RelationUse {
        relation_id: "VerifyBitwiseXor_8_B",
        uses: 16,
    },
];

pub struct Eval {
    pub claim: Claim,
    pub verify_bitwise_xor_8_lookup_elements: relations::VerifyBitwiseXor_8,
    pub verify_bitwise_xor_8_b_lookup_elements: relations::VerifyBitwiseXor_8_B,
    pub blake_twob_g_lookup_elements: relations::BlakeTwobG,
}

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize, CairoDeserialize)]
pub struct Claim {
    pub log_size: u32,
}
impl Claim {
    pub fn log_sizes(&self) -> TreeVec<Vec<u32>> {
        let trace_log_sizes = vec![self.log_size; N_TRACE_COLUMNS];
        let interaction_log_sizes = vec![self.log_size; SECURE_EXTENSION_DEGREE * 17];
        TreeVec::new(vec![vec![], trace_log_sizes, interaction_log_sizes])
    }

    pub fn mix_into(&self, channel: &mut impl Channel) {
        channel.mix_u64(self.log_size as u64);
    }
}

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize, CairoDeserialize)]
pub struct InteractionClaim {
    pub claimed_sum: SecureField,
}
impl InteractionClaim {
    pub fn mix_into(&self, channel: &mut impl Channel) {
        channel.mix_felts(&[self.claimed_sum]);
    }
}

pub type Component = FrameworkComponent<Eval>;

impl FrameworkEval for Eval {
    fn log_size(&self) -> u32 {
        self.claim.log_size
    }

    fn max_constraint_log_degree_bound(&self) -> u32 {
        self.log_size() + 1
    }

    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    fn evaluate<E: EvalAtRow>(&self, mut eval: E) -> E {
        let M31_0 = E::F::from(M31::from(0));
        let input_limb_0_col0 = eval.next_trace_mask();
        let input_limb_1_col1 = eval.next_trace_mask();
        let input_limb_2_col2 = eval.next_trace_mask();
        let input_limb_3_col3 = eval.next_trace_mask();
        let input_limb_4_col4 = eval.next_trace_mask();
        let input_limb_5_col5 = eval.next_trace_mask();
        let input_limb_6_col6 = eval.next_trace_mask();
        let input_limb_7_col7 = eval.next_trace_mask();
        let input_limb_8_col8 = eval.next_trace_mask();
        let input_limb_9_col9 = eval.next_trace_mask();
        let input_limb_10_col10 = eval.next_trace_mask();
        let input_limb_11_col11 = eval.next_trace_mask();
        let input_limb_12_col12 = eval.next_trace_mask();
        let input_limb_13_col13 = eval.next_trace_mask();
        let input_limb_14_col14 = eval.next_trace_mask();
        let input_limb_15_col15 = eval.next_trace_mask();
        let input_limb_16_col16 = eval.next_trace_mask();
        let input_limb_17_col17 = eval.next_trace_mask();
        let input_limb_18_col18 = eval.next_trace_mask();
        let input_limb_19_col19 = eval.next_trace_mask();
        let input_limb_20_col20 = eval.next_trace_mask();
        let input_limb_21_col21 = eval.next_trace_mask();
        let input_limb_22_col22 = eval.next_trace_mask();
        let input_limb_23_col23 = eval.next_trace_mask();
        let triple_sum64_res_limb_0_col24 = eval.next_trace_mask();
        let triple_sum64_res_limb_1_col25 = eval.next_trace_mask();
        let triple_sum64_res_limb_2_col26 = eval.next_trace_mask();
        let triple_sum64_res_limb_3_col27 = eval.next_trace_mask();
        let ms_8_bits_col28 = eval.next_trace_mask();
        let ms_8_bits_col29 = eval.next_trace_mask();
        let xor_col30 = eval.next_trace_mask();
        let xor_col31 = eval.next_trace_mask();
        let ms_8_bits_col32 = eval.next_trace_mask();
        let ms_8_bits_col33 = eval.next_trace_mask();
        let xor_col34 = eval.next_trace_mask();
        let xor_col35 = eval.next_trace_mask();
        let ms_8_bits_col36 = eval.next_trace_mask();
        let ms_8_bits_col37 = eval.next_trace_mask();
        let xor_col38 = eval.next_trace_mask();
        let xor_col39 = eval.next_trace_mask();
        let ms_8_bits_col40 = eval.next_trace_mask();
        let ms_8_bits_col41 = eval.next_trace_mask();
        let xor_col42 = eval.next_trace_mask();
        let xor_col43 = eval.next_trace_mask();
        let triple_sum64_res_limb_0_col44 = eval.next_trace_mask();
        let triple_sum64_res_limb_1_col45 = eval.next_trace_mask();
        let triple_sum64_res_limb_2_col46 = eval.next_trace_mask();
        let triple_sum64_res_limb_3_col47 = eval.next_trace_mask();
        let ms_8_bits_col48 = eval.next_trace_mask();
        let ms_8_bits_col49 = eval.next_trace_mask();
        let xor_col50 = eval.next_trace_mask();
        let xor_col51 = eval.next_trace_mask();
        let ms_8_bits_col52 = eval.next_trace_mask();
        let ms_8_bits_col53 = eval.next_trace_mask();
        let xor_col54 = eval.next_trace_mask();
        let xor_col55 = eval.next_trace_mask();
        let ms_8_bits_col56 = eval.next_trace_mask();
        let ms_8_bits_col57 = eval.next_trace_mask();
        let xor_col58 = eval.next_trace_mask();
        let xor_col59 = eval.next_trace_mask();
        let ms_8_bits_col60 = eval.next_trace_mask();
        let ms_8_bits_col61 = eval.next_trace_mask();
        let xor_col62 = eval.next_trace_mask();
        let xor_col63 = eval.next_trace_mask();
        let triple_sum64_res_limb_0_col64 = eval.next_trace_mask();
        let triple_sum64_res_limb_1_col65 = eval.next_trace_mask();
        let triple_sum64_res_limb_2_col66 = eval.next_trace_mask();
        let triple_sum64_res_limb_3_col67 = eval.next_trace_mask();
        let ms_8_bits_col68 = eval.next_trace_mask();
        let ms_8_bits_col69 = eval.next_trace_mask();
        let xor_col70 = eval.next_trace_mask();
        let xor_col71 = eval.next_trace_mask();
        let ms_8_bits_col72 = eval.next_trace_mask();
        let ms_8_bits_col73 = eval.next_trace_mask();
        let xor_col74 = eval.next_trace_mask();
        let xor_col75 = eval.next_trace_mask();
        let ms_8_bits_col76 = eval.next_trace_mask();
        let ms_8_bits_col77 = eval.next_trace_mask();
        let xor_col78 = eval.next_trace_mask();
        let xor_col79 = eval.next_trace_mask();
        let ms_8_bits_col80 = eval.next_trace_mask();
        let ms_8_bits_col81 = eval.next_trace_mask();
        let xor_col82 = eval.next_trace_mask();
        let xor_col83 = eval.next_trace_mask();
        let triple_sum64_res_limb_0_col84 = eval.next_trace_mask();
        let triple_sum64_res_limb_1_col85 = eval.next_trace_mask();
        let triple_sum64_res_limb_2_col86 = eval.next_trace_mask();
        let triple_sum64_res_limb_3_col87 = eval.next_trace_mask();
        let ms_8_bits_col88 = eval.next_trace_mask();
        let ms_8_bits_col89 = eval.next_trace_mask();
        let xor_col90 = eval.next_trace_mask();
        let xor_col91 = eval.next_trace_mask();
        let ms_8_bits_col92 = eval.next_trace_mask();
        let ms_8_bits_col93 = eval.next_trace_mask();
        let xor_col94 = eval.next_trace_mask();
        let xor_col95 = eval.next_trace_mask();
        let ms_8_bits_col96 = eval.next_trace_mask();
        let ms_8_bits_col97 = eval.next_trace_mask();
        let xor_col98 = eval.next_trace_mask();
        let xor_col99 = eval.next_trace_mask();
        let ms_8_bits_col100 = eval.next_trace_mask();
        let ms_8_bits_col101 = eval.next_trace_mask();
        let xor_col102 = eval.next_trace_mask();
        let xor_col103 = eval.next_trace_mask();
        let ms_1_bits_col104 = eval.next_trace_mask();
        let ms_1_bits_col105 = eval.next_trace_mask();
        let ms_1_bits_col106 = eval.next_trace_mask();
        let ms_1_bits_col107 = eval.next_trace_mask();
        let enabler = eval.next_trace_mask();

        eval.add_constraint(enabler.clone() * enabler.clone() - enabler.clone());

        TripleSum64::evaluate(
            [
                input_limb_0_col0.clone(),
                input_limb_1_col1.clone(),
                input_limb_2_col2.clone(),
                input_limb_3_col3.clone(),
                input_limb_4_col4.clone(),
                input_limb_5_col5.clone(),
                input_limb_6_col6.clone(),
                input_limb_7_col7.clone(),
                input_limb_16_col16.clone(),
                input_limb_17_col17.clone(),
                input_limb_18_col18.clone(),
                input_limb_19_col19.clone(),
            ],
            triple_sum64_res_limb_0_col24.clone(),
            triple_sum64_res_limb_1_col25.clone(),
            triple_sum64_res_limb_2_col26.clone(),
            triple_sum64_res_limb_3_col27.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [xor_rot_64_r_32_output_tmp_fe2d5_39_limb_0, xor_rot_64_r_32_output_tmp_fe2d5_39_limb_1, xor_rot_64_r_32_output_tmp_fe2d5_39_limb_2, xor_rot_64_r_32_output_tmp_fe2d5_39_limb_3] =
            XorRot64R32::evaluate(
                [
                    triple_sum64_res_limb_0_col24.clone(),
                    triple_sum64_res_limb_1_col25.clone(),
                    triple_sum64_res_limb_2_col26.clone(),
                    triple_sum64_res_limb_3_col27.clone(),
                    input_limb_12_col12.clone(),
                    input_limb_13_col13.clone(),
                    input_limb_14_col14.clone(),
                    input_limb_15_col15.clone(),
                ],
                ms_8_bits_col28.clone(),
                ms_8_bits_col29.clone(),
                xor_col30.clone(),
                xor_col31.clone(),
                ms_8_bits_col32.clone(),
                ms_8_bits_col33.clone(),
                xor_col34.clone(),
                xor_col35.clone(),
                ms_8_bits_col36.clone(),
                ms_8_bits_col37.clone(),
                xor_col38.clone(),
                xor_col39.clone(),
                ms_8_bits_col40.clone(),
                ms_8_bits_col41.clone(),
                xor_col42.clone(),
                xor_col43.clone(),
                &self.verify_bitwise_xor_8_lookup_elements,
                &self.verify_bitwise_xor_8_b_lookup_elements,
                &mut eval,
            );
        TripleSum64::evaluate(
            [
                input_limb_8_col8.clone(),
                input_limb_9_col9.clone(),
                input_limb_10_col10.clone(),
                input_limb_11_col11.clone(),
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_0.clone(),
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_1.clone(),
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_2.clone(),
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_3.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
            ],
            triple_sum64_res_limb_0_col44.clone(),
            triple_sum64_res_limb_1_col45.clone(),
            triple_sum64_res_limb_2_col46.clone(),
            triple_sum64_res_limb_3_col47.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [xor_rot_64_r_24_output_tmp_fe2d5_79_limb_0, xor_rot_64_r_24_output_tmp_fe2d5_79_limb_1, xor_rot_64_r_24_output_tmp_fe2d5_79_limb_2, xor_rot_64_r_24_output_tmp_fe2d5_79_limb_3] =
            XorRot64R24::evaluate(
                [
                    input_limb_4_col4.clone(),
                    input_limb_5_col5.clone(),
                    input_limb_6_col6.clone(),
                    input_limb_7_col7.clone(),
                    triple_sum64_res_limb_0_col44.clone(),
                    triple_sum64_res_limb_1_col45.clone(),
                    triple_sum64_res_limb_2_col46.clone(),
                    triple_sum64_res_limb_3_col47.clone(),
                ],
                ms_8_bits_col48.clone(),
                ms_8_bits_col49.clone(),
                xor_col50.clone(),
                xor_col51.clone(),
                ms_8_bits_col52.clone(),
                ms_8_bits_col53.clone(),
                xor_col54.clone(),
                xor_col55.clone(),
                ms_8_bits_col56.clone(),
                ms_8_bits_col57.clone(),
                xor_col58.clone(),
                xor_col59.clone(),
                ms_8_bits_col60.clone(),
                ms_8_bits_col61.clone(),
                xor_col62.clone(),
                xor_col63.clone(),
                &self.verify_bitwise_xor_8_lookup_elements,
                &self.verify_bitwise_xor_8_b_lookup_elements,
                &mut eval,
            );
        TripleSum64::evaluate(
            [
                triple_sum64_res_limb_0_col24.clone(),
                triple_sum64_res_limb_1_col25.clone(),
                triple_sum64_res_limb_2_col26.clone(),
                triple_sum64_res_limb_3_col27.clone(),
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_0.clone(),
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_1.clone(),
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_2.clone(),
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_3.clone(),
                input_limb_20_col20.clone(),
                input_limb_21_col21.clone(),
                input_limb_22_col22.clone(),
                input_limb_23_col23.clone(),
            ],
            triple_sum64_res_limb_0_col64.clone(),
            triple_sum64_res_limb_1_col65.clone(),
            triple_sum64_res_limb_2_col66.clone(),
            triple_sum64_res_limb_3_col67.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [xor_rot_64_r_16_output_tmp_fe2d5_119_limb_0, xor_rot_64_r_16_output_tmp_fe2d5_119_limb_1, xor_rot_64_r_16_output_tmp_fe2d5_119_limb_2, xor_rot_64_r_16_output_tmp_fe2d5_119_limb_3] =
            XorRot64R16::evaluate(
                [
                    triple_sum64_res_limb_0_col64.clone(),
                    triple_sum64_res_limb_1_col65.clone(),
                    triple_sum64_res_limb_2_col66.clone(),
                    triple_sum64_res_limb_3_col67.clone(),
                    xor_rot_64_r_32_output_tmp_fe2d5_39_limb_0.clone(),
                    xor_rot_64_r_32_output_tmp_fe2d5_39_limb_1.clone(),
                    xor_rot_64_r_32_output_tmp_fe2d5_39_limb_2.clone(),
                    xor_rot_64_r_32_output_tmp_fe2d5_39_limb_3.clone(),
                ],
                ms_8_bits_col68.clone(),
                ms_8_bits_col69.clone(),
                xor_col70.clone(),
                xor_col71.clone(),
                ms_8_bits_col72.clone(),
                ms_8_bits_col73.clone(),
                xor_col74.clone(),
                xor_col75.clone(),
                ms_8_bits_col76.clone(),
                ms_8_bits_col77.clone(),
                xor_col78.clone(),
                xor_col79.clone(),
                ms_8_bits_col80.clone(),
                ms_8_bits_col81.clone(),
                xor_col82.clone(),
                xor_col83.clone(),
                &self.verify_bitwise_xor_8_lookup_elements,
                &self.verify_bitwise_xor_8_b_lookup_elements,
                &mut eval,
            );
        TripleSum64::evaluate(
            [
                triple_sum64_res_limb_0_col44.clone(),
                triple_sum64_res_limb_1_col45.clone(),
                triple_sum64_res_limb_2_col46.clone(),
                triple_sum64_res_limb_3_col47.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_0.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_1.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_2.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_3.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
            ],
            triple_sum64_res_limb_0_col84.clone(),
            triple_sum64_res_limb_1_col85.clone(),
            triple_sum64_res_limb_2_col86.clone(),
            triple_sum64_res_limb_3_col87.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [xor_rot_64_r_63_output_tmp_fe2d5_167_limb_0, xor_rot_64_r_63_output_tmp_fe2d5_167_limb_1, xor_rot_64_r_63_output_tmp_fe2d5_167_limb_2, xor_rot_64_r_63_output_tmp_fe2d5_167_limb_3] =
            XorRot64R63::evaluate(
                [
                    xor_rot_64_r_24_output_tmp_fe2d5_79_limb_0.clone(),
                    xor_rot_64_r_24_output_tmp_fe2d5_79_limb_1.clone(),
                    xor_rot_64_r_24_output_tmp_fe2d5_79_limb_2.clone(),
                    xor_rot_64_r_24_output_tmp_fe2d5_79_limb_3.clone(),
                    triple_sum64_res_limb_0_col84.clone(),
                    triple_sum64_res_limb_1_col85.clone(),
                    triple_sum64_res_limb_2_col86.clone(),
                    triple_sum64_res_limb_3_col87.clone(),
                ],
                ms_8_bits_col88.clone(),
                ms_8_bits_col89.clone(),
                xor_col90.clone(),
                xor_col91.clone(),
                ms_8_bits_col92.clone(),
                ms_8_bits_col93.clone(),
                xor_col94.clone(),
                xor_col95.clone(),
                ms_8_bits_col96.clone(),
                ms_8_bits_col97.clone(),
                xor_col98.clone(),
                xor_col99.clone(),
                ms_8_bits_col100.clone(),
                ms_8_bits_col101.clone(),
                xor_col102.clone(),
                xor_col103.clone(),
                ms_1_bits_col104.clone(),
                ms_1_bits_col105.clone(),
                ms_1_bits_col106.clone(),
                ms_1_bits_col107.clone(),
                &self.verify_bitwise_xor_8_lookup_elements,
                &self.verify_bitwise_xor_8_b_lookup_elements,
                &mut eval,
            );
        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            -E::EF::from(enabler.clone()),
            &[
                input_limb_0_col0.clone(),
                input_limb_1_col1.clone(),
                input_limb_2_col2.clone(),
                input_limb_3_col3.clone(),
                input_limb_4_col4.clone(),
                input_limb_5_col5.clone(),
                input_limb_6_col6.clone(),
                input_limb_7_col7.clone(),
                input_limb_8_col8.clone(),
                input_limb_9_col9.clone(),
                input_limb_10_col10.clone(),
                input_limb_11_col11.clone(),
                input_limb_12_col12.clone(),
                input_limb_13_col13.clone(),
                input_limb_14_col14.clone(),
                input_limb_15_col15.clone(),
                input_limb_16_col16.clone(),
                input_limb_17_col17.clone(),
                input_limb_18_col18.clone(),
                input_limb_19_col19.clone(),
                input_limb_20_col20.clone(),
                input_limb_21_col21.clone(),
                input_limb_22_col22.clone(),
                input_limb_23_col23.clone(),
                triple_sum64_res_limb_0_col64.clone(),
                triple_sum64_res_limb_1_col65.clone(),
                triple_sum64_res_limb_2_col66.clone(),
                triple_sum64_res_limb_3_col67.clone(),
                xor_rot_64_r_63_output_tmp_fe2d5_167_limb_0.clone(),
                xor_rot_64_r_63_output_tmp_fe2d5_167_limb_1.clone(),
                xor_rot_64_r_63_output_tmp_fe2d5_167_limb_2.clone(),
                xor_rot_64_r_63_output_tmp_fe2d5_167_limb_3.clone(),
                triple_sum64_res_limb_0_col84.clone(),
                triple_sum64_res_limb_1_col85.clone(),
                triple_sum64_res_limb_2_col86.clone(),
                triple_sum64_res_limb_3_col87.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_0.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_1.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_2.clone(),
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_3.clone(),
            ],
        ));

        eval.finalize_logup_in_pairs();
        eval
    }
}

#[cfg(test)]
mod tests {
    use num_traits::Zero;
    use rand::rngs::SmallRng;
    use rand::{Rng, SeedableRng};
    use stwo::core::fields::qm31::QM31;
    use stwo_constraint_framework::expr::ExprEvaluator;

    use super::*;
    use crate::components::constraints_regression_test_values::BLAKE_TWOB_G;

    #[test]
    fn blake_twob_g_constraints_regression() {
        let mut rng = SmallRng::seed_from_u64(0);
        let eval = Eval {
            claim: Claim { log_size: 4 },
            verify_bitwise_xor_8_lookup_elements: relations::VerifyBitwiseXor_8::dummy(),
            verify_bitwise_xor_8_b_lookup_elements: relations::VerifyBitwiseXor_8_B::dummy(),
            blake_twob_g_lookup_elements: relations::BlakeTwobG::dummy(),
        };
        let expr_eval = eval.evaluate(ExprEvaluator::new());
        let assignment = expr_eval.random_assignment();

        let mut sum = QM31::zero();
        for c in expr_eval.constraints {
            sum += c.assign(&assignment) * rng.gen::<QM31>();
        }

        assert_eq!(sum, BLAKE_TWOB_G);
    }
}
