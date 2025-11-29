// This file was created by the AIR team.

use crate::components::subroutines::triple_sum_64::triple_sum_64_evaluate;
use crate::components::subroutines::xor_rot_64_r_16::xor_rot_64_r_16_evaluate;
use crate::components::subroutines::xor_rot_64_r_24::xor_rot_64_r_24_evaluate;
use crate::components::subroutines::xor_rot_64_r_32::xor_rot_64_r_32_evaluate;
use crate::components::subroutines::xor_rot_64_r_63::xor_rot_64_r_63_evaluate;
use crate::prelude::*;

pub const N_TRACE_COLUMNS: usize = 109;
pub const RELATION_USES_PER_ROW: [(felt252, u32); 2] = [
    ('VerifyBitwiseXor_8', 16), ('VerifyBitwiseXor_8_B', 16),
];

#[derive(Drop, Serde, Copy)]
pub struct Claim {
    pub log_size: u32,
}

pub impl ClaimImpl of ClaimTrait<Claim> {
    fn log_sizes(self: @Claim) -> TreeArray<Span<u32>> {
        let log_size = *(self.log_size);
        let preprocessed_log_sizes = array![log_size].span();
        let trace_log_sizes = [log_size; N_TRACE_COLUMNS].span();
        let interaction_log_sizes = [log_size; 68].span();
        array![preprocessed_log_sizes, trace_log_sizes, interaction_log_sizes]
    }

    fn mix_into(self: @Claim, ref channel: Channel) {
        channel.mix_u64((*(self.log_size)).into());
    }

    fn accumulate_relation_uses(self: @Claim, ref relation_uses: RelationUsesDict) {
        accumulate_relation_uses(ref relation_uses, RELATION_USES_PER_ROW.span(), *self.log_size);
    }
}

#[derive(Drop, Serde, Copy)]
pub struct InteractionClaim {
    pub claimed_sum: QM31,
}

#[generate_trait]
pub impl InteractionClaimImpl of InteractionClaimTrait {
    fn mix_into(self: @InteractionClaim, ref channel: Channel) {
        channel.mix_felts([*self.claimed_sum].span());
    }
}


#[derive(Drop)]
pub struct Component {
    pub claim: Claim,
    pub interaction_claim: InteractionClaim,
    pub verify_bitwise_xor_8_lookup_elements: crate::VerifyBitwiseXor_8Elements,
    pub verify_bitwise_xor_8_b_lookup_elements: crate::VerifyBitwiseXor_8_BElements,
    pub blake_twob_g_lookup_elements: crate::BlakeTwobGElements,
}

pub impl NewComponentImpl of NewComponent<Component> {
    type Claim = Claim;
    type InteractionClaim = InteractionClaim;

    fn new(
        claim: @Claim,
        interaction_claim: @InteractionClaim,
        interaction_elements: @CairoInteractionElements,
    ) -> Component {
        Component {
            claim: *claim,
            interaction_claim: *interaction_claim,
            verify_bitwise_xor_8_lookup_elements: interaction_elements.verify_bitwise_xor_8.clone(),
            verify_bitwise_xor_8_b_lookup_elements: interaction_elements
                .verify_bitwise_xor_8_b
                .clone(),
            blake_twob_g_lookup_elements: interaction_elements.blake_twob_g.clone(),
        }
    }
}

