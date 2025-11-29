// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::verify_blake_2_b_word::VerifyBlake2BWord;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct ReadBlake2BWord {}

impl ReadBlake2BWord {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [read_blake_2_b_word_input]: [E::F; 1],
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
        id_col11: E::F,
        range_check_7_2_5_lookup_elements: &relations::RangeCheck_7_2_5,
        range_check_4_3_6_lookup_elements: &relations::RangeCheck_4_3_6,
        range_check_1_lookup_elements: &relations::RangeCheck_1,
        memory_address_to_id_lookup_elements: &relations::MemoryAddressToId,
        memory_id_to_big_lookup_elements: &relations::MemoryIdToBig,
        eval: &mut E,
    ) -> [E::F; 0] {
        VerifyBlake2BWord::evaluate(
            [
                read_blake_2_b_word_input.clone(),
                low_16_bits_low_col0.clone(),
                low_16_bits_high_col1.clone(),
                high_16_bits_low_col2.clone(),
                high_16_bits_high_col3.clone(),
            ],
            u16_0_7_ms_bits_col4.clone(),
            u16_1_shifted_2_col5.clone(),
            u16_1_5_ms_bits_col6.clone(),
            u16_2_shifted_4_col7.clone(),
            u16_2_3_ms_bits_col8.clone(),
            u16_3_shifted_6_col9.clone(),
            u16_3_1_ms_bit_col10.clone(),
            id_col11.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_6_lookup_elements,
            range_check_1_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        []
    }
}
