// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::bitwise_xor_num_bits_8::BitwiseXorNumBits8;
use crate::components::subroutines::bitwise_xor_num_bits_8_b::BitwiseXorNumBits8B;
use crate::components::subroutines::split_16_low_part_size_15::Split16LowPartSize15;
use crate::components::subroutines::split_16_low_part_size_8::Split16LowPartSize8;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct XorRot64R63 {}

impl XorRot64R63 {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [xor_rot_64_r_63_input_limb_0, xor_rot_64_r_63_input_limb_1, xor_rot_64_r_63_input_limb_2, xor_rot_64_r_63_input_limb_3, xor_rot_64_r_63_input_limb_4, xor_rot_64_r_63_input_limb_5, xor_rot_64_r_63_input_limb_6, xor_rot_64_r_63_input_limb_7]: [E::F; 8],
        ms_8_bits_col0: E::F,
        ms_8_bits_col1: E::F,
        ms_8_bits_col2: E::F,
        ms_8_bits_col3: E::F,
        ms_8_bits_col4: E::F,
        ms_8_bits_col5: E::F,
        ms_8_bits_col6: E::F,
        ms_8_bits_col7: E::F,
        xor_col8: E::F,
        xor_col9: E::F,
        xor_col10: E::F,
        xor_col11: E::F,
        xor_col12: E::F,
        xor_col13: E::F,
        xor_col14: E::F,
        xor_col15: E::F,
        ms_1_bits_col16: E::F,
        ms_1_bits_col17: E::F,
        ms_1_bits_col18: E::F,
        ms_1_bits_col19: E::F,
        verify_bitwise_xor_8_lookup_elements: &relations::VerifyBitwiseXor_8,
        verify_bitwise_xor_8_b_lookup_elements: &relations::VerifyBitwiseXor_8_B,
        eval: &mut E,
    ) -> [E::F; 4] {
        let M31_2 = E::F::from(M31::from(2));
        let M31_256 = E::F::from(M31::from(256));

        let [split_16_low_part_size_8_output_tmp_9e312_1_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_0.clone()],
            ms_8_bits_col0.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_9e312_3_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_1.clone()],
            ms_8_bits_col1.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_9e312_5_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_2.clone()],
            ms_8_bits_col2.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_9e312_7_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_3.clone()],
            ms_8_bits_col3.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_9e312_9_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_4.clone()],
            ms_8_bits_col4.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_9e312_11_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_5.clone()],
            ms_8_bits_col5.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_9e312_13_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_6.clone()],
            ms_8_bits_col6.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_9e312_15_limb_0] = Split16LowPartSize8::evaluate(
            [xor_rot_64_r_63_input_limb_7.clone()],
            ms_8_bits_col7.clone(),
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_9e312_1_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_9e312_9_limb_0.clone(),
            ],
            xor_col8.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col0.clone(), ms_8_bits_col4.clone()],
            xor_col9.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_9e312_3_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_9e312_11_limb_0.clone(),
            ],
            xor_col10.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col1.clone(), ms_8_bits_col5.clone()],
            xor_col11.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                split_16_low_part_size_8_output_tmp_9e312_5_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_9e312_13_limb_0.clone(),
            ],
            xor_col12.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [ms_8_bits_col2.clone(), ms_8_bits_col6.clone()],
            xor_col13.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                split_16_low_part_size_8_output_tmp_9e312_7_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_9e312_15_limb_0.clone(),
            ],
            xor_col14.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [ms_8_bits_col3.clone(), ms_8_bits_col7.clone()],
            xor_col15.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        let [split_16_low_part_size_15_output_tmp_9e312_33_limb_0] = Split16LowPartSize15::evaluate(
            [(xor_col8.clone() + (xor_col9.clone() * M31_256.clone()))],
            ms_1_bits_col16.clone(),
            eval,
        );
        let [split_16_low_part_size_15_output_tmp_9e312_35_limb_0] = Split16LowPartSize15::evaluate(
            [(xor_col10.clone() + (xor_col11.clone() * M31_256.clone()))],
            ms_1_bits_col17.clone(),
            eval,
        );
        let [split_16_low_part_size_15_output_tmp_9e312_37_limb_0] = Split16LowPartSize15::evaluate(
            [(xor_col12.clone() + (xor_col13.clone() * M31_256.clone()))],
            ms_1_bits_col18.clone(),
            eval,
        );
        let [split_16_low_part_size_15_output_tmp_9e312_39_limb_0] = Split16LowPartSize15::evaluate(
            [(xor_col14.clone() + (xor_col15.clone() * M31_256.clone()))],
            ms_1_bits_col19.clone(),
            eval,
        );
        let xor_rot_63_output_low_tmp_9e312_40_limb_0 = eval.add_intermediate(
            (ms_1_bits_col19.clone()
                + (split_16_low_part_size_15_output_tmp_9e312_33_limb_0.clone() * M31_2.clone())),
        );
        let xor_rot_63_output_low_tmp_9e312_40_limb_1 = eval.add_intermediate(
            (ms_1_bits_col16.clone()
                + (split_16_low_part_size_15_output_tmp_9e312_35_limb_0.clone() * M31_2.clone())),
        );
        let xor_rot_63_output_high_tmp_9e312_41_limb_0 = eval.add_intermediate(
            (ms_1_bits_col17.clone()
                + (split_16_low_part_size_15_output_tmp_9e312_37_limb_0.clone() * M31_2.clone())),
        );
        let xor_rot_63_output_high_tmp_9e312_41_limb_1 = eval.add_intermediate(
            (ms_1_bits_col18.clone()
                + (split_16_low_part_size_15_output_tmp_9e312_39_limb_0.clone() * M31_2.clone())),
        );
        let xor_rot_63_output_tmp_9e312_42_limb_0 =
            eval.add_intermediate(xor_rot_63_output_low_tmp_9e312_40_limb_0.clone());
        let xor_rot_63_output_tmp_9e312_42_limb_1 =
            eval.add_intermediate(xor_rot_63_output_low_tmp_9e312_40_limb_1.clone());
        let xor_rot_63_output_tmp_9e312_42_limb_2 =
            eval.add_intermediate(xor_rot_63_output_high_tmp_9e312_41_limb_0.clone());
        let xor_rot_63_output_tmp_9e312_42_limb_3 =
            eval.add_intermediate(xor_rot_63_output_high_tmp_9e312_41_limb_1.clone());
        [
            xor_rot_63_output_tmp_9e312_42_limb_0.clone(),
            xor_rot_63_output_tmp_9e312_42_limb_1.clone(),
            xor_rot_63_output_tmp_9e312_42_limb_2.clone(),
            xor_rot_63_output_tmp_9e312_42_limb_3.clone(),
        ]
    }
}
