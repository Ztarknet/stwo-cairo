// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::verify_u_64::VerifyU64;

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize)]
pub struct ReadU64 {}

impl ReadU64 {
    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    #[allow(clippy::unused_unit)]
    #[allow(unused_variables)]
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate<E: EvalAtRow>(
        [read_u_64_input]: [E::F; 1],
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
        id_col11: E::F,
        range_check_7_2_5_lookup_elements: &relations::RangeCheck_7_2_5,
        range_check_4_3_lookup_elements: &relations::RangeCheck_4_3,
        range_check_6_lookup_elements: &relations::RangeCheck_6,
        memory_address_to_id_lookup_elements: &relations::MemoryAddressToId,
        memory_id_to_big_lookup_elements: &relations::MemoryIdToBig,
        eval: &mut E,
    ) -> [E::F; 0] {
        VerifyU64::evaluate(
            [
                read_u_64_input.clone(),
                u16_0_col0.clone(),
                u16_1_col1.clone(),
                u16_2_col2.clone(),
                u16_3_col3.clone(),
            ],
            u16_0_7_ms_col4.clone(),
            u16_1_14_ms_col5.clone(),
            u16_1_5_ms_col6.clone(),
            u16_2_12_ms_col7.clone(),
            u16_2_3_ms_col8.clone(),
            u16_3_10_ms_col9.clone(),
            u16_3_1_ms_col10.clone(),
            id_col11.clone(),
            range_check_7_2_5_lookup_elements,
            range_check_4_3_lookup_elements,
            range_check_6_lookup_elements,
            memory_address_to_id_lookup_elements,
            memory_id_to_big_lookup_elements,
            eval,
        );
        []
    }
}
