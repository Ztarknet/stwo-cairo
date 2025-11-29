// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::read_blake_2_b_word::ReadBlake2BWord;
use crate::components::subroutines::xor_64::Xor64;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct CreateBlake2BRoundInputD8E0B {}

impl CreateBlake2BRoundInputD8E0B {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [create_blake_2_b_round_input_d8e0b_input_limb_0, create_blake_2_b_round_input_d8e0b_input_limb_1, create_blake_2_b_round_input_d8e0b_input_limb_2, create_blake_2_b_round_input_d8e0b_input_limb_3, create_blake_2_b_round_input_d8e0b_input_limb_4, create_blake_2_b_round_input_d8e0b_input_limb_5]: [E::F; 6],
        low_16_bits_low_col0: E::F,
        low_16_bits_high_col1: E::F,
        high_16_bits_low_col2: E::F,
        high_16_bits_high_col3: E::F,
        u16_0_7_ms_bits_col4: E::F,
        u16_1_shifted_2_col5: E::F,
        u16_1_5_ms_bits_col6: E::F,
        u16_2_shifted_4_col7: E::F,
        u16_2_3_ms_bits_col8: E::F,
        u16_3_shifted_6_col9: E::F,
        u16_3_1_ms_bit_col10: E::F,
        h_0_id_col11: E::F,
        low_16_bits_low_col12: E::F,
        low_16_bits_high_col13: E::F,
        high_16_bits_low_col14: E::F,
        high_16_bits_high_col15: E::F,
        u16_0_7_ms_bits_col16: E::F,
        u16_1_shifted_2_col17: E::F,
        u16_1_5_ms_bits_col18: E::F,
        u16_2_shifted_4_col19: E::F,
        u16_2_3_ms_bits_col20: E::F,
        u16_3_shifted_6_col21: E::F,
        u16_3_1_ms_bit_col22: E::F,
        h_1_id_col23: E::F,
        low_16_bits_low_col24: E::F,
        low_16_bits_high_col25: E::F,
        high_16_bits_low_col26: E::F,
        high_16_bits_high_col27: E::F,
        u16_0_7_ms_bits_col28: E::F,
        u16_1_shifted_2_col29: E::F,
        u16_1_5_ms_bits_col30: E::F,
        u16_2_shifted_4_col31: E::F,
        u16_2_3_ms_bits_col32: E::F,
        u16_3_shifted_6_col33: E::F,
        u16_3_1_ms_bit_col34: E::F,
        h_2_id_col35: E::F,
        low_16_bits_low_col36: E::F,
        low_16_bits_high_col37: E::F,
        high_16_bits_low_col38: E::F,
        high_16_bits_high_col39: E::F,
        u16_0_7_ms_bits_col40: E::F,
        u16_1_shifted_2_col41: E::F,
        u16_1_5_ms_bits_col42: E::F,
        u16_2_shifted_4_col43: E::F,
        u16_2_3_ms_bits_col44: E::F,
        u16_3_shifted_6_col45: E::F,
        u16_3_1_ms_bit_col46: E::F,
        h_3_id_col47: E::F,
        low_16_bits_low_col48: E::F,
        low_16_bits_high_col49: E::F,
        high_16_bits_low_col50: E::F,
        high_16_bits_high_col51: E::F,
        u16_0_7_ms_bits_col52: E::F,
        u16_1_shifted_2_col53: E::F,
        u16_1_5_ms_bits_col54: E::F,
        u16_2_shifted_4_col55: E::F,
        u16_2_3_ms_bits_col56: E::F,
        u16_3_shifted_6_col57: E::F,
        u16_3_1_ms_bit_col58: E::F,
        h_4_id_col59: E::F,
        low_16_bits_low_col60: E::F,
        low_16_bits_high_col61: E::F,
        high_16_bits_low_col62: E::F,
        high_16_bits_high_col63: E::F,
        u16_0_7_ms_bits_col64: E::F,
        u16_1_shifted_2_col65: E::F,
        u16_1_5_ms_bits_col66: E::F,
        u16_2_shifted_4_col67: E::F,
        u16_2_3_ms_bits_col68: E::F,
        u16_3_shifted_6_col69: E::F,
        u16_3_1_ms_bit_col70: E::F,
        h_5_id_col71: E::F,
        low_16_bits_low_col72: E::F,
        low_16_bits_high_col73: E::F,
        high_16_bits_low_col74: E::F,
        high_16_bits_high_col75: E::F,
        u16_0_7_ms_bits_col76: E::F,
        u16_1_shifted_2_col77: E::F,
        u16_1_5_ms_bits_col78: E::F,
        u16_2_shifted_4_col79: E::F,
        u16_2_3_ms_bits_col80: E::F,
        u16_3_shifted_6_col81: E::F,
        u16_3_1_ms_bit_col82: E::F,
        h_6_id_col83: E::F,
        low_16_bits_low_col84: E::F,
        low_16_bits_high_col85: E::F,
        high_16_bits_low_col86: E::F,
        high_16_bits_high_col87: E::F,
        u16_0_7_ms_bits_col88: E::F,
        u16_1_shifted_2_col89: E::F,
        u16_1_5_ms_bits_col90: E::F,
        u16_2_shifted_4_col91: E::F,
        u16_2_3_ms_bits_col92: E::F,
        u16_3_shifted_6_col93: E::F,
        u16_3_1_ms_bit_col94: E::F,
        h_7_id_col95: E::F,
        ms_8_bits_col96: E::F,
        ms_8_bits_col97: E::F,
        ms_8_bits_col98: E::F,
        ms_8_bits_col99: E::F,
        ms_8_bits_col100: E::F,
        ms_8_bits_col101: E::F,
        ms_8_bits_col102: E::F,
        ms_8_bits_col103: E::F,
        xor_col104: E::F,
        xor_col105: E::F,
        xor_col106: E::F,
        xor_col107: E::F,
        xor_col108: E::F,
        xor_col109: E::F,
        xor_col110: E::F,
        xor_col111: E::F,
        range_check_7_2_5_lookup_elements: &relations::RangeCheck_7_2_5,
        range_check_4_3_6_lookup_elements: &relations::RangeCheck_4_3_6,
        range_check_1_lookup_elements: &relations::RangeCheck_1,
        memory_address_to_id_lookup_elements: &relations::MemoryAddressToId,
        memory_id_to_big_lookup_elements: &relations::MemoryIdToBig,
        verify_bitwise_xor_8_lookup_elements: &relations::VerifyBitwiseXor_8,
        eval: &mut E,
    ) -> [E::F; 8] {
        let M31_1 = E::F::from(M31::from(1));
        let M31_1214 = E::F::from(M31::from(1214));
        let M31_17044 = E::F::from(M31::from(17044));
        let M31_2 = E::F::from(M31::from(2));
        let M31_20750 = E::F::from(M31::from(20750));
        let M31_21119 = E::F::from(M31::from(21119));
        let M31_3 = E::F::from(M31::from(3));
        let M31_33489 = E::F::from(M31::from(33489));
        let M31_4 = E::F::from(M31::from(4));
        let M31_44518 = E::F::from(M31::from(44518));
        let M31_48491 = E::F::from(M31::from(48491));
        let M31_5 = E::F::from(M31::from(5));
        let M31_55723 = E::F::from(M31::from(55723));
        let M31_57468 = E::F::from(M31::from(57468));
        let M31_6 = E::F::from(M31::from(6));
        let M31_64321 = E::F::from(M31::from(64321));
        let M31_7 = E::F::from(M31::from(7));
        let M31_8067 = E::F::from(M31::from(8067));
        let M31_9812 = E::F::from(M31::from(9812));

        ReadBlake2BWord::evaluate(
            [create_blake_2_b_round_input_d8e0b_input_limb_0.clone()],
            low_16_bits_low_col0.clone(),
            low_16_bits_high_col1.clone(),
            high_16_bits_low_col2.clone(),
            high_16_bits_high_col3.clone(),
            u16_0_7_ms_bits_col4.clone(),
            u16_1_shifted_2_col5.clone(),
            u16_1_5_ms_bits_col6.clone(),
            u16_2_shifted_4_col7.clone(),
            u16_2_3_ms_bits_col8.clone(),
            u16_3_shifted_6_col9.clone(),
            u16_3_1_ms_bit_col10.clone(),
            h_0_id_col11.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadBlake2BWord::evaluate(
            [(create_blake_2_b_round_input_d8e0b_input_limb_0.clone() + M31_1.clone())],
            low_16_bits_low_col12.clone(),
            low_16_bits_high_col13.clone(),
            high_16_bits_low_col14.clone(),
            high_16_bits_high_col15.clone(),
            u16_0_7_ms_bits_col16.clone(),
            u16_1_shifted_2_col17.clone(),
            u16_1_5_ms_bits_col18.clone(),
            u16_2_shifted_4_col19.clone(),
            u16_2_3_ms_bits_col20.clone(),
            u16_3_shifted_6_col21.clone(),
            u16_3_1_ms_bit_col22.clone(),
            h_1_id_col23.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadBlake2BWord::evaluate(
            [(create_blake_2_b_round_input_d8e0b_input_limb_0.clone() + M31_2.clone())],
            low_16_bits_low_col24.clone(),
            low_16_bits_high_col25.clone(),
            high_16_bits_low_col26.clone(),
            high_16_bits_high_col27.clone(),
            u16_0_7_ms_bits_col28.clone(),
            u16_1_shifted_2_col29.clone(),
            u16_1_5_ms_bits_col30.clone(),
            u16_2_shifted_4_col31.clone(),
            u16_2_3_ms_bits_col32.clone(),
            u16_3_shifted_6_col33.clone(),
            u16_3_1_ms_bit_col34.clone(),
            h_2_id_col35.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadBlake2BWord::evaluate(
            [(create_blake_2_b_round_input_d8e0b_input_limb_0.clone() + M31_3.clone())],
            low_16_bits_low_col36.clone(),
            low_16_bits_high_col37.clone(),
            high_16_bits_low_col38.clone(),
            high_16_bits_high_col39.clone(),
            u16_0_7_ms_bits_col40.clone(),
            u16_1_shifted_2_col41.clone(),
            u16_1_5_ms_bits_col42.clone(),
            u16_2_shifted_4_col43.clone(),
            u16_2_3_ms_bits_col44.clone(),
            u16_3_shifted_6_col45.clone(),
            u16_3_1_ms_bit_col46.clone(),
            h_3_id_col47.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadBlake2BWord::evaluate(
            [(create_blake_2_b_round_input_d8e0b_input_limb_0.clone() + M31_4.clone())],
            low_16_bits_low_col48.clone(),
            low_16_bits_high_col49.clone(),
            high_16_bits_low_col50.clone(),
            high_16_bits_high_col51.clone(),
            u16_0_7_ms_bits_col52.clone(),
            u16_1_shifted_2_col53.clone(),
            u16_1_5_ms_bits_col54.clone(),
            u16_2_shifted_4_col55.clone(),
            u16_2_3_ms_bits_col56.clone(),
            u16_3_shifted_6_col57.clone(),
            u16_3_1_ms_bit_col58.clone(),
            h_4_id_col59.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadBlake2BWord::evaluate(
            [(create_blake_2_b_round_input_d8e0b_input_limb_0.clone() + M31_5.clone())],
            low_16_bits_low_col60.clone(),
            low_16_bits_high_col61.clone(),
            high_16_bits_low_col62.clone(),
            high_16_bits_high_col63.clone(),
            u16_0_7_ms_bits_col64.clone(),
            u16_1_shifted_2_col65.clone(),
            u16_1_5_ms_bits_col66.clone(),
            u16_2_shifted_4_col67.clone(),
            u16_2_3_ms_bits_col68.clone(),
            u16_3_shifted_6_col69.clone(),
            u16_3_1_ms_bit_col70.clone(),
            h_5_id_col71.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadBlake2BWord::evaluate(
            [(create_blake_2_b_round_input_d8e0b_input_limb_0.clone() + M31_6.clone())],
            low_16_bits_low_col72.clone(),
            low_16_bits_high_col73.clone(),
            high_16_bits_low_col74.clone(),
            high_16_bits_high_col75.clone(),
            u16_0_7_ms_bits_col76.clone(),
            u16_1_shifted_2_col77.clone(),
            u16_1_5_ms_bits_col78.clone(),
            u16_2_shifted_4_col79.clone(),
            u16_2_3_ms_bits_col80.clone(),
            u16_3_shifted_6_col81.clone(),
            u16_3_1_ms_bit_col82.clone(),
            h_6_id_col83.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        ReadBlake2BWord::evaluate(
            [(create_blake_2_b_round_input_d8e0b_input_limb_0.clone() + M31_7.clone())],
            low_16_bits_low_col84.clone(),
            low_16_bits_high_col85.clone(),
            high_16_bits_low_col86.clone(),
            high_16_bits_high_col87.clone(),
            u16_0_7_ms_bits_col88.clone(),
            u16_1_shifted_2_col89.clone(),
            u16_1_5_ms_bits_col90.clone(),
            u16_2_shifted_4_col91.clone(),
            u16_2_3_ms_bits_col92.clone(),
            u16_3_shifted_6_col93.clone(),
            u16_3_1_ms_bit_col94.clone(),
            h_7_id_col95.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        let [xor_64_output_tmp_d8e0b_185_limb_0, xor_64_output_tmp_d8e0b_185_limb_1, xor_64_output_tmp_d8e0b_185_limb_2, xor_64_output_tmp_d8e0b_185_limb_3] =
            Xor64::evaluate(
                [
                    create_blake_2_b_round_input_d8e0b_input_limb_1.clone(),
                    create_blake_2_b_round_input_d8e0b_input_limb_2.clone(),
                    create_blake_2_b_round_input_d8e0b_input_limb_3.clone(),
                    create_blake_2_b_round_input_d8e0b_input_limb_4.clone(),
                    M31_33489.clone(),
                    M31_44518.clone(),
                    M31_21119.clone(),
                    M31_20750.clone(),
                ],
                ms_8_bits_col96.clone(),
                ms_8_bits_col97.clone(),
                ms_8_bits_col98.clone(),
                ms_8_bits_col99.clone(),
                ms_8_bits_col100.clone(),
                ms_8_bits_col101.clone(),
                ms_8_bits_col102.clone(),
                ms_8_bits_col103.clone(),
                xor_col104.clone(),
                xor_col105.clone(),
                xor_col106.clone(),
                xor_col107.clone(),
                xor_col108.clone(),
                xor_col109.clone(),
                xor_col110.clone(),
                xor_col111.clone(),
                verify_bitwise_xor_8_lookup_elements,
                eval,
            );
        let state_14_conditional_xor_tmp_d8e0b_186_limb_0 = eval.add_intermediate(
            ((create_blake_2_b_round_input_d8e0b_input_limb_5.clone() * M31_17044.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_d8e0b_input_limb_5.clone())
                    * M31_48491.clone())),
        );
        let state_14_conditional_xor_tmp_d8e0b_186_limb_1 = eval.add_intermediate(
            ((create_blake_2_b_round_input_d8e0b_input_limb_5.clone() * M31_1214.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_d8e0b_input_limb_5.clone())
                    * M31_64321.clone())),
        );
        let state_14_conditional_xor_tmp_d8e0b_186_limb_2 = eval.add_intermediate(
            ((create_blake_2_b_round_input_d8e0b_input_limb_5.clone() * M31_9812.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_d8e0b_input_limb_5.clone())
                    * M31_55723.clone())),
        );
        let state_14_conditional_xor_tmp_d8e0b_186_limb_3 = eval.add_intermediate(
            ((create_blake_2_b_round_input_d8e0b_input_limb_5.clone() * M31_57468.clone())
                + ((M31_1.clone() - create_blake_2_b_round_input_d8e0b_input_limb_5.clone())
                    * M31_8067.clone())),
        );
        [
            xor_64_output_tmp_d8e0b_185_limb_0.clone(),
            xor_64_output_tmp_d8e0b_185_limb_1.clone(),
            xor_64_output_tmp_d8e0b_185_limb_2.clone(),
            xor_64_output_tmp_d8e0b_185_limb_3.clone(),
            state_14_conditional_xor_tmp_d8e0b_186_limb_0.clone(),
            state_14_conditional_xor_tmp_d8e0b_186_limb_1.clone(),
            state_14_conditional_xor_tmp_d8e0b_186_limb_2.clone(),
            state_14_conditional_xor_tmp_d8e0b_186_limb_3.clone(),
        ]
    }
}