pub impl CairoComponentImpl of CairoComponent<Component> {
    fn evaluate_constraints_at_point(
        self: @Component,
        ref sum: QM31,
        ref preprocessed_mask_values: PreprocessedMaskValues,
        ref trace_mask_values: ColumnSpan<Span<QM31>>,
        ref interaction_trace_mask_values: ColumnSpan<Span<QM31>>,
        random_coeff: QM31,
        point: CirclePoint<QM31>,
    ) {
        let log_size = *(self.claim.log_size);
        let trace_domain = CanonicCosetImpl::new(log_size);
        let domain_vanishing_eval_inv = trace_domain.eval_vanishing(point).inverse();
        let claimed_sum = *self.interaction_claim.claimed_sum;
        let column_size = m31(pow2(log_size));
        let mut verify_bitwise_xor_8_sum_0: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_1: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_2: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_3: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_4: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_5: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_6: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_7: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_8: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_9: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_10: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_11: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_12: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_13: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_14: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_15: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_16: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_17: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_18: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_19: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_20: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_21: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_22: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_23: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_24: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_25: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_26: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_sum_27: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_28: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_29: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_30: QM31 = Zero::zero();
        let mut verify_bitwise_xor_8_b_sum_31: QM31 = Zero::zero();
        let mut blake_twob_g_sum_32: QM31 = Zero::zero();

        let [
            input_limb_0_col0,
            input_limb_1_col1,
            input_limb_2_col2,
            input_limb_3_col3,
            input_limb_4_col4,
            input_limb_5_col5,
            input_limb_6_col6,
            input_limb_7_col7,
            input_limb_8_col8,
            input_limb_9_col9,
            input_limb_10_col10,
            input_limb_11_col11,
            input_limb_12_col12,
            input_limb_13_col13,
            input_limb_14_col14,
            input_limb_15_col15,
            input_limb_16_col16,
            input_limb_17_col17,
            input_limb_18_col18,
            input_limb_19_col19,
            input_limb_20_col20,
            input_limb_21_col21,
            input_limb_22_col22,
            input_limb_23_col23,
            triple_sum64_res_limb_0_col24,
            triple_sum64_res_limb_1_col25,
            triple_sum64_res_limb_2_col26,
            triple_sum64_res_limb_3_col27,
            ms_8_bits_col28,
            ms_8_bits_col29,
            xor_col30,
            xor_col31,
            ms_8_bits_col32,
            ms_8_bits_col33,
            xor_col34,
            xor_col35,
            ms_8_bits_col36,
            ms_8_bits_col37,
            xor_col38,
            xor_col39,
            ms_8_bits_col40,
            ms_8_bits_col41,
            xor_col42,
            xor_col43,
            triple_sum64_res_limb_0_col44,
            triple_sum64_res_limb_1_col45,
            triple_sum64_res_limb_2_col46,
            triple_sum64_res_limb_3_col47,
            ms_8_bits_col48,
            ms_8_bits_col49,
            xor_col50,
            xor_col51,
            ms_8_bits_col52,
            ms_8_bits_col53,
            xor_col54,
            xor_col55,
            ms_8_bits_col56,
            ms_8_bits_col57,
            xor_col58,
            xor_col59,
            ms_8_bits_col60,
            ms_8_bits_col61,
            xor_col62,
            xor_col63,
            triple_sum64_res_limb_0_col64,
            triple_sum64_res_limb_1_col65,
            triple_sum64_res_limb_2_col66,
            triple_sum64_res_limb_3_col67,
            ms_8_bits_col68,
            ms_8_bits_col69,
            xor_col70,
            xor_col71,
            ms_8_bits_col72,
            ms_8_bits_col73,
            xor_col74,
            xor_col75,
            ms_8_bits_col76,
            ms_8_bits_col77,
            xor_col78,
            xor_col79,
            ms_8_bits_col80,
            ms_8_bits_col81,
            xor_col82,
            xor_col83,
            triple_sum64_res_limb_0_col84,
            triple_sum64_res_limb_1_col85,
            triple_sum64_res_limb_2_col86,
            triple_sum64_res_limb_3_col87,
            ms_8_bits_col88,
            ms_8_bits_col89,
            xor_col90,
            xor_col91,
            ms_8_bits_col92,
            ms_8_bits_col93,
            xor_col94,
            xor_col95,
            ms_8_bits_col96,
            ms_8_bits_col97,
            xor_col98,
            xor_col99,
            ms_8_bits_col100,
            ms_8_bits_col101,
            xor_col102,
            xor_col103,
            ms_1_bits_col104,
            ms_1_bits_col105,
            ms_1_bits_col106,
            ms_1_bits_col107,
            enabler,
        ]: [Span<QM31>; 109] =
            (*trace_mask_values
            .multi_pop_front()
            .unwrap())
            .unbox();
        let [input_limb_0_col0]: [QM31; 1] = (*input_limb_0_col0.try_into().unwrap()).unbox();
        let [input_limb_1_col1]: [QM31; 1] = (*input_limb_1_col1.try_into().unwrap()).unbox();
        let [input_limb_2_col2]: [QM31; 1] = (*input_limb_2_col2.try_into().unwrap()).unbox();
        let [input_limb_3_col3]: [QM31; 1] = (*input_limb_3_col3.try_into().unwrap()).unbox();
        let [input_limb_4_col4]: [QM31; 1] = (*input_limb_4_col4.try_into().unwrap()).unbox();
        let [input_limb_5_col5]: [QM31; 1] = (*input_limb_5_col5.try_into().unwrap()).unbox();
        let [input_limb_6_col6]: [QM31; 1] = (*input_limb_6_col6.try_into().unwrap()).unbox();
        let [input_limb_7_col7]: [QM31; 1] = (*input_limb_7_col7.try_into().unwrap()).unbox();
        let [input_limb_8_col8]: [QM31; 1] = (*input_limb_8_col8.try_into().unwrap()).unbox();
        let [input_limb_9_col9]: [QM31; 1] = (*input_limb_9_col9.try_into().unwrap()).unbox();
        let [input_limb_10_col10]: [QM31; 1] = (*input_limb_10_col10.try_into().unwrap()).unbox();
        let [input_limb_11_col11]: [QM31; 1] = (*input_limb_11_col11.try_into().unwrap()).unbox();
        let [input_limb_12_col12]: [QM31; 1] = (*input_limb_12_col12.try_into().unwrap()).unbox();
        let [input_limb_13_col13]: [QM31; 1] = (*input_limb_13_col13.try_into().unwrap()).unbox();
        let [input_limb_14_col14]: [QM31; 1] = (*input_limb_14_col14.try_into().unwrap()).unbox();
        let [input_limb_15_col15]: [QM31; 1] = (*input_limb_15_col15.try_into().unwrap()).unbox();
        let [input_limb_16_col16]: [QM31; 1] = (*input_limb_16_col16.try_into().unwrap()).unbox();
        let [input_limb_17_col17]: [QM31; 1] = (*input_limb_17_col17.try_into().unwrap()).unbox();
        let [input_limb_18_col18]: [QM31; 1] = (*input_limb_18_col18.try_into().unwrap()).unbox();
        let [input_limb_19_col19]: [QM31; 1] = (*input_limb_19_col19.try_into().unwrap()).unbox();
        let [input_limb_20_col20]: [QM31; 1] = (*input_limb_20_col20.try_into().unwrap()).unbox();
        let [input_limb_21_col21]: [QM31; 1] = (*input_limb_21_col21.try_into().unwrap()).unbox();
        let [input_limb_22_col22]: [QM31; 1] = (*input_limb_22_col22.try_into().unwrap()).unbox();
        let [input_limb_23_col23]: [QM31; 1] = (*input_limb_23_col23.try_into().unwrap()).unbox();
        let [triple_sum64_res_limb_0_col24]: [QM31; 1] = (*triple_sum64_res_limb_0_col24
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_1_col25]: [QM31; 1] = (*triple_sum64_res_limb_1_col25
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_2_col26]: [QM31; 1] = (*triple_sum64_res_limb_2_col26
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_3_col27]: [QM31; 1] = (*triple_sum64_res_limb_3_col27
            .try_into()
            .unwrap())
            .unbox();
        let [ms_8_bits_col28]: [QM31; 1] = (*ms_8_bits_col28.try_into().unwrap()).unbox();
        let [ms_8_bits_col29]: [QM31; 1] = (*ms_8_bits_col29.try_into().unwrap()).unbox();
        let [xor_col30]: [QM31; 1] = (*xor_col30.try_into().unwrap()).unbox();
        let [xor_col31]: [QM31; 1] = (*xor_col31.try_into().unwrap()).unbox();
        let [ms_8_bits_col32]: [QM31; 1] = (*ms_8_bits_col32.try_into().unwrap()).unbox();
        let [ms_8_bits_col33]: [QM31; 1] = (*ms_8_bits_col33.try_into().unwrap()).unbox();
        let [xor_col34]: [QM31; 1] = (*xor_col34.try_into().unwrap()).unbox();
        let [xor_col35]: [QM31; 1] = (*xor_col35.try_into().unwrap()).unbox();
        let [ms_8_bits_col36]: [QM31; 1] = (*ms_8_bits_col36.try_into().unwrap()).unbox();
        let [ms_8_bits_col37]: [QM31; 1] = (*ms_8_bits_col37.try_into().unwrap()).unbox();
        let [xor_col38]: [QM31; 1] = (*xor_col38.try_into().unwrap()).unbox();
        let [xor_col39]: [QM31; 1] = (*xor_col39.try_into().unwrap()).unbox();
        let [ms_8_bits_col40]: [QM31; 1] = (*ms_8_bits_col40.try_into().unwrap()).unbox();
        let [ms_8_bits_col41]: [QM31; 1] = (*ms_8_bits_col41.try_into().unwrap()).unbox();
        let [xor_col42]: [QM31; 1] = (*xor_col42.try_into().unwrap()).unbox();
        let [xor_col43]: [QM31; 1] = (*xor_col43.try_into().unwrap()).unbox();
        let [triple_sum64_res_limb_0_col44]: [QM31; 1] = (*triple_sum64_res_limb_0_col44
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_1_col45]: [QM31; 1] = (*triple_sum64_res_limb_1_col45
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_2_col46]: [QM31; 1] = (*triple_sum64_res_limb_2_col46
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_3_col47]: [QM31; 1] = (*triple_sum64_res_limb_3_col47
            .try_into()
            .unwrap())
            .unbox();
        let [ms_8_bits_col48]: [QM31; 1] = (*ms_8_bits_col48.try_into().unwrap()).unbox();
        let [ms_8_bits_col49]: [QM31; 1] = (*ms_8_bits_col49.try_into().unwrap()).unbox();
        let [xor_col50]: [QM31; 1] = (*xor_col50.try_into().unwrap()).unbox();
        let [xor_col51]: [QM31; 1] = (*xor_col51.try_into().unwrap()).unbox();
        let [ms_8_bits_col52]: [QM31; 1] = (*ms_8_bits_col52.try_into().unwrap()).unbox();
        let [ms_8_bits_col53]: [QM31; 1] = (*ms_8_bits_col53.try_into().unwrap()).unbox();
        let [xor_col54]: [QM31; 1] = (*xor_col54.try_into().unwrap()).unbox();
        let [xor_col55]: [QM31; 1] = (*xor_col55.try_into().unwrap()).unbox();
        let [ms_8_bits_col56]: [QM31; 1] = (*ms_8_bits_col56.try_into().unwrap()).unbox();
        let [ms_8_bits_col57]: [QM31; 1] = (*ms_8_bits_col57.try_into().unwrap()).unbox();
        let [xor_col58]: [QM31; 1] = (*xor_col58.try_into().unwrap()).unbox();
        let [xor_col59]: [QM31; 1] = (*xor_col59.try_into().unwrap()).unbox();
        let [ms_8_bits_col60]: [QM31; 1] = (*ms_8_bits_col60.try_into().unwrap()).unbox();
        let [ms_8_bits_col61]: [QM31; 1] = (*ms_8_bits_col61.try_into().unwrap()).unbox();
        let [xor_col62]: [QM31; 1] = (*xor_col62.try_into().unwrap()).unbox();
        let [xor_col63]: [QM31; 1] = (*xor_col63.try_into().unwrap()).unbox();
        let [triple_sum64_res_limb_0_col64]: [QM31; 1] = (*triple_sum64_res_limb_0_col64
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_1_col65]: [QM31; 1] = (*triple_sum64_res_limb_1_col65
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_2_col66]: [QM31; 1] = (*triple_sum64_res_limb_2_col66
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_3_col67]: [QM31; 1] = (*triple_sum64_res_limb_3_col67
            .try_into()
            .unwrap())
            .unbox();
        let [ms_8_bits_col68]: [QM31; 1] = (*ms_8_bits_col68.try_into().unwrap()).unbox();
        let [ms_8_bits_col69]: [QM31; 1] = (*ms_8_bits_col69.try_into().unwrap()).unbox();
        let [xor_col70]: [QM31; 1] = (*xor_col70.try_into().unwrap()).unbox();
        let [xor_col71]: [QM31; 1] = (*xor_col71.try_into().unwrap()).unbox();
        let [ms_8_bits_col72]: [QM31; 1] = (*ms_8_bits_col72.try_into().unwrap()).unbox();
        let [ms_8_bits_col73]: [QM31; 1] = (*ms_8_bits_col73.try_into().unwrap()).unbox();
        let [xor_col74]: [QM31; 1] = (*xor_col74.try_into().unwrap()).unbox();
        let [xor_col75]: [QM31; 1] = (*xor_col75.try_into().unwrap()).unbox();
        let [ms_8_bits_col76]: [QM31; 1] = (*ms_8_bits_col76.try_into().unwrap()).unbox();
        let [ms_8_bits_col77]: [QM31; 1] = (*ms_8_bits_col77.try_into().unwrap()).unbox();
        let [xor_col78]: [QM31; 1] = (*xor_col78.try_into().unwrap()).unbox();
        let [xor_col79]: [QM31; 1] = (*xor_col79.try_into().unwrap()).unbox();
        let [ms_8_bits_col80]: [QM31; 1] = (*ms_8_bits_col80.try_into().unwrap()).unbox();
        let [ms_8_bits_col81]: [QM31; 1] = (*ms_8_bits_col81.try_into().unwrap()).unbox();
        let [xor_col82]: [QM31; 1] = (*xor_col82.try_into().unwrap()).unbox();
        let [xor_col83]: [QM31; 1] = (*xor_col83.try_into().unwrap()).unbox();
        let [triple_sum64_res_limb_0_col84]: [QM31; 1] = (*triple_sum64_res_limb_0_col84
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_1_col85]: [QM31; 1] = (*triple_sum64_res_limb_1_col85
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_2_col86]: [QM31; 1] = (*triple_sum64_res_limb_2_col86
            .try_into()
            .unwrap())
            .unbox();
        let [triple_sum64_res_limb_3_col87]: [QM31; 1] = (*triple_sum64_res_limb_3_col87
            .try_into()
            .unwrap())
            .unbox();
        let [ms_8_bits_col88]: [QM31; 1] = (*ms_8_bits_col88.try_into().unwrap()).unbox();
        let [ms_8_bits_col89]: [QM31; 1] = (*ms_8_bits_col89.try_into().unwrap()).unbox();
        let [xor_col90]: [QM31; 1] = (*xor_col90.try_into().unwrap()).unbox();
        let [xor_col91]: [QM31; 1] = (*xor_col91.try_into().unwrap()).unbox();
        let [ms_8_bits_col92]: [QM31; 1] = (*ms_8_bits_col92.try_into().unwrap()).unbox();
        let [ms_8_bits_col93]: [QM31; 1] = (*ms_8_bits_col93.try_into().unwrap()).unbox();
        let [xor_col94]: [QM31; 1] = (*xor_col94.try_into().unwrap()).unbox();
        let [xor_col95]: [QM31; 1] = (*xor_col95.try_into().unwrap()).unbox();
        let [ms_8_bits_col96]: [QM31; 1] = (*ms_8_bits_col96.try_into().unwrap()).unbox();
        let [ms_8_bits_col97]: [QM31; 1] = (*ms_8_bits_col97.try_into().unwrap()).unbox();
        let [xor_col98]: [QM31; 1] = (*xor_col98.try_into().unwrap()).unbox();
        let [xor_col99]: [QM31; 1] = (*xor_col99.try_into().unwrap()).unbox();
        let [ms_8_bits_col100]: [QM31; 1] = (*ms_8_bits_col100.try_into().unwrap()).unbox();
        let [ms_8_bits_col101]: [QM31; 1] = (*ms_8_bits_col101.try_into().unwrap()).unbox();
        let [xor_col102]: [QM31; 1] = (*xor_col102.try_into().unwrap()).unbox();
        let [xor_col103]: [QM31; 1] = (*xor_col103.try_into().unwrap()).unbox();
        let [ms_1_bits_col104]: [QM31; 1] = (*ms_1_bits_col104.try_into().unwrap()).unbox();
        let [ms_1_bits_col105]: [QM31; 1] = (*ms_1_bits_col105.try_into().unwrap()).unbox();
        let [ms_1_bits_col106]: [QM31; 1] = (*ms_1_bits_col106.try_into().unwrap()).unbox();
        let [ms_1_bits_col107]: [QM31; 1] = (*ms_1_bits_col107.try_into().unwrap()).unbox();
        let [enabler]: [QM31; 1] = (*enabler.try_into().unwrap()).unbox();

        core::internal::revoke_ap_tracking();

        let constraint_quotient = (enabler * enabler - enabler) * domain_vanishing_eval_inv;
        sum = sum * random_coeff + constraint_quotient;
        triple_sum_64_evaluate(
            [
                input_limb_0_col0, input_limb_1_col1, input_limb_2_col2, input_limb_3_col3,
                input_limb_4_col4, input_limb_5_col5, input_limb_6_col6, input_limb_7_col7,
                input_limb_16_col16, input_limb_17_col17, input_limb_18_col18, input_limb_19_col19,
            ],
            triple_sum64_res_limb_0_col24,
            triple_sum64_res_limb_1_col25,
            triple_sum64_res_limb_2_col26,
            triple_sum64_res_limb_3_col27,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );
        let [
            xor_rot_64_r_32_output_tmp_fe2d5_39_limb_0,
            xor_rot_64_r_32_output_tmp_fe2d5_39_limb_1,
            xor_rot_64_r_32_output_tmp_fe2d5_39_limb_2,
            xor_rot_64_r_32_output_tmp_fe2d5_39_limb_3,
        ] =
            xor_rot_64_r_32_evaluate(
            [
                triple_sum64_res_limb_0_col24, triple_sum64_res_limb_1_col25,
                triple_sum64_res_limb_2_col26, triple_sum64_res_limb_3_col27, input_limb_12_col12,
                input_limb_13_col13, input_limb_14_col14, input_limb_15_col15,
            ],
            ms_8_bits_col28,
            ms_8_bits_col29,
            xor_col30,
            xor_col31,
            ms_8_bits_col32,
            ms_8_bits_col33,
            xor_col34,
            xor_col35,
            ms_8_bits_col36,
            ms_8_bits_col37,
            xor_col38,
            xor_col39,
            ms_8_bits_col40,
            ms_8_bits_col41,
            xor_col42,
            xor_col43,
            self.verify_bitwise_xor_8_lookup_elements,
            self.verify_bitwise_xor_8_b_lookup_elements,
            ref verify_bitwise_xor_8_sum_0,
            ref verify_bitwise_xor_8_sum_1,
            ref verify_bitwise_xor_8_sum_2,
            ref verify_bitwise_xor_8_sum_3,
            ref verify_bitwise_xor_8_b_sum_4,
            ref verify_bitwise_xor_8_b_sum_5,
            ref verify_bitwise_xor_8_b_sum_6,
            ref verify_bitwise_xor_8_b_sum_7,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );
        triple_sum_64_evaluate(
            [
                input_limb_8_col8, input_limb_9_col9, input_limb_10_col10, input_limb_11_col11,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_0,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_1,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_2,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_3, qm31_const::<0, 0, 0, 0>(),
                qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            ],
            triple_sum64_res_limb_0_col44,
            triple_sum64_res_limb_1_col45,
            triple_sum64_res_limb_2_col46,
            triple_sum64_res_limb_3_col47,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );
        let [
            xor_rot_64_r_24_output_tmp_fe2d5_79_limb_0,
            xor_rot_64_r_24_output_tmp_fe2d5_79_limb_1,
            xor_rot_64_r_24_output_tmp_fe2d5_79_limb_2,
            xor_rot_64_r_24_output_tmp_fe2d5_79_limb_3,
        ] =
            xor_rot_64_r_24_evaluate(
            [
                input_limb_4_col4, input_limb_5_col5, input_limb_6_col6, input_limb_7_col7,
                triple_sum64_res_limb_0_col44, triple_sum64_res_limb_1_col45,
                triple_sum64_res_limb_2_col46, triple_sum64_res_limb_3_col47,
            ],
            ms_8_bits_col48,
            ms_8_bits_col49,
            xor_col50,
            xor_col51,
            ms_8_bits_col52,
            ms_8_bits_col53,
            xor_col54,
            xor_col55,
            ms_8_bits_col56,
            ms_8_bits_col57,
            xor_col58,
            xor_col59,
            ms_8_bits_col60,
            ms_8_bits_col61,
            xor_col62,
            xor_col63,
            self.verify_bitwise_xor_8_lookup_elements,
            self.verify_bitwise_xor_8_b_lookup_elements,
            ref verify_bitwise_xor_8_sum_8,
            ref verify_bitwise_xor_8_sum_9,
            ref verify_bitwise_xor_8_sum_10,
            ref verify_bitwise_xor_8_sum_11,
            ref verify_bitwise_xor_8_b_sum_12,
            ref verify_bitwise_xor_8_b_sum_13,
            ref verify_bitwise_xor_8_b_sum_14,
            ref verify_bitwise_xor_8_b_sum_15,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );
        triple_sum_64_evaluate(
            [
                triple_sum64_res_limb_0_col24, triple_sum64_res_limb_1_col25,
                triple_sum64_res_limb_2_col26, triple_sum64_res_limb_3_col27,
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_0,
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_1,
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_2,
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_3, input_limb_20_col20,
                input_limb_21_col21, input_limb_22_col22, input_limb_23_col23,
            ],
            triple_sum64_res_limb_0_col64,
            triple_sum64_res_limb_1_col65,
            triple_sum64_res_limb_2_col66,
            triple_sum64_res_limb_3_col67,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );
        let [
            xor_rot_64_r_16_output_tmp_fe2d5_119_limb_0,
            xor_rot_64_r_16_output_tmp_fe2d5_119_limb_1,
            xor_rot_64_r_16_output_tmp_fe2d5_119_limb_2,
            xor_rot_64_r_16_output_tmp_fe2d5_119_limb_3,
        ] =
            xor_rot_64_r_16_evaluate(
            [
                triple_sum64_res_limb_0_col64, triple_sum64_res_limb_1_col65,
                triple_sum64_res_limb_2_col66, triple_sum64_res_limb_3_col67,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_0,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_1,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_2,
                xor_rot_64_r_32_output_tmp_fe2d5_39_limb_3,
            ],
            ms_8_bits_col68,
            ms_8_bits_col69,
            xor_col70,
            xor_col71,
            ms_8_bits_col72,
            ms_8_bits_col73,
            xor_col74,
            xor_col75,
            ms_8_bits_col76,
            ms_8_bits_col77,
            xor_col78,
            xor_col79,
            ms_8_bits_col80,
            ms_8_bits_col81,
            xor_col82,
            xor_col83,
            self.verify_bitwise_xor_8_lookup_elements,
            self.verify_bitwise_xor_8_b_lookup_elements,
            ref verify_bitwise_xor_8_sum_16,
            ref verify_bitwise_xor_8_sum_17,
            ref verify_bitwise_xor_8_sum_18,
            ref verify_bitwise_xor_8_sum_19,
            ref verify_bitwise_xor_8_b_sum_20,
            ref verify_bitwise_xor_8_b_sum_21,
            ref verify_bitwise_xor_8_b_sum_22,
            ref verify_bitwise_xor_8_b_sum_23,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );
        triple_sum_64_evaluate(
            [
                triple_sum64_res_limb_0_col44, triple_sum64_res_limb_1_col45,
                triple_sum64_res_limb_2_col46, triple_sum64_res_limb_3_col47,
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_0,
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_1,
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_2,
                xor_rot_64_r_16_output_tmp_fe2d5_119_limb_3, qm31_const::<0, 0, 0, 0>(),
                qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(), qm31_const::<0, 0, 0, 0>(),
            ],
            triple_sum64_res_limb_0_col84,
            triple_sum64_res_limb_1_col85,
            triple_sum64_res_limb_2_col86,
            triple_sum64_res_limb_3_col87,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );
        let [
            xor_rot_64_r_63_output_tmp_fe2d5_167_limb_0,
            xor_rot_64_r_63_output_tmp_fe2d5_167_limb_1,
            xor_rot_64_r_63_output_tmp_fe2d5_167_limb_2,
            xor_rot_64_r_63_output_tmp_fe2d5_167_limb_3,
        ] =
            xor_rot_64_r_63_evaluate(
            [
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_0,
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_1,
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_2,
                xor_rot_64_r_24_output_tmp_fe2d5_79_limb_3, triple_sum64_res_limb_0_col84,
                triple_sum64_res_limb_1_col85, triple_sum64_res_limb_2_col86,
                triple_sum64_res_limb_3_col87,
            ],
            ms_8_bits_col88,
            ms_8_bits_col89,
            xor_col90,
            xor_col91,
            ms_8_bits_col92,
            ms_8_bits_col93,
            xor_col94,
            xor_col95,
            ms_8_bits_col96,
            ms_8_bits_col97,
            xor_col98,
            xor_col99,
            ms_8_bits_col100,
            ms_8_bits_col101,
            xor_col102,
            xor_col103,
            ms_1_bits_col104,
            ms_1_bits_col105,
            ms_1_bits_col106,
            ms_1_bits_col107,
            self.verify_bitwise_xor_8_lookup_elements,
            self.verify_bitwise_xor_8_b_lookup_elements,
            ref verify_bitwise_xor_8_sum_24,
            ref verify_bitwise_xor_8_sum_25,
            ref verify_bitwise_xor_8_sum_26,
            ref verify_bitwise_xor_8_sum_27,
            ref verify_bitwise_xor_8_b_sum_28,
            ref verify_bitwise_xor_8_b_sum_29,
            ref verify_bitwise_xor_8_b_sum_30,
            ref verify_bitwise_xor_8_b_sum_31,
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
        );

        blake_twob_g_sum_32 = self
            .blake_twob_g_lookup_elements
            .combine_qm31(
                [
                    input_limb_0_col0, input_limb_1_col1, input_limb_2_col2, input_limb_3_col3,
                    input_limb_4_col4, input_limb_5_col5, input_limb_6_col6, input_limb_7_col7,
                    input_limb_8_col8, input_limb_9_col9, input_limb_10_col10, input_limb_11_col11,
                    input_limb_12_col12, input_limb_13_col13, input_limb_14_col14,
                    input_limb_15_col15, input_limb_16_col16, input_limb_17_col17,
                    input_limb_18_col18, input_limb_19_col19, input_limb_20_col20,
                    input_limb_21_col21, input_limb_22_col22, input_limb_23_col23,
                    triple_sum64_res_limb_0_col64, triple_sum64_res_limb_1_col65,
                    triple_sum64_res_limb_2_col66, triple_sum64_res_limb_3_col67,
                    xor_rot_64_r_63_output_tmp_fe2d5_167_limb_0,
                    xor_rot_64_r_63_output_tmp_fe2d5_167_limb_1,
                    xor_rot_64_r_63_output_tmp_fe2d5_167_limb_2,
                    xor_rot_64_r_63_output_tmp_fe2d5_167_limb_3, triple_sum64_res_limb_0_col84,
                    triple_sum64_res_limb_1_col85, triple_sum64_res_limb_2_col86,
                    triple_sum64_res_limb_3_col87, xor_rot_64_r_16_output_tmp_fe2d5_119_limb_0,
                    xor_rot_64_r_16_output_tmp_fe2d5_119_limb_1,
                    xor_rot_64_r_16_output_tmp_fe2d5_119_limb_2,
                    xor_rot_64_r_16_output_tmp_fe2d5_119_limb_3,
                ],
            );

        lookup_constraints(
            ref sum,
            domain_vanishing_eval_inv,
            random_coeff,
            claimed_sum,
            enabler,
            column_size,
            ref interaction_trace_mask_values,
            verify_bitwise_xor_8_sum_0,
            verify_bitwise_xor_8_sum_1,
            verify_bitwise_xor_8_sum_2,
            verify_bitwise_xor_8_sum_3,
            verify_bitwise_xor_8_b_sum_4,
            verify_bitwise_xor_8_b_sum_5,
            verify_bitwise_xor_8_b_sum_6,
            verify_bitwise_xor_8_b_sum_7,
            verify_bitwise_xor_8_sum_8,
            verify_bitwise_xor_8_sum_9,
            verify_bitwise_xor_8_sum_10,
            verify_bitwise_xor_8_sum_11,
            verify_bitwise_xor_8_b_sum_12,
            verify_bitwise_xor_8_b_sum_13,
            verify_bitwise_xor_8_b_sum_14,
            verify_bitwise_xor_8_b_sum_15,
            verify_bitwise_xor_8_sum_16,
            verify_bitwise_xor_8_sum_17,
            verify_bitwise_xor_8_sum_18,
            verify_bitwise_xor_8_sum_19,
            verify_bitwise_xor_8_b_sum_20,
            verify_bitwise_xor_8_b_sum_21,
            verify_bitwise_xor_8_b_sum_22,
            verify_bitwise_xor_8_b_sum_23,
            verify_bitwise_xor_8_sum_24,
            verify_bitwise_xor_8_sum_25,
            verify_bitwise_xor_8_sum_26,
            verify_bitwise_xor_8_sum_27,
            verify_bitwise_xor_8_b_sum_28,
            verify_bitwise_xor_8_b_sum_29,
            verify_bitwise_xor_8_b_sum_30,
            verify_bitwise_xor_8_b_sum_31,
            blake_twob_g_sum_32,
        );
    }
}


