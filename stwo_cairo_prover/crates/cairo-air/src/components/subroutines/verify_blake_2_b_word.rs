// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::mem_verify::MemVerify;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct VerifyBlake2BWord {}

impl VerifyBlake2BWord {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [verify_blake_2_b_word_input_limb_0, verify_blake_2_b_word_input_limb_1, verify_blake_2_b_word_input_limb_2, verify_blake_2_b_word_input_limb_3, verify_blake_2_b_word_input_limb_4]: [E::F; 5],
        u16_0_7_ms_bits_col0: E::F,
        u16_1_shifted_2_col1: E::F,
        u16_1_5_ms_bits_col2: E::F,
        u16_2_shifted_4_col3: E::F,
        u16_2_3_ms_bits_col4: E::F,
        u16_3_shifted_6_col5: E::F,
        u16_3_1_ms_bit_col6: E::F,
        id_col7: E::F,
        range_check_7_2_5_lookup_elements: &relations::RangeCheck_7_2_5,
        range_check_4_3_6_lookup_elements: &relations::RangeCheck_4_3_6,
        range_check_1_lookup_elements: &relations::RangeCheck_1,
        memory_address_to_id_lookup_elements: &relations::MemoryAddressToId,
        memory_id_to_big_lookup_elements: &relations::MemoryIdToBig,
        eval: &mut E,
    ) -> [E::F; 0] {
        let M31_0 = E::F::from(M31::from(0));
        let M31_128 = E::F::from(M31::from(128));
        let M31_16 = E::F::from(M31::from(16));
        let M31_32 = E::F::from(M31::from(32));
        let M31_4 = E::F::from(M31::from(4));
        let M31_512 = E::F::from(M31::from(512));
        let M31_64 = E::F::from(M31::from(64));
        let M31_8 = E::F::from(M31::from(8));

        let u16_1_2_ls_bits_tmp_d262e_2 = eval.add_intermediate(
            (verify_blake_2_b_word_input_limb_2.clone()
                - (u16_1_shifted_2_col1.clone() * M31_4.clone())),
        );
        let u16_2_4_ls_bits_tmp_d262e_5 = eval.add_intermediate(
            (verify_blake_2_b_word_input_limb_3.clone()
                - (u16_2_shifted_4_col3.clone() * M31_16.clone())),
        );
        let u16_3_6_ls_bits_tmp_d262e_8 = eval.add_intermediate(
            (verify_blake_2_b_word_input_limb_4.clone()
                - (u16_3_shifted_6_col5.clone() * M31_64.clone())),
        );
        eval.add_to_relation(RelationEntry::new(
            range_check_7_2_5_lookup_elements,
            E::EF::one(),
            &[
                u16_0_7_ms_bits_col0.clone(),
                u16_1_2_ls_bits_tmp_d262e_2.clone(),
                u16_1_5_ms_bits_col2.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            range_check_4_3_6_lookup_elements,
            E::EF::one(),
            &[
                u16_2_4_ls_bits_tmp_d262e_5.clone(),
                u16_2_3_ms_bits_col4.clone(),
                u16_3_6_ls_bits_tmp_d262e_8.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            range_check_1_lookup_elements,
            E::EF::one(),
            std::slice::from_ref(&u16_3_1_ms_bit_col6),
        ));

        MemVerify::evaluate(
            [
                verify_blake_2_b_word_input_limb_0.clone(),
                (verify_blake_2_b_word_input_limb_1.clone()
                    - (u16_0_7_ms_bits_col0.clone() * M31_512.clone())),
                (u16_0_7_ms_bits_col0.clone()
                    + (u16_1_2_ls_bits_tmp_d262e_2.clone() * M31_128.clone())),
                (u16_1_shifted_2_col1.clone() - (u16_1_5_ms_bits_col2.clone() * M31_512.clone())),
                (u16_1_5_ms_bits_col2.clone()
                    + (u16_2_4_ls_bits_tmp_d262e_5.clone() * M31_32.clone())),
                (u16_2_shifted_4_col3.clone() - (u16_2_3_ms_bits_col4.clone() * M31_512.clone())),
                (u16_2_3_ms_bits_col4.clone()
                    + (u16_3_6_ls_bits_tmp_d262e_8.clone() * M31_8.clone())),
                (u16_3_shifted_6_col5.clone() - (u16_3_1_ms_bit_col6.clone() * M31_512.clone())),
                u16_3_1_ms_bit_col6.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
                M31_0.clone(),
            ],
            id_col7.clone(),
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        []
    }
}
