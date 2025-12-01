// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::bitwise_xor_num_bits_8::BitwiseXorNumBits8;
use crate::components::subroutines::bitwise_xor_num_bits_8_b::BitwiseXorNumBits8B;
use crate::components::subroutines::split_16_low_part_size_8::Split16LowPartSize8;

pub const N_TRACE_COLUMNS: usize = 41;
pub const RELATION_USES_PER_ROW: [RelationUse; 2] = [
    RelationUse {
        relation_id: "VerifyBitwiseXor_8",
        uses: 8,
    },
    RelationUse {
        relation_id: "VerifyBitwiseXor_8_B",
        uses: 8,
    },
];

pub struct Eval {
    pub claim: Claim,
    pub verify_bitwise_xor_8_lookup_elements: relations::VerifyBitwiseXor_8,
    pub verify_bitwise_xor_8_b_lookup_elements: relations::VerifyBitwiseXor_8_B,
    pub triple_xor_64_lookup_elements: relations::TripleXor64,
}

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize, CairoDeserialize)]
pub struct Claim {
    pub log_size: u32,
}
impl Claim {
    pub fn log_sizes(&self) -> TreeVec<Vec<u32>> {
        let trace_log_sizes = vec![self.log_size; N_TRACE_COLUMNS];
        let interaction_log_sizes = vec![self.log_size; SECURE_EXTENSION_DEGREE * 9];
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
        let M31_256 = E::F::from(M31::from(256));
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
        let ms_8_bits_col12 = eval.next_trace_mask();
        let ms_8_bits_col13 = eval.next_trace_mask();
        let ms_8_bits_col14 = eval.next_trace_mask();
        let ms_8_bits_col15 = eval.next_trace_mask();
        let ms_8_bits_col16 = eval.next_trace_mask();
        let ms_8_bits_col17 = eval.next_trace_mask();
        let ms_8_bits_col18 = eval.next_trace_mask();
        let ms_8_bits_col19 = eval.next_trace_mask();
        let ms_8_bits_col20 = eval.next_trace_mask();
        let ms_8_bits_col21 = eval.next_trace_mask();
        let ms_8_bits_col22 = eval.next_trace_mask();
        let ms_8_bits_col23 = eval.next_trace_mask();
        let xor_col24 = eval.next_trace_mask();
        let xor_col25 = eval.next_trace_mask();
        let xor_col26 = eval.next_trace_mask();
        let xor_col27 = eval.next_trace_mask();
        let xor_col28 = eval.next_trace_mask();
        let xor_col29 = eval.next_trace_mask();
        let xor_col30 = eval.next_trace_mask();
        let xor_col31 = eval.next_trace_mask();
        let xor_col32 = eval.next_trace_mask();
        let xor_col33 = eval.next_trace_mask();
        let xor_col34 = eval.next_trace_mask();
        let xor_col35 = eval.next_trace_mask();
        let xor_col36 = eval.next_trace_mask();
        let xor_col37 = eval.next_trace_mask();
        let xor_col38 = eval.next_trace_mask();
        let xor_col39 = eval.next_trace_mask();
        let enabler = eval.next_trace_mask();

        eval.add_constraint(enabler.clone() * enabler.clone() - enabler.clone());

        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_1_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_0_col0.clone()],
            ms_8_bits_col12.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_3_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_1_col1.clone()],
            ms_8_bits_col13.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_5_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_2_col2.clone()],
            ms_8_bits_col14.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_7_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_3_col3.clone()],
            ms_8_bits_col15.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_9_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_4_col4.clone()],
            ms_8_bits_col16.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_11_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_5_col5.clone()],
            ms_8_bits_col17.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_13_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_6_col6.clone()],
            ms_8_bits_col18.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_15_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_7_col7.clone()],
            ms_8_bits_col19.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_17_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_8_col8.clone()],
            ms_8_bits_col20.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_19_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_9_col9.clone()],
            ms_8_bits_col21.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_21_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_10_col10.clone()],
            ms_8_bits_col22.clone(),
            &mut eval,
        );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [split_16_low_part_size_8_output_tmp_8eb2a_23_limb_0] = Split16LowPartSize8::evaluate(
            [input_limb_11_col11.clone()],
            ms_8_bits_col23.clone(),
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_8eb2a_1_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_9_limb_0.clone(),
            ],
            xor_col24.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                xor_col24.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_17_limb_0.clone(),
            ],
            xor_col25.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col12.clone(), ms_8_bits_col16.clone()],
            xor_col26.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [xor_col26.clone(), ms_8_bits_col20.clone()],
            xor_col27.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_8eb2a_3_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_11_limb_0.clone(),
            ],
            xor_col28.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                xor_col28.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_19_limb_0.clone(),
            ],
            xor_col29.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col13.clone(), ms_8_bits_col17.clone()],
            xor_col30.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8::evaluate(
            [xor_col30.clone(), ms_8_bits_col21.clone()],
            xor_col31.clone(),
            &self.verify_bitwise_xor_8_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                split_16_low_part_size_8_output_tmp_8eb2a_5_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_13_limb_0.clone(),
            ],
            xor_col32.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                xor_col32.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_21_limb_0.clone(),
            ],
            xor_col33.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [ms_8_bits_col14.clone(), ms_8_bits_col18.clone()],
            xor_col34.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [xor_col34.clone(), ms_8_bits_col22.clone()],
            xor_col35.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                split_16_low_part_size_8_output_tmp_8eb2a_7_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_15_limb_0.clone(),
            ],
            xor_col36.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                xor_col36.clone(),
                split_16_low_part_size_8_output_tmp_8eb2a_23_limb_0.clone(),
            ],
            xor_col37.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [ms_8_bits_col15.clone(), ms_8_bits_col19.clone()],
            xor_col38.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [xor_col38.clone(), ms_8_bits_col23.clone()],
            xor_col39.clone(),
            &self.verify_bitwise_xor_8_b_lookup_elements,
            &mut eval,
        );
        let triple_xor64_output_low_tmp_8eb2a_56_limb_0 =
            eval.add_intermediate((xor_col25.clone() + (xor_col27.clone() * M31_256.clone())));
        let triple_xor64_output_low_tmp_8eb2a_56_limb_1 =
            eval.add_intermediate((xor_col29.clone() + (xor_col31.clone() * M31_256.clone())));
        let triple_xor64_output_high_tmp_8eb2a_57_limb_0 =
            eval.add_intermediate((xor_col33.clone() + (xor_col35.clone() * M31_256.clone())));
        let triple_xor64_output_high_tmp_8eb2a_57_limb_1 =
            eval.add_intermediate((xor_col37.clone() + (xor_col39.clone() * M31_256.clone())));
        let triple_xor64_output_tmp_8eb2a_58_limb_0 =
            eval.add_intermediate(triple_xor64_output_low_tmp_8eb2a_56_limb_0.clone());
        let triple_xor64_output_tmp_8eb2a_58_limb_1 =
            eval.add_intermediate(triple_xor64_output_low_tmp_8eb2a_56_limb_1.clone());
        let triple_xor64_output_tmp_8eb2a_58_limb_2 =
            eval.add_intermediate(triple_xor64_output_high_tmp_8eb2a_57_limb_0.clone());
        let triple_xor64_output_tmp_8eb2a_58_limb_3 =
            eval.add_intermediate(triple_xor64_output_high_tmp_8eb2a_57_limb_1.clone());
        eval.add_to_relation(RelationEntry::new(
            &self.triple_xor_64_lookup_elements,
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
                triple_xor64_output_tmp_8eb2a_58_limb_0.clone(),
                triple_xor64_output_tmp_8eb2a_58_limb_1.clone(),
                triple_xor64_output_tmp_8eb2a_58_limb_2.clone(),
                triple_xor64_output_tmp_8eb2a_58_limb_3.clone(),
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
    use crate::components::constraints_regression_test_values::TRIPLE_XOR_64;

    #[test]
    fn triple_xor_64_constraints_regression() {
        let mut rng = SmallRng::seed_from_u64(0);
        let eval = Eval {
            claim: Claim { log_size: 4 },
            verify_bitwise_xor_8_lookup_elements: relations::VerifyBitwiseXor_8::dummy(),
            verify_bitwise_xor_8_b_lookup_elements: relations::VerifyBitwiseXor_8_B::dummy(),
            triple_xor_64_lookup_elements: relations::TripleXor64::dummy(),
        };
        let expr_eval = eval.evaluate(ExprEvaluator::new());
        let assignment = expr_eval.random_assignment();

        let mut sum = QM31::zero();
        for c in expr_eval.constraints {
            sum += c.assign(&assignment) * rng.gen::<QM31>();
        }

        assert_eq!(sum, TRIPLE_XOR_64);
    }
}