fn lookup_constraints(
    ref sum: QM31,
    domain_vanishing_eval_inv: QM31,
    random_coeff: QM31,
    claimed_sum: QM31,
    enabler: QM31,
    column_size: M31,
    ref interaction_trace_mask_values: ColumnSpan<Span<QM31>>,
    verify_bitwise_xor_8_sum_0: QM31,
    verify_bitwise_xor_8_sum_1: QM31,
    verify_bitwise_xor_8_sum_2: QM31,
    verify_bitwise_xor_8_sum_3: QM31,
    verify_bitwise_xor_8_b_sum_4: QM31,
    verify_bitwise_xor_8_b_sum_5: QM31,
    verify_bitwise_xor_8_b_sum_6: QM31,
    verify_bitwise_xor_8_b_sum_7: QM31,
    verify_bitwise_xor_8_sum_8: QM31,
    verify_bitwise_xor_8_sum_9: QM31,
    verify_bitwise_xor_8_sum_10: QM31,
    verify_bitwise_xor_8_sum_11: QM31,
    verify_bitwise_xor_8_b_sum_12: QM31,
    verify_bitwise_xor_8_b_sum_13: QM31,
    verify_bitwise_xor_8_b_sum_14: QM31,
    verify_bitwise_xor_8_b_sum_15: QM31,
    verify_bitwise_xor_8_sum_16: QM31,
    verify_bitwise_xor_8_sum_17: QM31,
    verify_bitwise_xor_8_sum_18: QM31,
    verify_bitwise_xor_8_sum_19: QM31,
    verify_bitwise_xor_8_b_sum_20: QM31,
    verify_bitwise_xor_8_b_sum_21: QM31,
    verify_bitwise_xor_8_b_sum_22: QM31,
    verify_bitwise_xor_8_b_sum_23: QM31,
    verify_bitwise_xor_8_sum_24: QM31,
    verify_bitwise_xor_8_sum_25: QM31,
    verify_bitwise_xor_8_sum_26: QM31,
    verify_bitwise_xor_8_sum_27: QM31,
    verify_bitwise_xor_8_b_sum_28: QM31,
    verify_bitwise_xor_8_b_sum_29: QM31,
    verify_bitwise_xor_8_b_sum_30: QM31,
    verify_bitwise_xor_8_b_sum_31: QM31,
    blake_twob_g_sum_32: QM31,
) {
    let [
        trace_2_col0,
        trace_2_col1,
        trace_2_col2,
        trace_2_col3,
        trace_2_col4,
        trace_2_col5,
        trace_2_col6,
        trace_2_col7,
        trace_2_col8,
        trace_2_col9,
        trace_2_col10,
        trace_2_col11,
        trace_2_col12,
        trace_2_col13,
        trace_2_col14,
        trace_2_col15,
        trace_2_col16,
        trace_2_col17,
        trace_2_col18,
        trace_2_col19,
        trace_2_col20,
        trace_2_col21,
        trace_2_col22,
        trace_2_col23,
        trace_2_col24,
        trace_2_col25,
        trace_2_col26,
        trace_2_col27,
        trace_2_col28,
        trace_2_col29,
        trace_2_col30,
        trace_2_col31,
        trace_2_col32,
        trace_2_col33,
        trace_2_col34,
        trace_2_col35,
        trace_2_col36,
        trace_2_col37,
        trace_2_col38,
        trace_2_col39,
        trace_2_col40,
        trace_2_col41,
        trace_2_col42,
        trace_2_col43,
        trace_2_col44,
        trace_2_col45,
        trace_2_col46,
        trace_2_col47,
        trace_2_col48,
        trace_2_col49,
        trace_2_col50,
        trace_2_col51,
        trace_2_col52,
        trace_2_col53,
        trace_2_col54,
        trace_2_col55,
        trace_2_col56,
        trace_2_col57,
        trace_2_col58,
        trace_2_col59,
        trace_2_col60,
        trace_2_col61,
        trace_2_col62,
        trace_2_col63,
        trace_2_col64,
        trace_2_col65,
        trace_2_col66,
        trace_2_col67,
    ]: [Span<QM31>; 68] =
        (*interaction_trace_mask_values
        .multi_pop_front()
        .unwrap())
        .unbox();

    let [trace_2_col0]: [QM31; 1] = (*trace_2_col0.try_into().unwrap()).unbox();
    let [trace_2_col1]: [QM31; 1] = (*trace_2_col1.try_into().unwrap()).unbox();
    let [trace_2_col2]: [QM31; 1] = (*trace_2_col2.try_into().unwrap()).unbox();
    let [trace_2_col3]: [QM31; 1] = (*trace_2_col3.try_into().unwrap()).unbox();
    let [trace_2_col4]: [QM31; 1] = (*trace_2_col4.try_into().unwrap()).unbox();
    let [trace_2_col5]: [QM31; 1] = (*trace_2_col5.try_into().unwrap()).unbox();
    let [trace_2_col6]: [QM31; 1] = (*trace_2_col6.try_into().unwrap()).unbox();
    let [trace_2_col7]: [QM31; 1] = (*trace_2_col7.try_into().unwrap()).unbox();
    let [trace_2_col8]: [QM31; 1] = (*trace_2_col8.try_into().unwrap()).unbox();
    let [trace_2_col9]: [QM31; 1] = (*trace_2_col9.try_into().unwrap()).unbox();
    let [trace_2_col10]: [QM31; 1] = (*trace_2_col10.try_into().unwrap()).unbox();
    let [trace_2_col11]: [QM31; 1] = (*trace_2_col11.try_into().unwrap()).unbox();
    let [trace_2_col12]: [QM31; 1] = (*trace_2_col12.try_into().unwrap()).unbox();
    let [trace_2_col13]: [QM31; 1] = (*trace_2_col13.try_into().unwrap()).unbox();
    let [trace_2_col14]: [QM31; 1] = (*trace_2_col14.try_into().unwrap()).unbox();
    let [trace_2_col15]: [QM31; 1] = (*trace_2_col15.try_into().unwrap()).unbox();
    let [trace_2_col16]: [QM31; 1] = (*trace_2_col16.try_into().unwrap()).unbox();
    let [trace_2_col17]: [QM31; 1] = (*trace_2_col17.try_into().unwrap()).unbox();
    let [trace_2_col18]: [QM31; 1] = (*trace_2_col18.try_into().unwrap()).unbox();
    let [trace_2_col19]: [QM31; 1] = (*trace_2_col19.try_into().unwrap()).unbox();
    let [trace_2_col20]: [QM31; 1] = (*trace_2_col20.try_into().unwrap()).unbox();
    let [trace_2_col21]: [QM31; 1] = (*trace_2_col21.try_into().unwrap()).unbox();
    let [trace_2_col22]: [QM31; 1] = (*trace_2_col22.try_into().unwrap()).unbox();
    let [trace_2_col23]: [QM31; 1] = (*trace_2_col23.try_into().unwrap()).unbox();
    let [trace_2_col24]: [QM31; 1] = (*trace_2_col24.try_into().unwrap()).unbox();
    let [trace_2_col25]: [QM31; 1] = (*trace_2_col25.try_into().unwrap()).unbox();
    let [trace_2_col26]: [QM31; 1] = (*trace_2_col26.try_into().unwrap()).unbox();
    let [trace_2_col27]: [QM31; 1] = (*trace_2_col27.try_into().unwrap()).unbox();
    let [trace_2_col28]: [QM31; 1] = (*trace_2_col28.try_into().unwrap()).unbox();
    let [trace_2_col29]: [QM31; 1] = (*trace_2_col29.try_into().unwrap()).unbox();
    let [trace_2_col30]: [QM31; 1] = (*trace_2_col30.try_into().unwrap()).unbox();
    let [trace_2_col31]: [QM31; 1] = (*trace_2_col31.try_into().unwrap()).unbox();
    let [trace_2_col32]: [QM31; 1] = (*trace_2_col32.try_into().unwrap()).unbox();
    let [trace_2_col33]: [QM31; 1] = (*trace_2_col33.try_into().unwrap()).unbox();
    let [trace_2_col34]: [QM31; 1] = (*trace_2_col34.try_into().unwrap()).unbox();
    let [trace_2_col35]: [QM31; 1] = (*trace_2_col35.try_into().unwrap()).unbox();
    let [trace_2_col36]: [QM31; 1] = (*trace_2_col36.try_into().unwrap()).unbox();
    let [trace_2_col37]: [QM31; 1] = (*trace_2_col37.try_into().unwrap()).unbox();
    let [trace_2_col38]: [QM31; 1] = (*trace_2_col38.try_into().unwrap()).unbox();
    let [trace_2_col39]: [QM31; 1] = (*trace_2_col39.try_into().unwrap()).unbox();
    let [trace_2_col40]: [QM31; 1] = (*trace_2_col40.try_into().unwrap()).unbox();
    let [trace_2_col41]: [QM31; 1] = (*trace_2_col41.try_into().unwrap()).unbox();
    let [trace_2_col42]: [QM31; 1] = (*trace_2_col42.try_into().unwrap()).unbox();
    let [trace_2_col43]: [QM31; 1] = (*trace_2_col43.try_into().unwrap()).unbox();
    let [trace_2_col44]: [QM31; 1] = (*trace_2_col44.try_into().unwrap()).unbox();
    let [trace_2_col45]: [QM31; 1] = (*trace_2_col45.try_into().unwrap()).unbox();
    let [trace_2_col46]: [QM31; 1] = (*trace_2_col46.try_into().unwrap()).unbox();
    let [trace_2_col47]: [QM31; 1] = (*trace_2_col47.try_into().unwrap()).unbox();
    let [trace_2_col48]: [QM31; 1] = (*trace_2_col48.try_into().unwrap()).unbox();
    let [trace_2_col49]: [QM31; 1] = (*trace_2_col49.try_into().unwrap()).unbox();
    let [trace_2_col50]: [QM31; 1] = (*trace_2_col50.try_into().unwrap()).unbox();
    let [trace_2_col51]: [QM31; 1] = (*trace_2_col51.try_into().unwrap()).unbox();
    let [trace_2_col52]: [QM31; 1] = (*trace_2_col52.try_into().unwrap()).unbox();
    let [trace_2_col53]: [QM31; 1] = (*trace_2_col53.try_into().unwrap()).unbox();
    let [trace_2_col54]: [QM31; 1] = (*trace_2_col54.try_into().unwrap()).unbox();
    let [trace_2_col55]: [QM31; 1] = (*trace_2_col55.try_into().unwrap()).unbox();
    let [trace_2_col56]: [QM31; 1] = (*trace_2_col56.try_into().unwrap()).unbox();
    let [trace_2_col57]: [QM31; 1] = (*trace_2_col57.try_into().unwrap()).unbox();
    let [trace_2_col58]: [QM31; 1] = (*trace_2_col58.try_into().unwrap()).unbox();
    let [trace_2_col59]: [QM31; 1] = (*trace_2_col59.try_into().unwrap()).unbox();
    let [trace_2_col60]: [QM31; 1] = (*trace_2_col60.try_into().unwrap()).unbox();
    let [trace_2_col61]: [QM31; 1] = (*trace_2_col61.try_into().unwrap()).unbox();
    let [trace_2_col62]: [QM31; 1] = (*trace_2_col62.try_into().unwrap()).unbox();
    let [trace_2_col63]: [QM31; 1] = (*trace_2_col63.try_into().unwrap()).unbox();
    let [trace_2_col64_neg1, trace_2_col64]: [QM31; 2] = (*trace_2_col64.try_into().unwrap())
        .unbox();
    let [trace_2_col65_neg1, trace_2_col65]: [QM31; 2] = (*trace_2_col65.try_into().unwrap())
        .unbox();
    let [trace_2_col66_neg1, trace_2_col66]: [QM31; 2] = (*trace_2_col66.try_into().unwrap())
        .unbox();
    let [trace_2_col67_neg1, trace_2_col67]: [QM31; 2] = (*trace_2_col67.try_into().unwrap())
        .unbox();

    core::internal::revoke_ap_tracking();

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col0, trace_2_col1, trace_2_col2, trace_2_col3],
    ))
        * verify_bitwise_xor_8_sum_0
        * verify_bitwise_xor_8_sum_1)
        - verify_bitwise_xor_8_sum_0
        - verify_bitwise_xor_8_sum_1)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col4, trace_2_col5, trace_2_col6, trace_2_col7],
    )
        - QM31Impl::from_partial_evals([trace_2_col0, trace_2_col1, trace_2_col2, trace_2_col3]))
        * verify_bitwise_xor_8_sum_2
        * verify_bitwise_xor_8_sum_3)
        - verify_bitwise_xor_8_sum_2
        - verify_bitwise_xor_8_sum_3)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col8, trace_2_col9, trace_2_col10, trace_2_col11],
    )
        - QM31Impl::from_partial_evals([trace_2_col4, trace_2_col5, trace_2_col6, trace_2_col7]))
        * verify_bitwise_xor_8_b_sum_4
        * verify_bitwise_xor_8_b_sum_5)
        - verify_bitwise_xor_8_b_sum_4
        - verify_bitwise_xor_8_b_sum_5)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col12, trace_2_col13, trace_2_col14, trace_2_col15],
    )
        - QM31Impl::from_partial_evals([trace_2_col8, trace_2_col9, trace_2_col10, trace_2_col11]))
        * verify_bitwise_xor_8_b_sum_6
        * verify_bitwise_xor_8_b_sum_7)
        - verify_bitwise_xor_8_b_sum_6
        - verify_bitwise_xor_8_b_sum_7)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col16, trace_2_col17, trace_2_col18, trace_2_col19],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col12, trace_2_col13, trace_2_col14, trace_2_col15],
        ))
        * verify_bitwise_xor_8_sum_8
        * verify_bitwise_xor_8_sum_9)
        - verify_bitwise_xor_8_sum_8
        - verify_bitwise_xor_8_sum_9)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col20, trace_2_col21, trace_2_col22, trace_2_col23],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col16, trace_2_col17, trace_2_col18, trace_2_col19],
        ))
        * verify_bitwise_xor_8_sum_10
        * verify_bitwise_xor_8_sum_11)
        - verify_bitwise_xor_8_sum_10
        - verify_bitwise_xor_8_sum_11)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col24, trace_2_col25, trace_2_col26, trace_2_col27],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col20, trace_2_col21, trace_2_col22, trace_2_col23],
        ))
        * verify_bitwise_xor_8_b_sum_12
        * verify_bitwise_xor_8_b_sum_13)
        - verify_bitwise_xor_8_b_sum_12
        - verify_bitwise_xor_8_b_sum_13)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col28, trace_2_col29, trace_2_col30, trace_2_col31],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col24, trace_2_col25, trace_2_col26, trace_2_col27],
        ))
        * verify_bitwise_xor_8_b_sum_14
        * verify_bitwise_xor_8_b_sum_15)
        - verify_bitwise_xor_8_b_sum_14
        - verify_bitwise_xor_8_b_sum_15)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col32, trace_2_col33, trace_2_col34, trace_2_col35],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col28, trace_2_col29, trace_2_col30, trace_2_col31],
        ))
        * verify_bitwise_xor_8_sum_16
        * verify_bitwise_xor_8_sum_17)
        - verify_bitwise_xor_8_sum_16
        - verify_bitwise_xor_8_sum_17)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col36, trace_2_col37, trace_2_col38, trace_2_col39],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col32, trace_2_col33, trace_2_col34, trace_2_col35],
        ))
        * verify_bitwise_xor_8_sum_18
        * verify_bitwise_xor_8_sum_19)
        - verify_bitwise_xor_8_sum_18
        - verify_bitwise_xor_8_sum_19)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col40, trace_2_col41, trace_2_col42, trace_2_col43],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col36, trace_2_col37, trace_2_col38, trace_2_col39],
        ))
        * verify_bitwise_xor_8_b_sum_20
        * verify_bitwise_xor_8_b_sum_21)
        - verify_bitwise_xor_8_b_sum_20
        - verify_bitwise_xor_8_b_sum_21)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col44, trace_2_col45, trace_2_col46, trace_2_col47],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col40, trace_2_col41, trace_2_col42, trace_2_col43],
        ))
        * verify_bitwise_xor_8_b_sum_22
        * verify_bitwise_xor_8_b_sum_23)
        - verify_bitwise_xor_8_b_sum_22
        - verify_bitwise_xor_8_b_sum_23)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col48, trace_2_col49, trace_2_col50, trace_2_col51],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col44, trace_2_col45, trace_2_col46, trace_2_col47],
        ))
        * verify_bitwise_xor_8_sum_24
        * verify_bitwise_xor_8_sum_25)
        - verify_bitwise_xor_8_sum_24
        - verify_bitwise_xor_8_sum_25)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col52, trace_2_col53, trace_2_col54, trace_2_col55],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col48, trace_2_col49, trace_2_col50, trace_2_col51],
        ))
        * verify_bitwise_xor_8_sum_26
        * verify_bitwise_xor_8_sum_27)
        - verify_bitwise_xor_8_sum_26
        - verify_bitwise_xor_8_sum_27)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col56, trace_2_col57, trace_2_col58, trace_2_col59],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col52, trace_2_col53, trace_2_col54, trace_2_col55],
        ))
        * verify_bitwise_xor_8_b_sum_28
        * verify_bitwise_xor_8_b_sum_29)
        - verify_bitwise_xor_8_b_sum_28
        - verify_bitwise_xor_8_b_sum_29)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col60, trace_2_col61, trace_2_col62, trace_2_col63],
    )
        - QM31Impl::from_partial_evals(
            [trace_2_col56, trace_2_col57, trace_2_col58, trace_2_col59],
        ))
        * verify_bitwise_xor_8_b_sum_30
        * verify_bitwise_xor_8_b_sum_31)
        - verify_bitwise_xor_8_b_sum_30
        - verify_bitwise_xor_8_b_sum_31)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;

    let constraint_quotient = (((QM31Impl::from_partial_evals(
        [trace_2_col64, trace_2_col65, trace_2_col66, trace_2_col67],
    )
        - QM31Impl::from_partial_evals([trace_2_col60, trace_2_col61, trace_2_col62, trace_2_col63])
        - QM31Impl::from_partial_evals(
            [trace_2_col64_neg1, trace_2_col65_neg1, trace_2_col66_neg1, trace_2_col67_neg1],
        )
        + (claimed_sum * (column_size.inverse().into())))
        * blake_twob_g_sum_32)
        + enabler)
        * domain_vanishing_eval_inv;
    sum = sum * random_coeff + constraint_quotient;
}
#[cfg(and(test, feature: "qm31_opcode"))]
mod tests {
    use core::array::ArrayImpl;
    use core::num::traits::Zero;
    #[allow(unused_imports)]
    use stwo_cairo_air::preprocessed_columns::{NUM_PREPROCESSED_COLUMNS, seq_column_idx};
    #[allow(unused_imports)]
    use stwo_constraint_framework::{
        LookupElements, PreprocessedMaskValues, PreprocessedMaskValuesTrait,
    };
    use stwo_verifier_core::circle::CirclePoint;
    use stwo_verifier_core::fields::qm31::{QM31, QM31Impl, QM31Trait, qm31_const};
    use crate::cairo_component::*;
    use crate::components::sample_evaluations::*;
    #[allow(unused_imports)]
    use crate::test_utils::{make_interaction_trace, make_lookup_elements, preprocessed_mask_add};
    use crate::utils::*;
    use super::{Claim, Component, InteractionClaim};

