// This file was created by the AIR team.

#![allow(unused_parens)]
use cairo_air::components::blake_2_b_g::{Claim, InteractionClaim, N_TRACE_COLUMNS};

use crate::witness::components::{verify_bitwise_xor_8, verify_bitwise_xor_8_b};
use crate::witness::prelude::*;

pub type PackedInputType = [PackedUInt64; 6];

#[derive(Default)]
pub struct ClaimGenerator {
    pub packed_inputs: Vec<PackedInputType>,
}

impl ClaimGenerator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.packed_inputs.is_empty()
    }

    pub fn write_trace(
        mut self,
        tree_builder: &mut impl TreeBuilder<SimdBackend>,
        verify_bitwise_xor_8_state: &verify_bitwise_xor_8::ClaimGenerator,
        verify_bitwise_xor_8_b_state: &verify_bitwise_xor_8_b::ClaimGenerator,
    ) -> (Claim, InteractionClaimGenerator) {
        assert!(!self.packed_inputs.is_empty());
        let n_vec_rows = self.packed_inputs.len();
        let n_rows = n_vec_rows * N_LANES;
        let packed_size = n_vec_rows.next_power_of_two();
        let log_size = packed_size.ilog2() + LOG_N_LANES;
        self.packed_inputs
            .resize(packed_size, *self.packed_inputs.first().unwrap());

        let (trace, lookup_data, sub_component_inputs) = write_trace_simd(
            self.packed_inputs,
            n_rows,
            verify_bitwise_xor_8_state,
            verify_bitwise_xor_8_b_state,
        );
        sub_component_inputs
            .verify_bitwise_xor_8
            .iter()
            .for_each(|inputs| {
                verify_bitwise_xor_8_state.add_packed_inputs(inputs);
            });
        sub_component_inputs
            .verify_bitwise_xor_8_b
            .iter()
            .for_each(|inputs| {
                verify_bitwise_xor_8_b_state.add_packed_inputs(inputs);
            });
        tree_builder.extend_evals(trace.to_evals());

        (
            Claim { log_size },
            InteractionClaimGenerator {
                n_rows,
                log_size,
                lookup_data,
            },
        )
    }

    pub fn add_packed_inputs(&mut self, inputs: &[PackedInputType]) {
        self.packed_inputs.extend(inputs);
    }
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct SubComponentInputs {
    verify_bitwise_xor_8: [Vec<verify_bitwise_xor_8::PackedInputType>; 16],
    verify_bitwise_xor_8_b: [Vec<verify_bitwise_xor_8_b::PackedInputType>; 16],
}

