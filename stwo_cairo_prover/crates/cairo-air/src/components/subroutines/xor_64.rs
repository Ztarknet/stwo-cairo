// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::bitwise_xor_num_bits_8::BitwiseXorNumBits8;
use crate::components::subroutines::split_16_low_part_size_8::Split16LowPartSize8;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct Xor64 {}

impl Xor64 {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [xor_64_input_limb_0, xor_64_input_limb_1, xor_64_input_limb_2, xor_64_input_limb_3, xor_64_input_limb_4, xor_64_input_limb_5, xor_64_input_limb_6, xor_64_input_limb_7]: [E::F; 8],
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
        verify_bitwise_xor_8_lookup_elements: &relations::VerifyBitwiseXor_8,
        eval: &mut E,
    ) -> [E::F; 4] {
        let M31_256 = E::F::from(M31::from(256));

        let [split_16_low_part_size_8_output_tmp_2ccf4_1_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_0.clone()],
            ms_8_bits_col0.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_2ccf4_3_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_1.clone()],
            ms_8_bits_col1.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_2ccf4_5_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_4.clone()],
            ms_8_bits_col2.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_2ccf4_7_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_5.clone()],
            ms_8_bits_col3.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_2ccf4_9_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_2.clone()],
            ms_8_bits_col4.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_2ccf4_11_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_3.clone()],
            ms_8_bits_col5.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_2ccf4_13_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_6.clone()],
            ms_8_bits_col6.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_2ccf4_15_limb_0] = Split16LowPartSize8::evaluate(
            [xor_64_input_limb_7.clone()],
            ms_8_bits_col7.clone(),
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_2ccf4_1_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_2ccf4_5_limb_0.clone(),
            ],
            xor_col8.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col0.clone(), ms_8_bits_col2.clone()],
            xor_col9.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_2ccf4_3_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_2ccf4_7_limb_0.clone(),
            ],
            xor_col10.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col1.clone(), ms_8_bits_col3.clone()],
            xor_col11.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_2ccf4_9_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_2ccf4_13_limb_0.clone(),
            ],
            xor_col12.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col4.clone(), ms_8_bits_col6.clone()],
            xor_col13.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_2ccf4_11_limb_0.clone(),
                split_16_low_part_size_8_output_tmp_2ccf4_15_limb_0.clone(),
            ],
            xor_col14.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col5.clone(), ms_8_bits_col7.clone()],
            xor_col15.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        let xor64_output_tmp_2ccf4_32_limb_0 =
            eval.add_intermediate((xor_col8.clone() + (xor_col9.clone() * M31_256.clone())));
        let xor64_output_tmp_2ccf4_32_limb_1 =
            eval.add_intermediate((xor_col10.clone() + (xor_col11.clone() * M31_256.clone())));
        let xor64_output_tmp_2ccf4_32_limb_2 =
            eval.add_intermediate((xor_col12.clone() + (xor_col13.clone() * M31_256.clone())));
        let xor64_output_tmp_2ccf4_32_limb_3 =
            eval.add_intermediate((xor_col14.clone() + (xor_col15.clone() * M31_256.clone())));
        [
            xor64_output_tmp_2ccf4_32_limb_0.clone(),
            xor64_output_tmp_2ccf4_32_limb_1.clone(),
            xor64_output_tmp_2ccf4_32_limb_2.clone(),
            xor64_output_tmp_2ccf4_32_limb_3.clone(),
        ]
    }
}