    #[test]
    fn test_evaluation_result() {
        let component = Component {
            claim: Claim { log_size: 15 },
            interaction_claim: InteractionClaim {
                claimed_sum: qm31_const::<1398335417, 314974026, 1722107152, 821933968>(),
            },
            blake_twob_g_lookup_elements: make_lookup_elements(
                qm31_const::<270285090, 468779701, 75498520, 315752623>(),
                qm31_const::<1977981595, 336426386, 1506980611, 1020870654>(),
            ),
            verify_bitwise_xor_8_lookup_elements: make_lookup_elements(
                qm31_const::<390097169, 1715941348, 958959293, 1227669969>(),
                qm31_const::<105167513, 476596518, 1027059816, 1879697407>(),
            ),
            verify_bitwise_xor_8_b_lookup_elements: make_lookup_elements(
                qm31_const::<281609569, 2020003995, 58077116, 764105642>(),
                qm31_const::<797062783, 1701269078, 1114861254, 2119266818>(),
            ),
        };
        let mut sum: QM31 = Zero::zero();
        let point = CirclePoint {
            x: qm31_const::<461666434, 38651694, 1083586041, 510305943>(),
            y: qm31_const::<817798294, 862569777, 2091320744, 1178484122>(),
        };

        let mut preprocessed_trace = PreprocessedMaskValues { values: Default::default() };

        let mut trace_columns = [
            [qm31_const::<1659099300, 905558730, 651199673, 1375009625>()].span(),
            [qm31_const::<1591990121, 771341002, 584090809, 1375009625>()].span(),
            [qm31_const::<1793317658, 1173994186, 785417401, 1375009625>()].span(),
            [qm31_const::<1726208479, 1039776458, 718308537, 1375009625>()].span(),
            [qm31_const::<1390662584, 368687818, 382764217, 1375009625>()].span(),
            [qm31_const::<1323553405, 234470090, 315655353, 1375009625>()].span(),
            [qm31_const::<1524880942, 637123274, 516981945, 1375009625>()].span(),
            [qm31_const::<1457771763, 502905546, 449873081, 1375009625>()].span(),
            [qm31_const::<48489085, 1979300555, 1188070585, 1375009625>()].span(),
            [qm31_const::<2128863553, 1845082826, 1120961721, 1375009625>()].span(),
            [qm31_const::<1852335767, 645078115, 2059236183, 343880121>()].span(),
            [qm31_const::<1919444946, 779295843, 2126345047, 343880121>()].span(),
            [qm31_const::<1986554125, 913513571, 45970264, 343880122>()].span(),
            [qm31_const::<2053663304, 1047731299, 113079128, 343880122>()].span(),
            [qm31_const::<1583899051, 108207203, 1790800727, 343880121>()].span(),
            [qm31_const::<1651008230, 242424931, 1857909591, 343880121>()].span(),
            [qm31_const::<1718117409, 376642659, 1925018455, 343880121>()].span(),
            [qm31_const::<1785226588, 510860387, 1992127319, 343880121>()].span(),
            [qm31_const::<1315462335, 1718819938, 1522365270, 343880121>()].span(),
            [qm31_const::<1382571514, 1853037666, 1589474134, 343880121>()].span(),
            [qm31_const::<1986820986, 913513739, 45970432, 343880178>()].span(),
            [qm31_const::<1919711807, 779296011, 2126345215, 343880177>()].span(),
            [qm31_const::<2121039344, 1181949195, 180188160, 343880178>()].span(),
            [qm31_const::<2053930165, 1047731467, 113079296, 343880178>()].span(),
            [qm31_const::<1718384270, 376642827, 1925018623, 343880177>()].span(),
            [qm31_const::<1651275091, 242425099, 1857909759, 343880177>()].span(),
            [qm31_const::<1852602628, 645078283, 2059236351, 343880177>()].span(),
            [qm31_const::<1785493449, 510860555, 1992127487, 343880177>()].span(),
            [qm31_const::<1449947554, 1987255562, 1656583166, 343880177>()].span(),
            [qm31_const::<1382838375, 1853037834, 1589474302, 343880177>()].span(),
            [qm31_const::<510356977, 108207322, 717059022, 343880161>()].span(),
            [qm31_const::<577466156, 242425050, 784167886, 343880161>()].span(),
            [qm31_const::<376138619, 1987255513, 582841293, 343880161>()].span(),
            [qm31_const::<443247798, 2121473241, 649950157, 343880161>()].span(),
            [qm31_const::<778793693, 645078234, 985494478, 343880161>()].span(),
            [qm31_const::<845902872, 779295962, 1052603342, 343880161>()].span(),
            [qm31_const::<644575335, 376642778, 851276750, 343880161>()].span(),
            [qm31_const::<711684514, 510860506, 918385614, 343880161>()].span(),
            [qm31_const::<1047230409, 1181949146, 1253929934, 343880161>()].span(),
            [qm31_const::<1114339588, 1316166874, 1321038798, 343880161>()].span(),
            [qm31_const::<1717810224, 376642479, 1925018275, 343880061>()].span(),
            [qm31_const::<1650701045, 242424751, 1857909411, 343880061>()].span(),
            [qm31_const::<1583591866, 108207023, 1790800547, 343880061>()].span(),
            [qm31_const::<1516482687, 2121472942, 1723691682, 343880061>()].span(),
            [qm31_const::<1986246940, 913513391, 45970084, 343880062>()].span(),
            [qm31_const::<1919137761, 779295663, 2126344867, 343880061>()].span(),
            [qm31_const::<1852028582, 645077935, 2059236003, 343880061>()].span(),
            [qm31_const::<1784919403, 510860207, 1992127139, 343880061>()].span(),
            [qm31_const::<1180936792, 1450384302, 1388147362, 343880061>()].span(),
            [qm31_const::<1113827613, 1316166574, 1321038498, 343880061>()].span(),
            [qm31_const::<241305891, 1718819697, 448623205, 343880041>()].span(),
            [qm31_const::<308415070, 1853037425, 515732069, 343880041>()].span(),
            [qm31_const::<375524249, 1987255153, 582840933, 343880041>()].span(),
            [qm31_const::<442633428, 2121472881, 649949797, 343880041>()].span(),
            [qm31_const::<509742607, 108206962, 717058662, 343880041>()].span(),
            [qm31_const::<576851786, 242424690, 784167526, 343880041>()].span(),
            [qm31_const::<643960965, 376642418, 851276390, 343880041>()].span(),
            [qm31_const::<711070144, 510860146, 918385254, 343880041>()].span(),
            [qm31_const::<778179323, 645077874, 985494118, 343880041>()].span(),
            [qm31_const::<845288502, 779295602, 1052602982, 343880041>()].span(),
            [qm31_const::<375831434, 1987255333, 582841113, 343880101>()].span(),
            [qm31_const::<308722255, 1853037605, 515732249, 343880101>()].span(),
            [qm31_const::<510049792, 108207142, 717058842, 343880101>()].span(),
            [qm31_const::<442940613, 2121473061, 649949977, 343880101>()].span(),
            [qm31_const::<644268150, 376642598, 851276570, 343880101>()].span(),
            [qm31_const::<577158971, 242424870, 784167706, 343880101>()].span(),
            [qm31_const::<778486508, 645078054, 985494298, 343880101>()].span(),
            [qm31_const::<711377329, 510860326, 918385434, 343880101>()].span(),
            [qm31_const::<912704866, 913513510, 1119712026, 343880101>()].span(),
            [qm31_const::<845595687, 779295782, 1052603162, 343880101>()].span(),
            [qm31_const::<1046820829, 1181948906, 1253929694, 343880081>()].span(),
            [qm31_const::<1113930008, 1316166634, 1321038558, 343880081>()].span(),
            [qm31_const::<912602471, 913513450, 1119711966, 343880081>()].span(),
            [qm31_const::<979711650, 1047731178, 1186820830, 343880081>()].span(),
            [qm31_const::<778384113, 645077994, 985494238, 343880081>()].span(),
            [qm31_const::<845493292, 779295722, 1052603102, 343880081>()].span(),
            [qm31_const::<644165755, 376642538, 851276510, 343880081>()].span(),
            [qm31_const::<711274934, 510860266, 918385374, 343880081>()].span(),
            [qm31_const::<1583694261, 108207083, 1790800607, 343880081>()].span(),
            [qm31_const::<1650803440, 242424811, 1857909471, 343880081>()].span(),
            [qm31_const::<108388425, 1450385012, 314406248, 343880298>()].span(),
            [qm31_const::<41279246, 1316167284, 247297384, 343880298>()].span(),
            [qm31_const::<2121653714, 1181949555, 180188520, 343880298>()].span(),
            [qm31_const::<2054544535, 1047731827, 113079656, 343880298>()].span(),
            [qm31_const::<1987435356, 913514099, 45970792, 343880298>()].span(),
            [qm31_const::<1920326177, 779296371, 2126345575, 343880297>()].span(),
            [qm31_const::<1853216998, 645078643, 2059236711, 343880297>()].span(),
            [qm31_const::<1786107819, 510860915, 1992127847, 343880297>()].span(),
            [qm31_const::<1718998640, 376643187, 1925018983, 343880297>()].span(),
            [qm31_const::<1651889461, 242425459, 1857910119, 343880297>()].span(),
            [qm31_const::<779367739, 645078582, 985494826, 343880277>()].span(),
            [qm31_const::<846476918, 779296310, 1052603690, 343880277>()].span(),
            [qm31_const::<913586097, 913514038, 1119712554, 343880277>()].span(),
            [qm31_const::<980695276, 1047731766, 1186821418, 343880277>()].span(),
            [qm31_const::<510931023, 108207670, 717059370, 343880277>()].span(),
            [qm31_const::<578040202, 242425398, 784168234, 343880277>()].span(),
            [qm31_const::<645149381, 376643126, 851277098, 343880277>()].span(),
            [qm31_const::<712258560, 510860854, 918385962, 343880277>()].span(),
            [qm31_const::<1316241171, 1718820406, 1522365738, 343880277>()].span(),
            [qm31_const::<1383350350, 1853038134, 1589474602, 343880277>()].span(),
            [qm31_const::<1340598866, 536394231, 1198633759, 502514173>()].span(),
            [qm31_const::<1407708045, 670611959, 1265742623, 502514173>()].span(),
            [qm31_const::<1474817224, 804829687, 1332851487, 502514173>()].span(),
            [qm31_const::<1541926403, 939047415, 1399960351, 502514173>()].span(),
            [qm31_const::<1072162150, 2147006966, 930198302, 502514173>()].span(),
            [qm31_const::<1139271329, 133741047, 997307167, 502514173>()].span(),
            [qm31_const::<1206380508, 267958775, 1064416031, 502514173>()].span(),
            [qm31_const::<1273489687, 402176503, 1131524895, 502514173>()].span(),
            [qm31_const::<179325277, 825275894, 97341591, 1357105975>()].span(),
        ]
            .span();
        let interaction_values = array![
            qm31_const::<1005168032, 79980996, 1847888101, 1941984119>(),
            qm31_const::<1072277211, 214198724, 1914996965, 1941984119>(),
            qm31_const::<1139386390, 348416452, 1982105829, 1941984119>(),
            qm31_const::<1206495569, 482634180, 2049214693, 1941984119>(),
            qm31_const::<736731316, 1690593731, 1579452644, 1941984119>(),
            qm31_const::<803840495, 1824811459, 1646561508, 1941984119>(),
            qm31_const::<870949674, 1959029187, 1713670372, 1941984119>(),
            qm31_const::<938058853, 2093246915, 1780779236, 1941984119>(),
            qm31_const::<1542041464, 1153722820, 237275366, 1941984120>(),
            qm31_const::<1609150643, 1287940548, 304384230, 1941984120>(),
            qm31_const::<1577898798, 106101108, 1738096752, 1261630210>(),
            qm31_const::<1510789619, 2119367027, 1670987887, 1261630210>(),
            qm31_const::<1443680440, 1985149299, 1603879023, 1261630210>(),
            qm31_const::<1376571261, 1850931571, 1536770159, 1261630210>(),
            qm31_const::<1309462082, 1716713843, 1469661295, 1261630210>(),
            qm31_const::<1242352903, 1582496115, 1402552431, 1261630210>(),
            qm31_const::<1175243724, 1448278387, 1335443567, 1261630210>(),
        ];
        let mut interaction_columns = make_interaction_trace(
            interaction_values, qm31_const::<1115374022, 1127856551, 489657863, 643630026>(),
        );
        component
            .evaluate_constraints_at_point(
                ref sum,
                ref preprocessed_trace,
                ref trace_columns,
                ref interaction_columns,
                qm31_const::<474642921, 876336632, 1911695779, 974600512>(),
                point,
            );
        preprocessed_trace.validate_usage();
        assert_eq!(sum, QM31Trait::from_fixed_array(BLAKE_TWOB_G_SAMPLE_EVAL_RESULT))
    }
}