#[allow(clippy::useless_conversion)]
#[allow(unused_variables)]
#[allow(clippy::double_parens)]
#[allow(non_snake_case)]
fn write_trace_simd(
    inputs: Vec<PackedInputType>,
    n_rows: usize,
    verify_bitwise_xor_8_state: &verify_bitwise_xor_8::ClaimGenerator,
    verify_bitwise_xor_8_b_state: &verify_bitwise_xor_8_b::ClaimGenerator,
) -> (
    ComponentTrace<N_TRACE_COLUMNS>,
    LookupData,
    SubComponentInputs,
) {
    let log_n_packed_rows = inputs.len().ilog2();
    let log_size = log_n_packed_rows + LOG_N_LANES;
    let (mut trace, mut lookup_data, mut sub_component_inputs) = unsafe {
        (
            ComponentTrace::<N_TRACE_COLUMNS>::uninitialized(log_size),
            LookupData::uninitialized(log_n_packed_rows),
            SubComponentInputs::uninitialized(log_n_packed_rows),
        )
    };

    let M31_2 = PackedM31::broadcast(M31::from(2));
    let M31_256 = PackedM31::broadcast(M31::from(256));
    let M31_32768 = PackedM31::broadcast(M31::from(32768));
    let UInt16_15 = PackedUInt16::broadcast(UInt16::from(15));
    let UInt16_8 = PackedUInt16::broadcast(UInt16::from(8));
    let UInt64_0 = PackedUInt64::broadcast(UInt64::from(0));
    let enabler_col = Enabler::new(n_rows);

    (
        trace.par_iter_mut(),
        lookup_data.par_iter_mut(),
        sub_component_inputs.par_iter_mut(),
        inputs.into_par_iter(),
    )
        .into_par_iter()
        .enumerate()
        .for_each(
            |(row_index, (row, lookup_data, sub_component_inputs, blake_2_b_g_input))| {
                let input_limb_0_col0 = blake_2_b_g_input[0].low().low().as_m31();
                *row[0] = input_limb_0_col0;
                let input_limb_1_col1 = blake_2_b_g_input[0].low().high().as_m31();
                *row[1] = input_limb_1_col1;
                let input_limb_2_col2 = blake_2_b_g_input[0].high().low().as_m31();
                *row[2] = input_limb_2_col2;
                let input_limb_3_col3 = blake_2_b_g_input[0].high().high().as_m31();
                *row[3] = input_limb_3_col3;
                let input_limb_4_col4 = blake_2_b_g_input[1].low().low().as_m31();
                *row[4] = input_limb_4_col4;
                let input_limb_5_col5 = blake_2_b_g_input[1].low().high().as_m31();
                *row[5] = input_limb_5_col5;
                let input_limb_6_col6 = blake_2_b_g_input[1].high().low().as_m31();
                *row[6] = input_limb_6_col6;
                let input_limb_7_col7 = blake_2_b_g_input[1].high().high().as_m31();
                *row[7] = input_limb_7_col7;
                let input_limb_8_col8 = blake_2_b_g_input[2].low().low().as_m31();
                *row[8] = input_limb_8_col8;
                let input_limb_9_col9 = blake_2_b_g_input[2].low().high().as_m31();
                *row[9] = input_limb_9_col9;
                let input_limb_10_col10 = blake_2_b_g_input[2].high().low().as_m31();
                *row[10] = input_limb_10_col10;
                let input_limb_11_col11 = blake_2_b_g_input[2].high().high().as_m31();
                *row[11] = input_limb_11_col11;
                let input_limb_12_col12 = blake_2_b_g_input[3].low().low().as_m31();
                *row[12] = input_limb_12_col12;
                let input_limb_13_col13 = blake_2_b_g_input[3].low().high().as_m31();
                *row[13] = input_limb_13_col13;
                let input_limb_14_col14 = blake_2_b_g_input[3].high().low().as_m31();
                *row[14] = input_limb_14_col14;
                let input_limb_15_col15 = blake_2_b_g_input[3].high().high().as_m31();
                *row[15] = input_limb_15_col15;
                let input_limb_16_col16 = blake_2_b_g_input[4].low().low().as_m31();
                *row[16] = input_limb_16_col16;
                let input_limb_17_col17 = blake_2_b_g_input[4].low().high().as_m31();
                *row[17] = input_limb_17_col17;
                let input_limb_18_col18 = blake_2_b_g_input[4].high().low().as_m31();
                *row[18] = input_limb_18_col18;
                let input_limb_19_col19 = blake_2_b_g_input[4].high().high().as_m31();
                *row[19] = input_limb_19_col19;
                let input_limb_20_col20 = blake_2_b_g_input[5].low().low().as_m31();
                *row[20] = input_limb_20_col20;
                let input_limb_21_col21 = blake_2_b_g_input[5].low().high().as_m31();
                *row[21] = input_limb_21_col21;
                let input_limb_22_col22 = blake_2_b_g_input[5].high().low().as_m31();
                *row[22] = input_limb_22_col22;
                let input_limb_23_col23 = blake_2_b_g_input[5].high().high().as_m31();
                *row[23] = input_limb_23_col23;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_0 =
                    (((blake_2_b_g_input[0]) + (blake_2_b_g_input[1])) + (blake_2_b_g_input[4]));
                let triple_sum64_res_limb_0_col24 =
                    triple_sum64_res_tmp_fe2d5_0.low().low().as_m31();
                *row[24] = triple_sum64_res_limb_0_col24;
                let triple_sum64_res_limb_1_col25 =
                    triple_sum64_res_tmp_fe2d5_0.low().high().as_m31();
                *row[25] = triple_sum64_res_limb_1_col25;
                let triple_sum64_res_limb_2_col26 =
                    triple_sum64_res_tmp_fe2d5_0.high().low().as_m31();
                *row[26] = triple_sum64_res_limb_2_col26;
                let triple_sum64_res_limb_3_col27 =
                    triple_sum64_res_tmp_fe2d5_0.high().high().as_m31();
                *row[27] = triple_sum64_res_limb_3_col27;
                let triple_sum_64_output_tmp_fe2d5_5 = triple_sum64_res_tmp_fe2d5_0;

                // Xor Rot 64 R 32.

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_6 =
                    ((triple_sum_64_output_tmp_fe2d5_5.low().low()) >> (UInt16_8));
                let ms_8_bits_col28 = ms_8_bits_tmp_fe2d5_6.as_m31();
                *row[28] = ms_8_bits_col28;
                let split_16_low_part_size_8_output_tmp_fe2d5_7 = [
                    ((triple_sum64_res_limb_0_col24) - ((ms_8_bits_col28) * (M31_256))),
                    ms_8_bits_col28,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_8 =
                    ((triple_sum_64_output_tmp_fe2d5_5.low().high()) >> (UInt16_8));
                let ms_8_bits_col29 = ms_8_bits_tmp_fe2d5_8.as_m31();
                *row[29] = ms_8_bits_col29;
                let split_16_low_part_size_8_output_tmp_fe2d5_9 = [
                    ((triple_sum64_res_limb_1_col25) - ((ms_8_bits_col29) * (M31_256))),
                    ms_8_bits_col29,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_10 =
                    ((triple_sum_64_output_tmp_fe2d5_5.high().low()) >> (UInt16_8));
                let ms_8_bits_col30 = ms_8_bits_tmp_fe2d5_10.as_m31();
                *row[30] = ms_8_bits_col30;
                let split_16_low_part_size_8_output_tmp_fe2d5_11 = [
                    ((triple_sum64_res_limb_2_col26) - ((ms_8_bits_col30) * (M31_256))),
                    ms_8_bits_col30,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_12 =
                    ((triple_sum_64_output_tmp_fe2d5_5.high().high()) >> (UInt16_8));
                let ms_8_bits_col31 = ms_8_bits_tmp_fe2d5_12.as_m31();
                *row[31] = ms_8_bits_col31;
                let split_16_low_part_size_8_output_tmp_fe2d5_13 = [
                    ((triple_sum64_res_limb_3_col27) - ((ms_8_bits_col31) * (M31_256))),
                    ms_8_bits_col31,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_14 = ((blake_2_b_g_input[3].low().low()) >> (UInt16_8));
                let ms_8_bits_col32 = ms_8_bits_tmp_fe2d5_14.as_m31();
                *row[32] = ms_8_bits_col32;
                let split_16_low_part_size_8_output_tmp_fe2d5_15 = [
                    ((input_limb_12_col12) - ((ms_8_bits_col32) * (M31_256))),
                    ms_8_bits_col32,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_16 = ((blake_2_b_g_input[3].low().high()) >> (UInt16_8));
                let ms_8_bits_col33 = ms_8_bits_tmp_fe2d5_16.as_m31();
                *row[33] = ms_8_bits_col33;
                let split_16_low_part_size_8_output_tmp_fe2d5_17 = [
                    ((input_limb_13_col13) - ((ms_8_bits_col33) * (M31_256))),
                    ms_8_bits_col33,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_18 = ((blake_2_b_g_input[3].high().low()) >> (UInt16_8));
                let ms_8_bits_col34 = ms_8_bits_tmp_fe2d5_18.as_m31();
                *row[34] = ms_8_bits_col34;
                let split_16_low_part_size_8_output_tmp_fe2d5_19 = [
                    ((input_limb_14_col14) - ((ms_8_bits_col34) * (M31_256))),
                    ms_8_bits_col34,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_20 = ((blake_2_b_g_input[3].high().high()) >> (UInt16_8));
                let ms_8_bits_col35 = ms_8_bits_tmp_fe2d5_20.as_m31();
                *row[35] = ms_8_bits_col35;
                let split_16_low_part_size_8_output_tmp_fe2d5_21 = [
                    ((input_limb_15_col15) - ((ms_8_bits_col35) * (M31_256))),
                    ms_8_bits_col35,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_22 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_7[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_15[0],
                        )));
                let xor_col36 = xor_tmp_fe2d5_22.as_m31();
                *row[36] = xor_col36;
                *sub_component_inputs.verify_bitwise_xor_8[0] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_7[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_15[0],
                    xor_col36,
                ];
                *lookup_data.verify_bitwise_xor_8_0 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_7[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_15[0],
                    xor_col36,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_24 = ((PackedUInt16::from_m31(ms_8_bits_col28))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col32)));
                let xor_col37 = xor_tmp_fe2d5_24.as_m31();
                *row[37] = xor_col37;
                *sub_component_inputs.verify_bitwise_xor_8[1] =
                    [ms_8_bits_col28, ms_8_bits_col32, xor_col37];
                *lookup_data.verify_bitwise_xor_8_1 = [ms_8_bits_col28, ms_8_bits_col32, xor_col37];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_26 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_9[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_17[0],
                        )));
                let xor_col38 = xor_tmp_fe2d5_26.as_m31();
                *row[38] = xor_col38;
                *sub_component_inputs.verify_bitwise_xor_8[2] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_9[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_17[0],
                    xor_col38,
                ];
                *lookup_data.verify_bitwise_xor_8_2 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_9[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_17[0],
                    xor_col38,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_28 = ((PackedUInt16::from_m31(ms_8_bits_col29))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col33)));
                let xor_col39 = xor_tmp_fe2d5_28.as_m31();
                *row[39] = xor_col39;
                *sub_component_inputs.verify_bitwise_xor_8[3] =
                    [ms_8_bits_col29, ms_8_bits_col33, xor_col39];
                *lookup_data.verify_bitwise_xor_8_3 = [ms_8_bits_col29, ms_8_bits_col33, xor_col39];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_30 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_11[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_19[0],
                        )));
                let xor_col40 = xor_tmp_fe2d5_30.as_m31();
                *row[40] = xor_col40;
                *sub_component_inputs.verify_bitwise_xor_8_b[0] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_11[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_19[0],
                    xor_col40,
                ];
                *lookup_data.verify_bitwise_xor_8_b_0 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_11[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_19[0],
                    xor_col40,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_32 = ((PackedUInt16::from_m31(ms_8_bits_col30))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col34)));
                let xor_col41 = xor_tmp_fe2d5_32.as_m31();
                *row[41] = xor_col41;
                *sub_component_inputs.verify_bitwise_xor_8_b[1] =
                    [ms_8_bits_col30, ms_8_bits_col34, xor_col41];
                *lookup_data.verify_bitwise_xor_8_b_1 =
                    [ms_8_bits_col30, ms_8_bits_col34, xor_col41];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_34 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_13[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_21[0],
                        )));
                let xor_col42 = xor_tmp_fe2d5_34.as_m31();
                *row[42] = xor_col42;
                *sub_component_inputs.verify_bitwise_xor_8_b[2] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_13[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_21[0],
                    xor_col42,
                ];
                *lookup_data.verify_bitwise_xor_8_b_2 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_13[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_21[0],
                    xor_col42,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_36 = ((PackedUInt16::from_m31(ms_8_bits_col31))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col35)));
                let xor_col43 = xor_tmp_fe2d5_36.as_m31();
                *row[43] = xor_col43;
                *sub_component_inputs.verify_bitwise_xor_8_b[3] =
                    [ms_8_bits_col31, ms_8_bits_col35, xor_col43];
                *lookup_data.verify_bitwise_xor_8_b_3 =
                    [ms_8_bits_col31, ms_8_bits_col35, xor_col43];

                let xor_rot_32_output_low_tmp_fe2d5_38 = PackedUInt32::from_limbs([
                    ((xor_col40) + ((xor_col41) * (M31_256))),
                    ((xor_col42) + ((xor_col43) * (M31_256))),
                ]);
                let xor_rot_32_output_high_tmp_fe2d5_39 = PackedUInt32::from_limbs([
                    ((xor_col36) + ((xor_col37) * (M31_256))),
                    ((xor_col38) + ((xor_col39) * (M31_256))),
                ]);
                let xor_rot_32_output_tmp_fe2d5_40 = PackedUInt64::from_limbs([
                    xor_rot_32_output_low_tmp_fe2d5_38.low().as_m31(),
                    xor_rot_32_output_low_tmp_fe2d5_38.high().as_m31(),
                    xor_rot_32_output_high_tmp_fe2d5_39.low().as_m31(),
                    xor_rot_32_output_high_tmp_fe2d5_39.high().as_m31(),
                ]);
                let xor_rot_64_r_32_output_tmp_fe2d5_41 = xor_rot_32_output_tmp_fe2d5_40;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_42 =
                    (((blake_2_b_g_input[2]) + (xor_rot_64_r_32_output_tmp_fe2d5_41)) + (UInt64_0));
                let triple_sum64_res_limb_0_col44 =
                    triple_sum64_res_tmp_fe2d5_42.low().low().as_m31();
                *row[44] = triple_sum64_res_limb_0_col44;
                let triple_sum64_res_limb_1_col45 =
                    triple_sum64_res_tmp_fe2d5_42.low().high().as_m31();
                *row[45] = triple_sum64_res_limb_1_col45;
                let triple_sum64_res_limb_2_col46 =
                    triple_sum64_res_tmp_fe2d5_42.high().low().as_m31();
                *row[46] = triple_sum64_res_limb_2_col46;
                let triple_sum64_res_limb_3_col47 =
                    triple_sum64_res_tmp_fe2d5_42.high().high().as_m31();
                *row[47] = triple_sum64_res_limb_3_col47;
                let triple_sum_64_output_tmp_fe2d5_47 = triple_sum64_res_tmp_fe2d5_42;

                // Xor Rot 64 R 24.

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_48 = ((blake_2_b_g_input[1].low().low()) >> (UInt16_8));
                let ms_8_bits_col48 = ms_8_bits_tmp_fe2d5_48.as_m31();
                *row[48] = ms_8_bits_col48;
                let split_16_low_part_size_8_output_tmp_fe2d5_49 = [
                    ((input_limb_4_col4) - ((ms_8_bits_col48) * (M31_256))),
                    ms_8_bits_col48,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_50 = ((blake_2_b_g_input[1].low().high()) >> (UInt16_8));
                let ms_8_bits_col49 = ms_8_bits_tmp_fe2d5_50.as_m31();
                *row[49] = ms_8_bits_col49;
                let split_16_low_part_size_8_output_tmp_fe2d5_51 = [
                    ((input_limb_5_col5) - ((ms_8_bits_col49) * (M31_256))),
                    ms_8_bits_col49,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_52 = ((blake_2_b_g_input[1].high().low()) >> (UInt16_8));
                let ms_8_bits_col50 = ms_8_bits_tmp_fe2d5_52.as_m31();
                *row[50] = ms_8_bits_col50;
                let split_16_low_part_size_8_output_tmp_fe2d5_53 = [
                    ((input_limb_6_col6) - ((ms_8_bits_col50) * (M31_256))),
                    ms_8_bits_col50,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_54 = ((blake_2_b_g_input[1].high().high()) >> (UInt16_8));
                let ms_8_bits_col51 = ms_8_bits_tmp_fe2d5_54.as_m31();
                *row[51] = ms_8_bits_col51;
                let split_16_low_part_size_8_output_tmp_fe2d5_55 = [
                    ((input_limb_7_col7) - ((ms_8_bits_col51) * (M31_256))),
                    ms_8_bits_col51,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_56 =
                    ((triple_sum_64_output_tmp_fe2d5_47.low().low()) >> (UInt16_8));
                let ms_8_bits_col52 = ms_8_bits_tmp_fe2d5_56.as_m31();
                *row[52] = ms_8_bits_col52;
                let split_16_low_part_size_8_output_tmp_fe2d5_57 = [
                    ((triple_sum64_res_limb_0_col44) - ((ms_8_bits_col52) * (M31_256))),
                    ms_8_bits_col52,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_58 =
                    ((triple_sum_64_output_tmp_fe2d5_47.low().high()) >> (UInt16_8));
                let ms_8_bits_col53 = ms_8_bits_tmp_fe2d5_58.as_m31();
                *row[53] = ms_8_bits_col53;
                let split_16_low_part_size_8_output_tmp_fe2d5_59 = [
                    ((triple_sum64_res_limb_1_col45) - ((ms_8_bits_col53) * (M31_256))),
                    ms_8_bits_col53,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_60 =
                    ((triple_sum_64_output_tmp_fe2d5_47.high().low()) >> (UInt16_8));
                let ms_8_bits_col54 = ms_8_bits_tmp_fe2d5_60.as_m31();
                *row[54] = ms_8_bits_col54;
                let split_16_low_part_size_8_output_tmp_fe2d5_61 = [
                    ((triple_sum64_res_limb_2_col46) - ((ms_8_bits_col54) * (M31_256))),
                    ms_8_bits_col54,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_62 =
                    ((triple_sum_64_output_tmp_fe2d5_47.high().high()) >> (UInt16_8));
                let ms_8_bits_col55 = ms_8_bits_tmp_fe2d5_62.as_m31();
                *row[55] = ms_8_bits_col55;
                let split_16_low_part_size_8_output_tmp_fe2d5_63 = [
                    ((triple_sum64_res_limb_3_col47) - ((ms_8_bits_col55) * (M31_256))),
                    ms_8_bits_col55,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_64 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_49[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_57[0],
                        )));
                let xor_col56 = xor_tmp_fe2d5_64.as_m31();
                *row[56] = xor_col56;
                *sub_component_inputs.verify_bitwise_xor_8[4] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_49[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_57[0],
                    xor_col56,
                ];
                *lookup_data.verify_bitwise_xor_8_4 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_49[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_57[0],
                    xor_col56,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_66 = ((PackedUInt16::from_m31(ms_8_bits_col48))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col52)));
                let xor_col57 = xor_tmp_fe2d5_66.as_m31();
                *row[57] = xor_col57;
                *sub_component_inputs.verify_bitwise_xor_8[5] =
                    [ms_8_bits_col48, ms_8_bits_col52, xor_col57];
                *lookup_data.verify_bitwise_xor_8_5 = [ms_8_bits_col48, ms_8_bits_col52, xor_col57];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_68 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_51[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_59[0],
                        )));
                let xor_col58 = xor_tmp_fe2d5_68.as_m31();
                *row[58] = xor_col58;
                *sub_component_inputs.verify_bitwise_xor_8[6] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_51[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_59[0],
                    xor_col58,
                ];
                *lookup_data.verify_bitwise_xor_8_6 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_51[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_59[0],
                    xor_col58,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_70 = ((PackedUInt16::from_m31(ms_8_bits_col49))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col53)));
                let xor_col59 = xor_tmp_fe2d5_70.as_m31();
                *row[59] = xor_col59;
                *sub_component_inputs.verify_bitwise_xor_8[7] =
                    [ms_8_bits_col49, ms_8_bits_col53, xor_col59];
                *lookup_data.verify_bitwise_xor_8_7 = [ms_8_bits_col49, ms_8_bits_col53, xor_col59];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_72 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_53[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_61[0],
                        )));
                let xor_col60 = xor_tmp_fe2d5_72.as_m31();
                *row[60] = xor_col60;
                *sub_component_inputs.verify_bitwise_xor_8_b[4] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_53[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_61[0],
                    xor_col60,
                ];
                *lookup_data.verify_bitwise_xor_8_b_4 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_53[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_61[0],
                    xor_col60,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_74 = ((PackedUInt16::from_m31(ms_8_bits_col50))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col54)));
                let xor_col61 = xor_tmp_fe2d5_74.as_m31();
                *row[61] = xor_col61;
                *sub_component_inputs.verify_bitwise_xor_8_b[5] =
                    [ms_8_bits_col50, ms_8_bits_col54, xor_col61];
                *lookup_data.verify_bitwise_xor_8_b_5 =
                    [ms_8_bits_col50, ms_8_bits_col54, xor_col61];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_76 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_55[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_63[0],
                        )));
                let xor_col62 = xor_tmp_fe2d5_76.as_m31();
                *row[62] = xor_col62;
                *sub_component_inputs.verify_bitwise_xor_8_b[6] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_55[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_63[0],
                    xor_col62,
                ];
                *lookup_data.verify_bitwise_xor_8_b_6 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_55[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_63[0],
                    xor_col62,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_78 = ((PackedUInt16::from_m31(ms_8_bits_col51))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col55)));
                let xor_col63 = xor_tmp_fe2d5_78.as_m31();
                *row[63] = xor_col63;
                *sub_component_inputs.verify_bitwise_xor_8_b[7] =
                    [ms_8_bits_col51, ms_8_bits_col55, xor_col63];
                *lookup_data.verify_bitwise_xor_8_b_7 =
                    [ms_8_bits_col51, ms_8_bits_col55, xor_col63];

                let xor_rot_24_output_low_tmp_fe2d5_80 = PackedUInt32::from_limbs([
                    ((xor_col59) + ((xor_col60) * (M31_256))),
                    ((xor_col61) + ((xor_col62) * (M31_256))),
                ]);
                let xor_rot_24_output_high_tmp_fe2d5_81 = PackedUInt32::from_limbs([
                    ((xor_col63) + ((xor_col56) * (M31_256))),
                    ((xor_col57) + ((xor_col58) * (M31_256))),
                ]);
                let xor_rot_24_output_tmp_fe2d5_82 = PackedUInt64::from_limbs([
                    xor_rot_24_output_low_tmp_fe2d5_80.low().as_m31(),
                    xor_rot_24_output_low_tmp_fe2d5_80.high().as_m31(),
                    xor_rot_24_output_high_tmp_fe2d5_81.low().as_m31(),
                    xor_rot_24_output_high_tmp_fe2d5_81.high().as_m31(),
                ]);
                let xor_rot_64_r_24_output_tmp_fe2d5_83 = xor_rot_24_output_tmp_fe2d5_82;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_84 = (((triple_sum_64_output_tmp_fe2d5_5)
                    + (xor_rot_64_r_24_output_tmp_fe2d5_83))
                    + (blake_2_b_g_input[5]));
                let triple_sum64_res_limb_0_col64 =
                    triple_sum64_res_tmp_fe2d5_84.low().low().as_m31();
                *row[64] = triple_sum64_res_limb_0_col64;
                let triple_sum64_res_limb_1_col65 =
                    triple_sum64_res_tmp_fe2d5_84.low().high().as_m31();
                *row[65] = triple_sum64_res_limb_1_col65;
                let triple_sum64_res_limb_2_col66 =
                    triple_sum64_res_tmp_fe2d5_84.high().low().as_m31();
                *row[66] = triple_sum64_res_limb_2_col66;
                let triple_sum64_res_limb_3_col67 =
                    triple_sum64_res_tmp_fe2d5_84.high().high().as_m31();
                *row[67] = triple_sum64_res_limb_3_col67;
                let triple_sum_64_output_tmp_fe2d5_89 = triple_sum64_res_tmp_fe2d5_84;

                // Xor Rot 64 R 16.

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_90 =
                    ((triple_sum_64_output_tmp_fe2d5_89.low().low()) >> (UInt16_8));
                let ms_8_bits_col68 = ms_8_bits_tmp_fe2d5_90.as_m31();
                *row[68] = ms_8_bits_col68;
                let split_16_low_part_size_8_output_tmp_fe2d5_91 = [
                    ((triple_sum64_res_limb_0_col64) - ((ms_8_bits_col68) * (M31_256))),
                    ms_8_bits_col68,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_92 =
                    ((triple_sum_64_output_tmp_fe2d5_89.low().high()) >> (UInt16_8));
                let ms_8_bits_col69 = ms_8_bits_tmp_fe2d5_92.as_m31();
                *row[69] = ms_8_bits_col69;
                let split_16_low_part_size_8_output_tmp_fe2d5_93 = [
                    ((triple_sum64_res_limb_1_col65) - ((ms_8_bits_col69) * (M31_256))),
                    ms_8_bits_col69,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_94 =
                    ((triple_sum_64_output_tmp_fe2d5_89.high().low()) >> (UInt16_8));
                let ms_8_bits_col70 = ms_8_bits_tmp_fe2d5_94.as_m31();
                *row[70] = ms_8_bits_col70;
                let split_16_low_part_size_8_output_tmp_fe2d5_95 = [
                    ((triple_sum64_res_limb_2_col66) - ((ms_8_bits_col70) * (M31_256))),
                    ms_8_bits_col70,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_96 =
                    ((triple_sum_64_output_tmp_fe2d5_89.high().high()) >> (UInt16_8));
                let ms_8_bits_col71 = ms_8_bits_tmp_fe2d5_96.as_m31();
                *row[71] = ms_8_bits_col71;
                let split_16_low_part_size_8_output_tmp_fe2d5_97 = [
                    ((triple_sum64_res_limb_3_col67) - ((ms_8_bits_col71) * (M31_256))),
                    ms_8_bits_col71,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_98 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_41.low().low()) >> (UInt16_8));
                let ms_8_bits_col72 = ms_8_bits_tmp_fe2d5_98.as_m31();
                *row[72] = ms_8_bits_col72;
                let split_16_low_part_size_8_output_tmp_fe2d5_99 = [
                    ((xor_rot_32_output_low_tmp_fe2d5_38.low().as_m31())
                        - ((ms_8_bits_col72) * (M31_256))),
                    ms_8_bits_col72,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_100 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_41.low().high()) >> (UInt16_8));
                let ms_8_bits_col73 = ms_8_bits_tmp_fe2d5_100.as_m31();
                *row[73] = ms_8_bits_col73;
                let split_16_low_part_size_8_output_tmp_fe2d5_101 = [
                    ((xor_rot_32_output_low_tmp_fe2d5_38.high().as_m31())
                        - ((ms_8_bits_col73) * (M31_256))),
                    ms_8_bits_col73,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_102 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_41.high().low()) >> (UInt16_8));
                let ms_8_bits_col74 = ms_8_bits_tmp_fe2d5_102.as_m31();
                *row[74] = ms_8_bits_col74;
                let split_16_low_part_size_8_output_tmp_fe2d5_103 = [
                    ((xor_rot_32_output_high_tmp_fe2d5_39.low().as_m31())
                        - ((ms_8_bits_col74) * (M31_256))),
                    ms_8_bits_col74,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_104 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_41.high().high()) >> (UInt16_8));
                let ms_8_bits_col75 = ms_8_bits_tmp_fe2d5_104.as_m31();
                *row[75] = ms_8_bits_col75;
                let split_16_low_part_size_8_output_tmp_fe2d5_105 = [
                    ((xor_rot_32_output_high_tmp_fe2d5_39.high().as_m31())
                        - ((ms_8_bits_col75) * (M31_256))),
                    ms_8_bits_col75,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_106 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_91[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_99[0],
                        )));
                let xor_col76 = xor_tmp_fe2d5_106.as_m31();
                *row[76] = xor_col76;
                *sub_component_inputs.verify_bitwise_xor_8[8] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_91[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_99[0],
                    xor_col76,
                ];
                *lookup_data.verify_bitwise_xor_8_8 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_91[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_99[0],
                    xor_col76,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_108 = ((PackedUInt16::from_m31(ms_8_bits_col68))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col72)));
                let xor_col77 = xor_tmp_fe2d5_108.as_m31();
                *row[77] = xor_col77;
                *sub_component_inputs.verify_bitwise_xor_8[9] =
                    [ms_8_bits_col68, ms_8_bits_col72, xor_col77];
                *lookup_data.verify_bitwise_xor_8_9 = [ms_8_bits_col68, ms_8_bits_col72, xor_col77];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_110 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_93[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_101[0],
                        )));
                let xor_col78 = xor_tmp_fe2d5_110.as_m31();
                *row[78] = xor_col78;
                *sub_component_inputs.verify_bitwise_xor_8[10] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_93[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_101[0],
                    xor_col78,
                ];
                *lookup_data.verify_bitwise_xor_8_10 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_93[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_101[0],
                    xor_col78,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_112 = ((PackedUInt16::from_m31(ms_8_bits_col69))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col73)));
                let xor_col79 = xor_tmp_fe2d5_112.as_m31();
                *row[79] = xor_col79;
                *sub_component_inputs.verify_bitwise_xor_8[11] =
                    [ms_8_bits_col69, ms_8_bits_col73, xor_col79];
                *lookup_data.verify_bitwise_xor_8_11 =
                    [ms_8_bits_col69, ms_8_bits_col73, xor_col79];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_114 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_95[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_103[0],
                        )));
                let xor_col80 = xor_tmp_fe2d5_114.as_m31();
                *row[80] = xor_col80;
                *sub_component_inputs.verify_bitwise_xor_8_b[8] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_95[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_103[0],
                    xor_col80,
                ];
                *lookup_data.verify_bitwise_xor_8_b_8 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_95[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_103[0],
                    xor_col80,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_116 = ((PackedUInt16::from_m31(ms_8_bits_col70))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col74)));
                let xor_col81 = xor_tmp_fe2d5_116.as_m31();
                *row[81] = xor_col81;
                *sub_component_inputs.verify_bitwise_xor_8_b[9] =
                    [ms_8_bits_col70, ms_8_bits_col74, xor_col81];
                *lookup_data.verify_bitwise_xor_8_b_9 =
                    [ms_8_bits_col70, ms_8_bits_col74, xor_col81];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_118 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_97[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_105[0],
                        )));
                let xor_col82 = xor_tmp_fe2d5_118.as_m31();
                *row[82] = xor_col82;
                *sub_component_inputs.verify_bitwise_xor_8_b[10] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_97[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_105[0],
                    xor_col82,
                ];
                *lookup_data.verify_bitwise_xor_8_b_10 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_97[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_105[0],
                    xor_col82,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_120 = ((PackedUInt16::from_m31(ms_8_bits_col71))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col75)));
                let xor_col83 = xor_tmp_fe2d5_120.as_m31();
                *row[83] = xor_col83;
                *sub_component_inputs.verify_bitwise_xor_8_b[11] =
                    [ms_8_bits_col71, ms_8_bits_col75, xor_col83];
                *lookup_data.verify_bitwise_xor_8_b_11 =
                    [ms_8_bits_col71, ms_8_bits_col75, xor_col83];

                let xor_rot_16_output_low_tmp_fe2d5_122 = PackedUInt32::from_limbs([
                    ((xor_col78) + ((xor_col79) * (M31_256))),
                    ((xor_col80) + ((xor_col81) * (M31_256))),
                ]);
                let xor_rot_16_output_high_tmp_fe2d5_123 = PackedUInt32::from_limbs([
                    ((xor_col82) + ((xor_col83) * (M31_256))),
                    ((xor_col76) + ((xor_col77) * (M31_256))),
                ]);
                let xor_rot_16_output_tmp_fe2d5_124 = PackedUInt64::from_limbs([
                    xor_rot_16_output_low_tmp_fe2d5_122.low().as_m31(),
                    xor_rot_16_output_low_tmp_fe2d5_122.high().as_m31(),
                    xor_rot_16_output_high_tmp_fe2d5_123.low().as_m31(),
                    xor_rot_16_output_high_tmp_fe2d5_123.high().as_m31(),
                ]);
                let xor_rot_64_r_16_output_tmp_fe2d5_125 = xor_rot_16_output_tmp_fe2d5_124;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_126 = (((triple_sum_64_output_tmp_fe2d5_47)
                    + (xor_rot_64_r_16_output_tmp_fe2d5_125))
                    + (UInt64_0));
                let triple_sum64_res_limb_0_col84 =
                    triple_sum64_res_tmp_fe2d5_126.low().low().as_m31();
                *row[84] = triple_sum64_res_limb_0_col84;
                let triple_sum64_res_limb_1_col85 =
                    triple_sum64_res_tmp_fe2d5_126.low().high().as_m31();
                *row[85] = triple_sum64_res_limb_1_col85;
                let triple_sum64_res_limb_2_col86 =
                    triple_sum64_res_tmp_fe2d5_126.high().low().as_m31();
                *row[86] = triple_sum64_res_limb_2_col86;
                let triple_sum64_res_limb_3_col87 =
                    triple_sum64_res_tmp_fe2d5_126.high().high().as_m31();
                *row[87] = triple_sum64_res_limb_3_col87;
                let triple_sum_64_output_tmp_fe2d5_131 = triple_sum64_res_tmp_fe2d5_126;

                // Xor Rot 64 R 63.

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_132 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_83.low().low()) >> (UInt16_8));
                let ms_8_bits_col88 = ms_8_bits_tmp_fe2d5_132.as_m31();
                *row[88] = ms_8_bits_col88;
                let split_16_low_part_size_8_output_tmp_fe2d5_133 = [
                    ((xor_rot_24_output_low_tmp_fe2d5_80.low().as_m31())
                        - ((ms_8_bits_col88) * (M31_256))),
                    ms_8_bits_col88,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_134 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_83.low().high()) >> (UInt16_8));
                let ms_8_bits_col89 = ms_8_bits_tmp_fe2d5_134.as_m31();
                *row[89] = ms_8_bits_col89;
                let split_16_low_part_size_8_output_tmp_fe2d5_135 = [
                    ((xor_rot_24_output_low_tmp_fe2d5_80.high().as_m31())
                        - ((ms_8_bits_col89) * (M31_256))),
                    ms_8_bits_col89,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_136 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_83.high().low()) >> (UInt16_8));
                let ms_8_bits_col90 = ms_8_bits_tmp_fe2d5_136.as_m31();
                *row[90] = ms_8_bits_col90;
                let split_16_low_part_size_8_output_tmp_fe2d5_137 = [
                    ((xor_rot_24_output_high_tmp_fe2d5_81.low().as_m31())
                        - ((ms_8_bits_col90) * (M31_256))),
                    ms_8_bits_col90,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_138 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_83.high().high()) >> (UInt16_8));
                let ms_8_bits_col91 = ms_8_bits_tmp_fe2d5_138.as_m31();
                *row[91] = ms_8_bits_col91;
                let split_16_low_part_size_8_output_tmp_fe2d5_139 = [
                    ((xor_rot_24_output_high_tmp_fe2d5_81.high().as_m31())
                        - ((ms_8_bits_col91) * (M31_256))),
                    ms_8_bits_col91,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_140 =
                    ((triple_sum_64_output_tmp_fe2d5_131.low().low()) >> (UInt16_8));
                let ms_8_bits_col92 = ms_8_bits_tmp_fe2d5_140.as_m31();
                *row[92] = ms_8_bits_col92;
                let split_16_low_part_size_8_output_tmp_fe2d5_141 = [
                    ((triple_sum64_res_limb_0_col84) - ((ms_8_bits_col92) * (M31_256))),
                    ms_8_bits_col92,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_142 =
                    ((triple_sum_64_output_tmp_fe2d5_131.low().high()) >> (UInt16_8));
                let ms_8_bits_col93 = ms_8_bits_tmp_fe2d5_142.as_m31();
                *row[93] = ms_8_bits_col93;
                let split_16_low_part_size_8_output_tmp_fe2d5_143 = [
                    ((triple_sum64_res_limb_1_col85) - ((ms_8_bits_col93) * (M31_256))),
                    ms_8_bits_col93,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_144 =
                    ((triple_sum_64_output_tmp_fe2d5_131.high().low()) >> (UInt16_8));
                let ms_8_bits_col94 = ms_8_bits_tmp_fe2d5_144.as_m31();
                *row[94] = ms_8_bits_col94;
                let split_16_low_part_size_8_output_tmp_fe2d5_145 = [
                    ((triple_sum64_res_limb_2_col86) - ((ms_8_bits_col94) * (M31_256))),
                    ms_8_bits_col94,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_146 =
                    ((triple_sum_64_output_tmp_fe2d5_131.high().high()) >> (UInt16_8));
                let ms_8_bits_col95 = ms_8_bits_tmp_fe2d5_146.as_m31();
                *row[95] = ms_8_bits_col95;
                let split_16_low_part_size_8_output_tmp_fe2d5_147 = [
                    ((triple_sum64_res_limb_3_col87) - ((ms_8_bits_col95) * (M31_256))),
                    ms_8_bits_col95,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_148 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_133[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_141[0],
                        )));
                let xor_col96 = xor_tmp_fe2d5_148.as_m31();
                *row[96] = xor_col96;
                *sub_component_inputs.verify_bitwise_xor_8[12] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_133[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_141[0],
                    xor_col96,
                ];
                *lookup_data.verify_bitwise_xor_8_12 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_133[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_141[0],
                    xor_col96,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_150 = ((PackedUInt16::from_m31(ms_8_bits_col88))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col92)));
                let xor_col97 = xor_tmp_fe2d5_150.as_m31();
                *row[97] = xor_col97;
                *sub_component_inputs.verify_bitwise_xor_8[13] =
                    [ms_8_bits_col88, ms_8_bits_col92, xor_col97];
                *lookup_data.verify_bitwise_xor_8_13 =
                    [ms_8_bits_col88, ms_8_bits_col92, xor_col97];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_152 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_135[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_143[0],
                        )));
                let xor_col98 = xor_tmp_fe2d5_152.as_m31();
                *row[98] = xor_col98;
                *sub_component_inputs.verify_bitwise_xor_8[14] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_135[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_143[0],
                    xor_col98,
                ];
                *lookup_data.verify_bitwise_xor_8_14 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_135[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_143[0],
                    xor_col98,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_154 = ((PackedUInt16::from_m31(ms_8_bits_col89))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col93)));
                let xor_col99 = xor_tmp_fe2d5_154.as_m31();
                *row[99] = xor_col99;
                *sub_component_inputs.verify_bitwise_xor_8[15] =
                    [ms_8_bits_col89, ms_8_bits_col93, xor_col99];
                *lookup_data.verify_bitwise_xor_8_15 =
                    [ms_8_bits_col89, ms_8_bits_col93, xor_col99];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_156 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_137[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_145[0],
                        )));
                let xor_col100 = xor_tmp_fe2d5_156.as_m31();
                *row[100] = xor_col100;
                *sub_component_inputs.verify_bitwise_xor_8_b[12] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_137[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_145[0],
                    xor_col100,
                ];
                *lookup_data.verify_bitwise_xor_8_b_12 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_137[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_145[0],
                    xor_col100,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_158 = ((PackedUInt16::from_m31(ms_8_bits_col90))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col94)));
                let xor_col101 = xor_tmp_fe2d5_158.as_m31();
                *row[101] = xor_col101;
                *sub_component_inputs.verify_bitwise_xor_8_b[13] =
                    [ms_8_bits_col90, ms_8_bits_col94, xor_col101];
                *lookup_data.verify_bitwise_xor_8_b_13 =
                    [ms_8_bits_col90, ms_8_bits_col94, xor_col101];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_160 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_139[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_147[0],
                        )));
                let xor_col102 = xor_tmp_fe2d5_160.as_m31();
                *row[102] = xor_col102;
                *sub_component_inputs.verify_bitwise_xor_8_b[14] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_139[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_147[0],
                    xor_col102,
                ];
                *lookup_data.verify_bitwise_xor_8_b_14 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_139[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_147[0],
                    xor_col102,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_162 = ((PackedUInt16::from_m31(ms_8_bits_col91))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col95)));
                let xor_col103 = xor_tmp_fe2d5_162.as_m31();
                *row[103] = xor_col103;
                *sub_component_inputs.verify_bitwise_xor_8_b[15] =
                    [ms_8_bits_col91, ms_8_bits_col95, xor_col103];
                *lookup_data.verify_bitwise_xor_8_b_15 =
                    [ms_8_bits_col91, ms_8_bits_col95, xor_col103];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_164 =
                    ((PackedUInt16::from_m31(((xor_col96) + ((xor_col97) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col104 = ms_1_bits_tmp_fe2d5_164.as_m31();
                *row[104] = ms_1_bits_col104;
                let split_16_low_part_size_15_output_tmp_fe2d5_165 = [
                    (((xor_col96) + ((xor_col97) * (M31_256)))
                        - ((ms_1_bits_col104) * (M31_32768))),
                    ms_1_bits_col104,
                ];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_166 =
                    ((PackedUInt16::from_m31(((xor_col98) + ((xor_col99) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col105 = ms_1_bits_tmp_fe2d5_166.as_m31();
                *row[105] = ms_1_bits_col105;
                let split_16_low_part_size_15_output_tmp_fe2d5_167 = [
                    (((xor_col98) + ((xor_col99) * (M31_256)))
                        - ((ms_1_bits_col105) * (M31_32768))),
                    ms_1_bits_col105,
                ];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_168 =
                    ((PackedUInt16::from_m31(((xor_col100) + ((xor_col101) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col106 = ms_1_bits_tmp_fe2d5_168.as_m31();
                *row[106] = ms_1_bits_col106;
                let split_16_low_part_size_15_output_tmp_fe2d5_169 = [
                    (((xor_col100) + ((xor_col101) * (M31_256)))
                        - ((ms_1_bits_col106) * (M31_32768))),
                    ms_1_bits_col106,
                ];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_170 =
                    ((PackedUInt16::from_m31(((xor_col102) + ((xor_col103) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col107 = ms_1_bits_tmp_fe2d5_170.as_m31();
                *row[107] = ms_1_bits_col107;
                let split_16_low_part_size_15_output_tmp_fe2d5_171 = [
                    (((xor_col102) + ((xor_col103) * (M31_256)))
                        - ((ms_1_bits_col107) * (M31_32768))),
                    ms_1_bits_col107,
                ];

                let xor_rot_63_output_low_tmp_fe2d5_172 = PackedUInt32::from_limbs([
                    ((ms_1_bits_col107)
                        + ((split_16_low_part_size_15_output_tmp_fe2d5_165[0]) * (M31_2))),
                    ((ms_1_bits_col104)
                        + ((split_16_low_part_size_15_output_tmp_fe2d5_167[0]) * (M31_2))),
                ]);
                let xor_rot_63_output_high_tmp_fe2d5_173 = PackedUInt32::from_limbs([
                    ((ms_1_bits_col105)
                        + ((split_16_low_part_size_15_output_tmp_fe2d5_169[0]) * (M31_2))),
                    ((ms_1_bits_col106)
                        + ((split_16_low_part_size_15_output_tmp_fe2d5_171[0]) * (M31_2))),
                ]);
                let xor_rot_63_output_tmp_fe2d5_174 = PackedUInt64::from_limbs([
                    xor_rot_63_output_low_tmp_fe2d5_172.low().as_m31(),
                    xor_rot_63_output_low_tmp_fe2d5_172.high().as_m31(),
                    xor_rot_63_output_high_tmp_fe2d5_173.low().as_m31(),
                    xor_rot_63_output_high_tmp_fe2d5_173.high().as_m31(),
                ]);
                let xor_rot_64_r_63_output_tmp_fe2d5_175 = xor_rot_63_output_tmp_fe2d5_174;

                *lookup_data.blake_2_b_g_0 = [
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
                    triple_sum64_res_limb_0_col64,
                    triple_sum64_res_limb_1_col65,
                    triple_sum64_res_limb_2_col66,
                    triple_sum64_res_limb_3_col67,
                    xor_rot_63_output_low_tmp_fe2d5_172.low().as_m31(),
                    xor_rot_63_output_low_tmp_fe2d5_172.high().as_m31(),
                    xor_rot_63_output_high_tmp_fe2d5_173.low().as_m31(),
                    xor_rot_63_output_high_tmp_fe2d5_173.high().as_m31(),
                    triple_sum64_res_limb_0_col84,
                    triple_sum64_res_limb_1_col85,
                    triple_sum64_res_limb_2_col86,
                    triple_sum64_res_limb_3_col87,
                    xor_rot_16_output_low_tmp_fe2d5_122.low().as_m31(),
                    xor_rot_16_output_low_tmp_fe2d5_122.high().as_m31(),
                    xor_rot_16_output_high_tmp_fe2d5_123.low().as_m31(),
                    xor_rot_16_output_high_tmp_fe2d5_123.high().as_m31(),
                ];
                *row[108] = enabler_col.packed_at(row_index);
            },
        );

    (trace, lookup_data, sub_component_inputs)
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct LookupData {
    blake_2_b_g_0: Vec<[PackedM31; 40]>,
    verify_bitwise_xor_8_0: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_1: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_2: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_3: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_4: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_5: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_6: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_7: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_8: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_9: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_10: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_11: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_12: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_13: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_14: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_15: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_0: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_1: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_2: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_3: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_4: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_5: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_6: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_7: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_8: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_9: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_10: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_11: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_12: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_13: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_14: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_15: Vec<[PackedM31; 3]>,
}

pub struct InteractionClaimGenerator {
    n_rows: usize,
    log_size: u32,
    lookup_data: LookupData,
}
impl InteractionClaimGenerator {
    pub fn write_interaction_trace(
        self,
        tree_builder: &mut impl TreeBuilder<SimdBackend>,
        verify_bitwise_xor_8: &relations::VerifyBitwiseXor_8,
        verify_bitwise_xor_8_b: &relations::VerifyBitwiseXor_8_B,
        blake_2_b_g: &relations::Blake2bG,
    ) -> InteractionClaim {
        let enabler_col = Enabler::new(self.n_rows);
        let mut logup_gen = LogupTraceGenerator::new(self.log_size);

        // Sum logup terms in pairs.
        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_0,
            &self.lookup_data.verify_bitwise_xor_8_1,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_2,
            &self.lookup_data.verify_bitwise_xor_8_3,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_0,
            &self.lookup_data.verify_bitwise_xor_8_b_1,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_2,
            &self.lookup_data.verify_bitwise_xor_8_b_3,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_4,
            &self.lookup_data.verify_bitwise_xor_8_5,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_6,
            &self.lookup_data.verify_bitwise_xor_8_7,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_4,
            &self.lookup_data.verify_bitwise_xor_8_b_5,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_6,
            &self.lookup_data.verify_bitwise_xor_8_b_7,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_8,
            &self.lookup_data.verify_bitwise_xor_8_9,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_10,
            &self.lookup_data.verify_bitwise_xor_8_11,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_8,
            &self.lookup_data.verify_bitwise_xor_8_b_9,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_10,
            &self.lookup_data.verify_bitwise_xor_8_b_11,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_12,
            &self.lookup_data.verify_bitwise_xor_8_13,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_14,
            &self.lookup_data.verify_bitwise_xor_8_15,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_12,
            &self.lookup_data.verify_bitwise_xor_8_b_13,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        let mut col_gen = logup_gen.new_col();
        (
            col_gen.par_iter_mut(),
            &self.lookup_data.verify_bitwise_xor_8_b_14,
            &self.lookup_data.verify_bitwise_xor_8_b_15,
        )
            .into_par_iter()
            .for_each(|(writer, values0, values1)| {
                let denom0: PackedQM31 = verify_bitwise_xor_8_b.combine(values0);
                let denom1: PackedQM31 = verify_bitwise_xor_8_b.combine(values1);
                writer.write_frac(denom0 + denom1, denom0 * denom1);
            });
        col_gen.finalize_col();

        // Sum last logup term.
        let mut col_gen = logup_gen.new_col();
        (col_gen.par_iter_mut(), &self.lookup_data.blake_2_b_g_0)
            .into_par_iter()
            .enumerate()
            .for_each(|(i, (writer, values))| {
                let denom = blake_2_b_g.combine(values);
                writer.write_frac(-PackedQM31::one() * enabler_col.packed_at(i), denom);
            });
        col_gen.finalize_col();

        let (trace, claimed_sum) = logup_gen.finalize_last();
        tree_builder.extend_evals(trace);

        InteractionClaim { claimed_sum }
    }
}
