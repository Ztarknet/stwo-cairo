// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::bitwise_xor_num_bits_8::BitwiseXorNumBits8;
use crate::components::subroutines::bitwise_xor_num_bits_8_b::BitwiseXorNumBits8B;
use crate::components::subroutines::read_u_64::ReadU64;
use crate::components::subroutines::split_16_low_part_size_8::Split16LowPartSize8;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct CreateBlake2BRoundInput {}

impl CreateBlake2BRoundInput {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [create_blake_2_b_round_input_input_limb_0, create_blake_2_b_round_input_input_limb_1, create_blake_2_b_round_input_input_limb_2, create_blake_2_b_round_input_input_limb_3, create_blake_2_b_round_input_input_limb_4, create_blake_2_b_round_input_input_limb_5]: [E::F; 6],
        u16_0_col0: E::F,
        u16_1_col1: E::F,
        u16_2_col2: E::F,
        u16_3_col3: E::F,
        u16_0_7_ms_col4: E::F,
        u16_1_14_ms_col5: E::F,
        u16_1_5_ms_col6: E::F,
        u16_2_12_ms_col7: E::F,
        u16_2_3_ms_col8: E::F,
        u16_3_10_ms_col9: E::F,
        u16_3_1_ms_col10: E::F,
        state_0_id_col11: E::F,
        u16_0_col12: E::F,
        u16_1_col13: E::F,
        u16_2_col14: E::F,
        u16_3_col15: E::F,
        u16_0_7_ms_col16: E::F,
        u16_1_14_ms_col17: E::F,
        u16_1_5_ms_col18: E::F,
        u16_2_12_ms_col19: E::F,
        u16_2_3_ms_col20: E::F,
        u16_3_10_ms_col21: E::F,
        u16_3_1_ms_col22: E::F,
        state_1_id_col23: E::F,
        u16_0_col24: E::F,
        u16_1_col25: E::F,
        u16_2_col26: E::F,
        u16_3_col27: E::F,
        u16_0_7_ms_col28: E::F,
        u16_1_14_ms_col29: E::F,
        u16_1_5_ms_col30: E::F,
        u16_2_12_ms_col31: E::F,
        u16_2_3_ms_col32: E::F,
        u16_3_10_ms_col33: E::F,
        u16_3_1_ms_col34: E::F,
        state_2_id_col35: E::F,
        u16_0_col36: E::F,
        u16_1_col37: E::F,
        u16_2_col38: E::F,
        u16_3_col39: E::F,
        u16_0_7_ms_col40: E::F,
        u16_1_14_ms_col41: E::F,
        u16_1_5_ms_col42: E::F,
        u16_2_12_ms_col43: E::F,
        u16_2_3_ms_col44: E::F,
        u16_3_10_ms_col45: E::F,
        u16_3_1_ms_col46: E::F,
        state_3_id_col47: E::F,
        u16_0_col48: E::F,
        u16_1_col49: E::F,
        u16_2_col50: E::F,
        u16_3_col51: E::F,
        u16_0_7_ms_col52: E::F,
        u16_1_14_ms_col53: E::F,
        u16_1_5_ms_col54: E::F,
        u16_2_12_ms_col55: E::F,
        u16_2_3_ms_col56: E::F,
        u16_3_10_ms_col57: E::F,
        u16_3_1_ms_col58: E::F,
        state_4_id_col59: E::F,
        u16_0_col60: E::F,
        u16_1_col61: E::F,
        u16_2_col62: E::F,
        u16_3_col63: E::F,
        u16_0_7_ms_col64: E::F,
        u16_1_14_ms_col65: E::F,
        u16_1_5_ms_col66: E::F,
        u16_2_12_ms_col67: E::F,
        u16_2_3_ms_col68: E::F,
        u16_3_10_ms_col69: E::F,
        u16_3_1_ms_col70: E::F,
        state_5_id_col71: E::F,
        u16_0_col72: E::F,
        u16_1_col73: E::F,
        u16_2_col74: E::F,
        u16_3_col75: E::F,
        u16_0_7_ms_col76: E::F,
        u16_1_14_ms_col77: E::F,
        u16_1_5_ms_col78: E::F,
        u16_2_12_ms_col79: E::F,
        u16_2_3_ms_col80: E::F,
        u16_3_10_ms_col81: E::F,
        u16_3_1_ms_col82: E::F,
        state_6_id_col83: E::F,
        u16_0_col84: E::F,
        u16_1_col85: E::F,
        u16_2_col86: E::F,
        u16_3_col87: E::F,
        u16_0_7_ms_col88: E::F,
        u16_1_14_ms_col89: E::F,
        u16_1_5_ms_col90: E::F,
        u16_2_12_ms_col91: E::F,
        u16_2_3_ms_col92: E::F,
        u16_3_10_ms_col93: E::F,
        u16_3_1_ms_col94: E::F,
        state_7_id_col95: E::F,
        ms_8_bits_col96: E::F,
        ms_8_bits_col97: E::F,
        ms_8_bits_col98: E::F,
        ms_8_bits_col99: E::F,
        xor_col100: E::F,
        xor_col101: E::F,
        xor_col102: E::F,
        xor_col103: E::F,
        xor_col104: E::F,
        xor_col105: E::F,
        xor_col106: E::F,
        xor_col107: E::F,
        range_check_7_2_5_lookup_elements: &relations::RangeCheck_7_2_5,
        range_check_4_3_lookup_elements: &relations::RangeCheck_4_3,
        range_check_6_lookup_elements: &relations::RangeCheck_6,
        memory_address_to_id_lookup_elements: &relations::MemoryAddressToId,
        memory_id_to_big_lookup_elements: &relations::MemoryIdToBig,
        verify_bitwise_xor_8_lookup_elements: &relations::VerifyBitwiseXor_8,
        verify_bitwise_xor_8_b_lookup_elements: &relations::VerifyBitwiseXor_8_B,
        eval: &mut E,
    ) -> [E::F; 8] {
        let M31_1 = E::F::from(M31::from(1));
        let M31_1214 = E::F::from(M31::from(1214));
        let M31_127 = E::F::from(M31::from(127));
        let M31_130 = E::F::from(M31::from(130));
        let M31_14 = E::F::from(M31::from(14));
        let M31_17044 = E::F::from(M31::from(17044));
        let M31_173 = E::F::from(M31::from(173));
        let M31_2 = E::F::from(M31::from(2));
        let M31_209 = E::F::from(M31::from(209));
        let M31_230 = E::F::from(M31::from(230));
        let M31_256 = E::F::from(M31::from(256));
        let M31_3 = E::F::from(M31::from(3));
        let M31_4 = E::F::from(M31::from(4));
        let M31_48491 = E::F::from(M31::from(48491));
        let M31_5 = E::F::from(M31::from(5));
        let M31_55723 = E::F::from(M31::from(55723));
        let M31_57468 = E::F::from(M31::from(57468));
        let M31_6 = E::F::from(M31::from(6));
        let M31_64321 = E::F::from(M31::from(64321));
        let M31_7 = E::F::from(M31::from(7));
        let M31_8067 = E::F::from(M31::from(8067));
        let M31_81 = E::F::from(M31::from(81));
        let M31_82 = E::F::from(M31::from(82));
        let M31_9812 = E::F::from(M31::from(9812));

        ReadU64::evaluate(
            [create_blake_2_b_round_input_input_limb_0.clone()],
            u16_0_col0.clone(),
            u16_1_col1.clone(),
            u16_2_col2.clone(),
            u16_3_col3.clone(),
            u16_0_7_ms_col4.clone(),
            u16_1_14_ms_col5.clone(),
            u16_1_5_ms_col6.clone(),
            u16_2_12_ms_col7.clone(),
            u16_2_3_ms_col8.clone(),
            u16_3_10_ms_col9.clone(),
            u16_3_1_ms_col10.clone(),
            state_0_id_col11.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadU64::evaluate(
            [(create_blake_2_b_round_input_input_limb_0.clone() + M31_1.clone())],
            u16_0_col12.clone(),
            u16_1_col13.clone(),
            u16_2_col14.clone(),
            u16_3_col15.clone(),
            u16_0_7_ms_col16.clone(),
            u16_1_14_ms_col17.clone(),
            u16_1_5_ms_col18.clone(),
            u16_2_12_ms_col19.clone(),
            u16_2_3_ms_col20.clone(),
            u16_3_10_ms_col21.clone(),
            u16_3_1_ms_col22.clone(),
            state_1_id_col23.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadU64::evaluate(
            [(create_blake_2_b_round_input_input_limb_0.clone() + M31_2.clone())],
            u16_0_col24.clone(),
            u16_1_col25.clone(),
            u16_2_col26.clone(),
            u16_3_col27.clone(),
            u16_0_7_ms_col28.clone(),
            u16_1_14_ms_col29.clone(),
            u16_1_5_ms_col30.clone(),
            u16_2_12_ms_col31.clone(),
            u16_2_3_ms_col32.clone(),
            u16_3_10_ms_col33.clone(),
            u16_3_1_ms_col34.clone(),
            state_2_id_col35.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadU64::evaluate(
            [(create_blake_2_b_round_input_input_limb_0.clone() + M31_3.clone())],
            u16_0_col36.clone(),
            u16_1_col37.clone(),
            u16_2_col38.clone(),
            u16_3_col39.clone(),
            u16_0_7_ms_col40.clone(),
            u16_1_14_ms_col41.clone(),
            u16_1_5_ms_col42.clone(),
            u16_2_12_ms_col43.clone(),
            u16_2_3_ms_col44.clone(),
            u16_3_10_ms_col45.clone(),
            u16_3_1_ms_col46.clone(),
            state_3_id_col47.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadU64::evaluate(
            [(create_blake_2_b_round_input_input_limb_0.clone() + M31_4.clone())],
            u16_0_col48.clone(),
            u16_1_col49.clone(),
            u16_2_col50.clone(),
            u16_3_col51.clone(),
            u16_0_7_ms_col52.clone(),
            u16_1_14_ms_col53.clone(),
            u16_1_5_ms_col54.clone(),
            u16_2_12_ms_col55.clone(),
            u16_2_3_ms_col56.clone(),
            u16_3_10_ms_col57.clone(),
            u16_3_1_ms_col58.clone(),
            state_4_id_col59.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadU64::evaluate(
            [(create_blake_2_b_round_input_input_limb_0.clone() + M31_5.clone())],
            u16_0_col60.clone(),
            u16_1_col61.clone(),
            u16_2_col62.clone(),
            u16_3_col63.clone(),
            u16_0_7_ms_col64.clone(),
            u16_1_14_ms_col65.clone(),
            u16_1_5_ms_col66.clone(),
            u16_2_12_ms_col67.clone(),
            u16_2_3_ms_col68.clone(),
            u16_3_10_ms_col69.clone(),
            u16_3_1_ms_col70.clone(),
            state_5_id_col71.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadU64::evaluate(
            [(create_blake_2_b_round_input_input_limb_0.clone() + M31_6.clone())],
            u16_0_col72.clone(),
            u16_1_col73.clone(),
            u16_2_col74.clone(),
            u16_3_col75.clone(),
            u16_0_7_ms_col76.clone(),
            u16_1_14_ms_col77.clone(),
            u16_1_5_ms_col78.clone(),
            u16_2_12_ms_col79.clone(),
            u16_2_3_ms_col80.clone(),
            u16_3_10_ms_col81.clone(),
            u16_3_1_ms_col82.clone(),
            state_6_id_col83.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadU64::evaluate(
            [(create_blake_2_b_round_input_input_limb_0.clone() + M31_7.clone())],
            u16_0_col84.clone(),
            u16_1_col85.clone(),
            u16_2_col86.clone(),
            u16_3_col87.clone(),
            u16_0_7_ms_col88.clone(),
            u16_1_14_ms_col89.clone(),
            u16_1_5_ms_col90.clone(),
            u16_2_12_ms_col91.clone(),
            u16_2_3_ms_col92.clone(),
            u16_3_10_ms_col93.clone(),
            u16_3_1_ms_col94.clone(),
            state_7_id_col95.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_ad648_169_limb_0] = Split16LowPartSize8::evaluate(
            [create_blake_2_b_round_input_input_limb_1.clone()],
            ms_8_bits_col96.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_ad648_171_limb_0] = Split16LowPartSize8::evaluate(
            [create_blake_2_b_round_input_input_limb_2.clone()],
            ms_8_bits_col97.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_ad648_173_limb_0] = Split16LowPartSize8::evaluate(
            [create_blake_2_b_round_input_input_limb_3.clone()],
            ms_8_bits_col98.clone(),
            eval,
        );
        let [split_16_low_part_size_8_output_tmp_ad648_175_limb_0] = Split16LowPartSize8::evaluate(
            [create_blake_2_b_round_input_input_limb_4.clone()],
            ms_8_bits_col99.clone(),
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_ad648_169_limb_0.clone(),
                M31_209.clone(),
            ],
            xor_col100.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col96.clone(), M31_130.clone()],
            xor_col101.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [
                split_16_low_part_size_8_output_tmp_ad648_171_limb_0.clone(),
                M31_230.clone(),
            ],
            xor_col102.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8::evaluate(
            [ms_8_bits_col97.clone(), M31_173.clone()],
            xor_col103.clone(),
            verify_bitwise_xor_8_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                split_16_low_part_size_8_output_tmp_ad648_173_limb_0.clone(),
                M31_127.clone(),
            ],
            xor_col104.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [ms_8_bits_col98.clone(), M31_82.clone()],
            xor_col105.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [
                split_16_low_part_size_8_output_tmp_ad648_175_limb_0.clone(),
                M31_14.clone(),
            ],
            xor_col106.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        BitwiseXorNumBits8B::evaluate(
            [ms_8_bits_col99.clone(), M31_81.clone()],
            xor_col107.clone(),
            verify_bitwise_xor_8_b_lookup_elements,
            eval,
        );
        let state12_low_tmp_ad648_192_limb_0 =
            eval.add_intermediate((xor_col100.clone() + (xor_col101.clone() * M31_256.clone())));
        let state12_low_tmp_ad648_192_limb_1 =
            eval.add_intermediate((xor_col102.clone() + (xor_col103.clone() * M31_256.clone())));
        let state12_high_tmp_ad648_193_limb_0 =
            eval.add_intermediate((xor_col104.clone() + (xor_col105.clone() * M31_256.clone())));
        let state12_high_tmp_ad648_193_limb_1 =
            eval.add_intermediate((xor_col106.clone() + (xor_col107.clone() * M31_256.clone())));
        let state12_tmp_ad648_194_limb_0 =
            eval.add_intermediate(state12_low_tmp_ad648_192_limb_0.clone());
        let state12_tmp_ad648_194_limb_1 =
            eval.add_intermediate(state12_low_tmp_ad648_192_limb_1.clone());
        let state12_tmp_ad648_194_limb_2 =
            eval.add_intermediate(state12_high_tmp_ad648_193_limb_0.clone());
        let state12_tmp_ad648_194_limb_3 =
            eval.add_intermediate(state12_high_tmp_ad648_193_limb_1.clone());
        let state14_low_tmp_ad648_195_limb_0 = eval.add_intermediate(
            ((create_blake_2_b_round_input_input_limb_5.clone() * M31_17044.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_input_limb_5.clone())
                    * M31_48491.clone())),
        );
        let state14_low_tmp_ad648_195_limb_1 = eval.add_intermediate(
            ((create_blake_2_b_round_input_input_limb_5.clone() * M31_1214.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_input_limb_5.clone())
                    * M31_64321.clone())),
        );
        let state14_high_tmp_ad648_196_limb_0 = eval.add_intermediate(
            ((create_blake_2_b_round_input_input_limb_5.clone() * M31_9812.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_input_limb_5.clone())
                    * M31_55723.clone())),
        );
        let state14_high_tmp_ad648_196_limb_1 = eval.add_intermediate(
            ((create_blake_2_b_round_input_input_limb_5.clone() * M31_57468.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_input_limb_5.clone())
                    * M31_8067.clone())),
        );
        let state14_tmp_ad648_197_limb_0 =
            eval.add_intermediate(state14_low_tmp_ad648_195_limb_0.clone());
        let state14_tmp_ad648_197_limb_1 =
            eval.add_intermediate(state14_low_tmp_ad648_195_limb_1.clone());
        let state14_tmp_ad648_197_limb_2 =
            eval.add_intermediate(state14_high_tmp_ad648_196_limb_0.clone());
        let state14_tmp_ad648_197_limb_3 =
            eval.add_intermediate(state14_high_tmp_ad648_196_limb_1.clone());
        [
            state12_tmp_ad648_194_limb_0.clone(),
            state12_tmp_ad648_194_limb_1.clone(),
            state12_tmp_ad648_194_limb_2.clone(),
            state12_tmp_ad648_194_limb_3.clone(),
            state14_tmp_ad648_197_limb_0.clone(),
            state14_tmp_ad648_197_limb_1.clone(),
            state14_tmp_ad648_197_limb_2.clone(),
            state14_tmp_ad648_197_limb_3.clone(),
        ]
    }
}
