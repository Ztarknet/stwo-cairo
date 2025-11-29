// This file was created by the AIR team.

#![allow(unused_parens)]
use cairo_air::components::blake_twob_g::{Claim, InteractionClaim, N_TRACE_COLUMNS};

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
            |(row_index, (row, lookup_data, sub_component_inputs, blake_twob_g_input))| {
                let input_limb_0_col0 = blake_twob_g_input[0].low().low().as_m31();
                *row[0] = input_limb_0_col0;
                let input_limb_1_col1 = blake_twob_g_input[0].low().high().as_m31();
                *row[1] = input_limb_1_col1;
                let input_limb_2_col2 = blake_twob_g_input[0].high().low().as_m31();
                *row[2] = input_limb_2_col2;
                let input_limb_3_col3 = blake_twob_g_input[0].high().high().as_m31();
                *row[3] = input_limb_3_col3;
                let input_limb_4_col4 = blake_twob_g_input[1].low().low().as_m31();
                *row[4] = input_limb_4_col4;
                let input_limb_5_col5 = blake_twob_g_input[1].low().high().as_m31();
                *row[5] = input_limb_5_col5;
                let input_limb_6_col6 = blake_twob_g_input[1].high().low().as_m31();
                *row[6] = input_limb_6_col6;
                let input_limb_7_col7 = blake_twob_g_input[1].high().high().as_m31();
                *row[7] = input_limb_7_col7;
                let input_limb_8_col8 = blake_twob_g_input[2].low().low().as_m31();
                *row[8] = input_limb_8_col8;
                let input_limb_9_col9 = blake_twob_g_input[2].low().high().as_m31();
                *row[9] = input_limb_9_col9;
                let input_limb_10_col10 = blake_twob_g_input[2].high().low().as_m31();
                *row[10] = input_limb_10_col10;
                let input_limb_11_col11 = blake_twob_g_input[2].high().high().as_m31();
                *row[11] = input_limb_11_col11;
                let input_limb_12_col12 = blake_twob_g_input[3].low().low().as_m31();
                *row[12] = input_limb_12_col12;
                let input_limb_13_col13 = blake_twob_g_input[3].low().high().as_m31();
                *row[13] = input_limb_13_col13;
                let input_limb_14_col14 = blake_twob_g_input[3].high().low().as_m31();
                *row[14] = input_limb_14_col14;
                let input_limb_15_col15 = blake_twob_g_input[3].high().high().as_m31();
                *row[15] = input_limb_15_col15;
                let input_limb_16_col16 = blake_twob_g_input[4].low().low().as_m31();
                *row[16] = input_limb_16_col16;
                let input_limb_17_col17 = blake_twob_g_input[4].low().high().as_m31();
                *row[17] = input_limb_17_col17;
                let input_limb_18_col18 = blake_twob_g_input[4].high().low().as_m31();
                *row[18] = input_limb_18_col18;
                let input_limb_19_col19 = blake_twob_g_input[4].high().high().as_m31();
                *row[19] = input_limb_19_col19;
                let input_limb_20_col20 = blake_twob_g_input[5].low().low().as_m31();
                *row[20] = input_limb_20_col20;
                let input_limb_21_col21 = blake_twob_g_input[5].low().high().as_m31();
                *row[21] = input_limb_21_col21;
                let input_limb_22_col22 = blake_twob_g_input[5].high().low().as_m31();
                *row[22] = input_limb_22_col22;
                let input_limb_23_col23 = blake_twob_g_input[5].high().high().as_m31();
                *row[23] = input_limb_23_col23;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_0 =
                    (((blake_twob_g_input[0]) + (blake_twob_g_input[1])) + (blake_twob_g_input[4]));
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

                let ms_8_bits_tmp_fe2d5_8 = ((blake_twob_g_input[3].low().low()) >> (UInt16_8));
                let ms_8_bits_col29 = ms_8_bits_tmp_fe2d5_8.as_m31();
                *row[29] = ms_8_bits_col29;
                let split_16_low_part_size_8_output_tmp_fe2d5_9 = [
                    ((input_limb_12_col12) - ((ms_8_bits_col29) * (M31_256))),
                    ms_8_bits_col29,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_10 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_7[0]))
                        ^ (PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_9[0])));
                let xor_col30 = xor_tmp_fe2d5_10.as_m31();
                *row[30] = xor_col30;
                *sub_component_inputs.verify_bitwise_xor_8[0] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_7[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_9[0],
                    xor_col30,
                ];
                *lookup_data.verify_bitwise_xor_8_0 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_7[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_9[0],
                    xor_col30,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_12 = ((PackedUInt16::from_m31(ms_8_bits_col28))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col29)));
                let xor_col31 = xor_tmp_fe2d5_12.as_m31();
                *row[31] = xor_col31;
                *sub_component_inputs.verify_bitwise_xor_8[1] =
                    [ms_8_bits_col28, ms_8_bits_col29, xor_col31];
                *lookup_data.verify_bitwise_xor_8_1 = [ms_8_bits_col28, ms_8_bits_col29, xor_col31];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_14 =
                    ((triple_sum_64_output_tmp_fe2d5_5.low().high()) >> (UInt16_8));
                let ms_8_bits_col32 = ms_8_bits_tmp_fe2d5_14.as_m31();
                *row[32] = ms_8_bits_col32;
                let split_16_low_part_size_8_output_tmp_fe2d5_15 = [
                    ((triple_sum64_res_limb_1_col25) - ((ms_8_bits_col32) * (M31_256))),
                    ms_8_bits_col32,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_16 = ((blake_twob_g_input[3].low().high()) >> (UInt16_8));
                let ms_8_bits_col33 = ms_8_bits_tmp_fe2d5_16.as_m31();
                *row[33] = ms_8_bits_col33;
                let split_16_low_part_size_8_output_tmp_fe2d5_17 = [
                    ((input_limb_13_col13) - ((ms_8_bits_col33) * (M31_256))),
                    ms_8_bits_col33,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_18 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_15[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_17[0],
                        )));
                let xor_col34 = xor_tmp_fe2d5_18.as_m31();
                *row[34] = xor_col34;
                *sub_component_inputs.verify_bitwise_xor_8[2] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_15[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_17[0],
                    xor_col34,
                ];
                *lookup_data.verify_bitwise_xor_8_2 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_15[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_17[0],
                    xor_col34,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_20 = ((PackedUInt16::from_m31(ms_8_bits_col32))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col33)));
                let xor_col35 = xor_tmp_fe2d5_20.as_m31();
                *row[35] = xor_col35;
                *sub_component_inputs.verify_bitwise_xor_8[3] =
                    [ms_8_bits_col32, ms_8_bits_col33, xor_col35];
                *lookup_data.verify_bitwise_xor_8_3 = [ms_8_bits_col32, ms_8_bits_col33, xor_col35];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_22 =
                    ((triple_sum_64_output_tmp_fe2d5_5.high().low()) >> (UInt16_8));
                let ms_8_bits_col36 = ms_8_bits_tmp_fe2d5_22.as_m31();
                *row[36] = ms_8_bits_col36;
                let split_16_low_part_size_8_output_tmp_fe2d5_23 = [
                    ((triple_sum64_res_limb_2_col26) - ((ms_8_bits_col36) * (M31_256))),
                    ms_8_bits_col36,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_24 = ((blake_twob_g_input[3].high().low()) >> (UInt16_8));
                let ms_8_bits_col37 = ms_8_bits_tmp_fe2d5_24.as_m31();
                *row[37] = ms_8_bits_col37;
                let split_16_low_part_size_8_output_tmp_fe2d5_25 = [
                    ((input_limb_14_col14) - ((ms_8_bits_col37) * (M31_256))),
                    ms_8_bits_col37,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_26 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_23[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_25[0],
                        )));
                let xor_col38 = xor_tmp_fe2d5_26.as_m31();
                *row[38] = xor_col38;
                *sub_component_inputs.verify_bitwise_xor_8_b[0] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_23[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_25[0],
                    xor_col38,
                ];
                *lookup_data.verify_bitwise_xor_8_b_0 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_23[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_25[0],
                    xor_col38,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_28 = ((PackedUInt16::from_m31(ms_8_bits_col36))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col37)));
                let xor_col39 = xor_tmp_fe2d5_28.as_m31();
                *row[39] = xor_col39;
                *sub_component_inputs.verify_bitwise_xor_8_b[1] =
                    [ms_8_bits_col36, ms_8_bits_col37, xor_col39];
                *lookup_data.verify_bitwise_xor_8_b_1 =
                    [ms_8_bits_col36, ms_8_bits_col37, xor_col39];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_30 =
                    ((triple_sum_64_output_tmp_fe2d5_5.high().high()) >> (UInt16_8));
                let ms_8_bits_col40 = ms_8_bits_tmp_fe2d5_30.as_m31();
                *row[40] = ms_8_bits_col40;
                let split_16_low_part_size_8_output_tmp_fe2d5_31 = [
                    ((triple_sum64_res_limb_3_col27) - ((ms_8_bits_col40) * (M31_256))),
                    ms_8_bits_col40,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_32 = ((blake_twob_g_input[3].high().high()) >> (UInt16_8));
                let ms_8_bits_col41 = ms_8_bits_tmp_fe2d5_32.as_m31();
                *row[41] = ms_8_bits_col41;
                let split_16_low_part_size_8_output_tmp_fe2d5_33 = [
                    ((input_limb_15_col15) - ((ms_8_bits_col41) * (M31_256))),
                    ms_8_bits_col41,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_34 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_31[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_33[0],
                        )));
                let xor_col42 = xor_tmp_fe2d5_34.as_m31();
                *row[42] = xor_col42;
                *sub_component_inputs.verify_bitwise_xor_8_b[2] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_31[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_33[0],
                    xor_col42,
                ];
                *lookup_data.verify_bitwise_xor_8_b_2 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_31[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_33[0],
                    xor_col42,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_36 = ((PackedUInt16::from_m31(ms_8_bits_col40))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col41)));
                let xor_col43 = xor_tmp_fe2d5_36.as_m31();
                *row[43] = xor_col43;
                *sub_component_inputs.verify_bitwise_xor_8_b[3] =
                    [ms_8_bits_col40, ms_8_bits_col41, xor_col43];
                *lookup_data.verify_bitwise_xor_8_b_3 =
                    [ms_8_bits_col40, ms_8_bits_col41, xor_col43];

                let xor_rot_32_output_tmp_fe2d5_38 = PackedUInt64::from_uint32s([
                    PackedUInt32::from_limbs([
                        ((xor_col38) + ((xor_col39) * (M31_256))),
                        ((xor_col42) + ((xor_col43) * (M31_256))),
                    ]),
                    PackedUInt32::from_limbs([
                        ((xor_col30) + ((xor_col31) * (M31_256))),
                        ((xor_col34) + ((xor_col35) * (M31_256))),
                    ]),
                ]);
                let xor_rot_64_r_32_output_tmp_fe2d5_39 = xor_rot_32_output_tmp_fe2d5_38;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_40 = (((blake_twob_g_input[2])
                    + (xor_rot_64_r_32_output_tmp_fe2d5_39))
                    + (UInt64_0));
                let triple_sum64_res_limb_0_col44 =
                    triple_sum64_res_tmp_fe2d5_40.low().low().as_m31();
                *row[44] = triple_sum64_res_limb_0_col44;
                let triple_sum64_res_limb_1_col45 =
                    triple_sum64_res_tmp_fe2d5_40.low().high().as_m31();
                *row[45] = triple_sum64_res_limb_1_col45;
                let triple_sum64_res_limb_2_col46 =
                    triple_sum64_res_tmp_fe2d5_40.high().low().as_m31();
                *row[46] = triple_sum64_res_limb_2_col46;
                let triple_sum64_res_limb_3_col47 =
                    triple_sum64_res_tmp_fe2d5_40.high().high().as_m31();
                *row[47] = triple_sum64_res_limb_3_col47;
                let triple_sum_64_output_tmp_fe2d5_45 = triple_sum64_res_tmp_fe2d5_40;

                // Xor Rot 64 R 24.

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_46 = ((blake_twob_g_input[1].low().low()) >> (UInt16_8));
                let ms_8_bits_col48 = ms_8_bits_tmp_fe2d5_46.as_m31();
                *row[48] = ms_8_bits_col48;
                let split_16_low_part_size_8_output_tmp_fe2d5_47 = [
                    ((input_limb_4_col4) - ((ms_8_bits_col48) * (M31_256))),
                    ms_8_bits_col48,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_48 =
                    ((triple_sum_64_output_tmp_fe2d5_45.low().low()) >> (UInt16_8));
                let ms_8_bits_col49 = ms_8_bits_tmp_fe2d5_48.as_m31();
                *row[49] = ms_8_bits_col49;
                let split_16_low_part_size_8_output_tmp_fe2d5_49 = [
                    ((triple_sum64_res_limb_0_col44) - ((ms_8_bits_col49) * (M31_256))),
                    ms_8_bits_col49,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_50 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_47[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_49[0],
                        )));
                let xor_col50 = xor_tmp_fe2d5_50.as_m31();
                *row[50] = xor_col50;
                *sub_component_inputs.verify_bitwise_xor_8[4] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_47[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_49[0],
                    xor_col50,
                ];
                *lookup_data.verify_bitwise_xor_8_4 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_47[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_49[0],
                    xor_col50,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_52 = ((PackedUInt16::from_m31(ms_8_bits_col48))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col49)));
                let xor_col51 = xor_tmp_fe2d5_52.as_m31();
                *row[51] = xor_col51;
                *sub_component_inputs.verify_bitwise_xor_8[5] =
                    [ms_8_bits_col48, ms_8_bits_col49, xor_col51];
                *lookup_data.verify_bitwise_xor_8_5 = [ms_8_bits_col48, ms_8_bits_col49, xor_col51];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_54 = ((blake_twob_g_input[1].low().high()) >> (UInt16_8));
                let ms_8_bits_col52 = ms_8_bits_tmp_fe2d5_54.as_m31();
                *row[52] = ms_8_bits_col52;
                let split_16_low_part_size_8_output_tmp_fe2d5_55 = [
                    ((input_limb_5_col5) - ((ms_8_bits_col52) * (M31_256))),
                    ms_8_bits_col52,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_56 =
                    ((triple_sum_64_output_tmp_fe2d5_45.low().high()) >> (UInt16_8));
                let ms_8_bits_col53 = ms_8_bits_tmp_fe2d5_56.as_m31();
                *row[53] = ms_8_bits_col53;
                let split_16_low_part_size_8_output_tmp_fe2d5_57 = [
                    ((triple_sum64_res_limb_1_col45) - ((ms_8_bits_col53) * (M31_256))),
                    ms_8_bits_col53,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_58 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_55[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_57[0],
                        )));
                let xor_col54 = xor_tmp_fe2d5_58.as_m31();
                *row[54] = xor_col54;
                *sub_component_inputs.verify_bitwise_xor_8[6] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_55[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_57[0],
                    xor_col54,
                ];
                *lookup_data.verify_bitwise_xor_8_6 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_55[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_57[0],
                    xor_col54,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_60 = ((PackedUInt16::from_m31(ms_8_bits_col52))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col53)));
                let xor_col55 = xor_tmp_fe2d5_60.as_m31();
                *row[55] = xor_col55;
                *sub_component_inputs.verify_bitwise_xor_8[7] =
                    [ms_8_bits_col52, ms_8_bits_col53, xor_col55];
                *lookup_data.verify_bitwise_xor_8_7 = [ms_8_bits_col52, ms_8_bits_col53, xor_col55];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_62 = ((blake_twob_g_input[1].high().low()) >> (UInt16_8));
                let ms_8_bits_col56 = ms_8_bits_tmp_fe2d5_62.as_m31();
                *row[56] = ms_8_bits_col56;
                let split_16_low_part_size_8_output_tmp_fe2d5_63 = [
                    ((input_limb_6_col6) - ((ms_8_bits_col56) * (M31_256))),
                    ms_8_bits_col56,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_64 =
                    ((triple_sum_64_output_tmp_fe2d5_45.high().low()) >> (UInt16_8));
                let ms_8_bits_col57 = ms_8_bits_tmp_fe2d5_64.as_m31();
                *row[57] = ms_8_bits_col57;
                let split_16_low_part_size_8_output_tmp_fe2d5_65 = [
                    ((triple_sum64_res_limb_2_col46) - ((ms_8_bits_col57) * (M31_256))),
                    ms_8_bits_col57,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_66 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_63[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_65[0],
                        )));
                let xor_col58 = xor_tmp_fe2d5_66.as_m31();
                *row[58] = xor_col58;
                *sub_component_inputs.verify_bitwise_xor_8_b[4] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_63[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_65[0],
                    xor_col58,
                ];
                *lookup_data.verify_bitwise_xor_8_b_4 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_63[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_65[0],
                    xor_col58,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_68 = ((PackedUInt16::from_m31(ms_8_bits_col56))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col57)));
                let xor_col59 = xor_tmp_fe2d5_68.as_m31();
                *row[59] = xor_col59;
                *sub_component_inputs.verify_bitwise_xor_8_b[5] =
                    [ms_8_bits_col56, ms_8_bits_col57, xor_col59];
                *lookup_data.verify_bitwise_xor_8_b_5 =
                    [ms_8_bits_col56, ms_8_bits_col57, xor_col59];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_70 = ((blake_twob_g_input[1].high().high()) >> (UInt16_8));
                let ms_8_bits_col60 = ms_8_bits_tmp_fe2d5_70.as_m31();
                *row[60] = ms_8_bits_col60;
                let split_16_low_part_size_8_output_tmp_fe2d5_71 = [
                    ((input_limb_7_col7) - ((ms_8_bits_col60) * (M31_256))),
                    ms_8_bits_col60,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_72 =
                    ((triple_sum_64_output_tmp_fe2d5_45.high().high()) >> (UInt16_8));
                let ms_8_bits_col61 = ms_8_bits_tmp_fe2d5_72.as_m31();
                *row[61] = ms_8_bits_col61;
                let split_16_low_part_size_8_output_tmp_fe2d5_73 = [
                    ((triple_sum64_res_limb_3_col47) - ((ms_8_bits_col61) * (M31_256))),
                    ms_8_bits_col61,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_74 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_71[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_73[0],
                        )));
                let xor_col62 = xor_tmp_fe2d5_74.as_m31();
                *row[62] = xor_col62;
                *sub_component_inputs.verify_bitwise_xor_8_b[6] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_71[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_73[0],
                    xor_col62,
                ];
                *lookup_data.verify_bitwise_xor_8_b_6 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_71[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_73[0],
                    xor_col62,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_76 = ((PackedUInt16::from_m31(ms_8_bits_col60))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col61)));
                let xor_col63 = xor_tmp_fe2d5_76.as_m31();
                *row[63] = xor_col63;
                *sub_component_inputs.verify_bitwise_xor_8_b[7] =
                    [ms_8_bits_col60, ms_8_bits_col61, xor_col63];
                *lookup_data.verify_bitwise_xor_8_b_7 =
                    [ms_8_bits_col60, ms_8_bits_col61, xor_col63];

                let xor_rot_24_output_tmp_fe2d5_78 = PackedUInt64::from_uint32s([
                    PackedUInt32::from_limbs([
                        ((xor_col55) + ((xor_col58) * (M31_256))),
                        ((xor_col59) + ((xor_col62) * (M31_256))),
                    ]),
                    PackedUInt32::from_limbs([
                        ((xor_col63) + ((xor_col50) * (M31_256))),
                        ((xor_col51) + ((xor_col54) * (M31_256))),
                    ]),
                ]);
                let xor_rot_64_r_24_output_tmp_fe2d5_79 = xor_rot_24_output_tmp_fe2d5_78;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_80 = (((triple_sum_64_output_tmp_fe2d5_5)
                    + (xor_rot_64_r_24_output_tmp_fe2d5_79))
                    + (blake_twob_g_input[5]));
                let triple_sum64_res_limb_0_col64 =
                    triple_sum64_res_tmp_fe2d5_80.low().low().as_m31();
                *row[64] = triple_sum64_res_limb_0_col64;
                let triple_sum64_res_limb_1_col65 =
                    triple_sum64_res_tmp_fe2d5_80.low().high().as_m31();
                *row[65] = triple_sum64_res_limb_1_col65;
                let triple_sum64_res_limb_2_col66 =
                    triple_sum64_res_tmp_fe2d5_80.high().low().as_m31();
                *row[66] = triple_sum64_res_limb_2_col66;
                let triple_sum64_res_limb_3_col67 =
                    triple_sum64_res_tmp_fe2d5_80.high().high().as_m31();
                *row[67] = triple_sum64_res_limb_3_col67;
                let triple_sum_64_output_tmp_fe2d5_85 = triple_sum64_res_tmp_fe2d5_80;

                // Xor Rot 64 R 16.

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_86 =
                    ((triple_sum_64_output_tmp_fe2d5_85.low().low()) >> (UInt16_8));
                let ms_8_bits_col68 = ms_8_bits_tmp_fe2d5_86.as_m31();
                *row[68] = ms_8_bits_col68;
                let split_16_low_part_size_8_output_tmp_fe2d5_87 = [
                    ((triple_sum64_res_limb_0_col64) - ((ms_8_bits_col68) * (M31_256))),
                    ms_8_bits_col68,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_88 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_39.low().low()) >> (UInt16_8));
                let ms_8_bits_col69 = ms_8_bits_tmp_fe2d5_88.as_m31();
                *row[69] = ms_8_bits_col69;
                let split_16_low_part_size_8_output_tmp_fe2d5_89 = [
                    ((xor_rot_32_output_tmp_fe2d5_38.low().low().as_m31())
                        - ((ms_8_bits_col69) * (M31_256))),
                    ms_8_bits_col69,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_90 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_87[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_89[0],
                        )));
                let xor_col70 = xor_tmp_fe2d5_90.as_m31();
                *row[70] = xor_col70;
                *sub_component_inputs.verify_bitwise_xor_8[8] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_87[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_89[0],
                    xor_col70,
                ];
                *lookup_data.verify_bitwise_xor_8_8 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_87[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_89[0],
                    xor_col70,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_92 = ((PackedUInt16::from_m31(ms_8_bits_col68))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col69)));
                let xor_col71 = xor_tmp_fe2d5_92.as_m31();
                *row[71] = xor_col71;
                *sub_component_inputs.verify_bitwise_xor_8[9] =
                    [ms_8_bits_col68, ms_8_bits_col69, xor_col71];
                *lookup_data.verify_bitwise_xor_8_9 = [ms_8_bits_col68, ms_8_bits_col69, xor_col71];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_94 =
                    ((triple_sum_64_output_tmp_fe2d5_85.low().high()) >> (UInt16_8));
                let ms_8_bits_col72 = ms_8_bits_tmp_fe2d5_94.as_m31();
                *row[72] = ms_8_bits_col72;
                let split_16_low_part_size_8_output_tmp_fe2d5_95 = [
                    ((triple_sum64_res_limb_1_col65) - ((ms_8_bits_col72) * (M31_256))),
                    ms_8_bits_col72,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_96 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_39.low().high()) >> (UInt16_8));
                let ms_8_bits_col73 = ms_8_bits_tmp_fe2d5_96.as_m31();
                *row[73] = ms_8_bits_col73;
                let split_16_low_part_size_8_output_tmp_fe2d5_97 = [
                    ((xor_rot_32_output_tmp_fe2d5_38.low().high().as_m31())
                        - ((ms_8_bits_col73) * (M31_256))),
                    ms_8_bits_col73,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_98 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_95[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_97[0],
                        )));
                let xor_col74 = xor_tmp_fe2d5_98.as_m31();
                *row[74] = xor_col74;
                *sub_component_inputs.verify_bitwise_xor_8[10] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_95[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_97[0],
                    xor_col74,
                ];
                *lookup_data.verify_bitwise_xor_8_10 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_95[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_97[0],
                    xor_col74,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_100 = ((PackedUInt16::from_m31(ms_8_bits_col72))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col73)));
                let xor_col75 = xor_tmp_fe2d5_100.as_m31();
                *row[75] = xor_col75;
                *sub_component_inputs.verify_bitwise_xor_8[11] =
                    [ms_8_bits_col72, ms_8_bits_col73, xor_col75];
                *lookup_data.verify_bitwise_xor_8_11 =
                    [ms_8_bits_col72, ms_8_bits_col73, xor_col75];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_102 =
                    ((triple_sum_64_output_tmp_fe2d5_85.high().low()) >> (UInt16_8));
                let ms_8_bits_col76 = ms_8_bits_tmp_fe2d5_102.as_m31();
                *row[76] = ms_8_bits_col76;
                let split_16_low_part_size_8_output_tmp_fe2d5_103 = [
                    ((triple_sum64_res_limb_2_col66) - ((ms_8_bits_col76) * (M31_256))),
                    ms_8_bits_col76,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_104 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_39.high().low()) >> (UInt16_8));
                let ms_8_bits_col77 = ms_8_bits_tmp_fe2d5_104.as_m31();
                *row[77] = ms_8_bits_col77;
                let split_16_low_part_size_8_output_tmp_fe2d5_105 = [
                    ((xor_rot_32_output_tmp_fe2d5_38.high().low().as_m31())
                        - ((ms_8_bits_col77) * (M31_256))),
                    ms_8_bits_col77,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_106 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_103[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_105[0],
                        )));
                let xor_col78 = xor_tmp_fe2d5_106.as_m31();
                *row[78] = xor_col78;
                *sub_component_inputs.verify_bitwise_xor_8_b[8] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_103[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_105[0],
                    xor_col78,
                ];
                *lookup_data.verify_bitwise_xor_8_b_8 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_103[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_105[0],
                    xor_col78,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_108 = ((PackedUInt16::from_m31(ms_8_bits_col76))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col77)));
                let xor_col79 = xor_tmp_fe2d5_108.as_m31();
                *row[79] = xor_col79;
                *sub_component_inputs.verify_bitwise_xor_8_b[9] =
                    [ms_8_bits_col76, ms_8_bits_col77, xor_col79];
                *lookup_data.verify_bitwise_xor_8_b_9 =
                    [ms_8_bits_col76, ms_8_bits_col77, xor_col79];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_110 =
                    ((triple_sum_64_output_tmp_fe2d5_85.high().high()) >> (UInt16_8));
                let ms_8_bits_col80 = ms_8_bits_tmp_fe2d5_110.as_m31();
                *row[80] = ms_8_bits_col80;
                let split_16_low_part_size_8_output_tmp_fe2d5_111 = [
                    ((triple_sum64_res_limb_3_col67) - ((ms_8_bits_col80) * (M31_256))),
                    ms_8_bits_col80,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_112 =
                    ((xor_rot_64_r_32_output_tmp_fe2d5_39.high().high()) >> (UInt16_8));
                let ms_8_bits_col81 = ms_8_bits_tmp_fe2d5_112.as_m31();
                *row[81] = ms_8_bits_col81;
                let split_16_low_part_size_8_output_tmp_fe2d5_113 = [
                    ((xor_rot_32_output_tmp_fe2d5_38.high().high().as_m31())
                        - ((ms_8_bits_col81) * (M31_256))),
                    ms_8_bits_col81,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_114 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_111[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_113[0],
                        )));
                let xor_col82 = xor_tmp_fe2d5_114.as_m31();
                *row[82] = xor_col82;
                *sub_component_inputs.verify_bitwise_xor_8_b[10] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_111[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_113[0],
                    xor_col82,
                ];
                *lookup_data.verify_bitwise_xor_8_b_10 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_111[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_113[0],
                    xor_col82,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_116 = ((PackedUInt16::from_m31(ms_8_bits_col80))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col81)));
                let xor_col83 = xor_tmp_fe2d5_116.as_m31();
                *row[83] = xor_col83;
                *sub_component_inputs.verify_bitwise_xor_8_b[11] =
                    [ms_8_bits_col80, ms_8_bits_col81, xor_col83];
                *lookup_data.verify_bitwise_xor_8_b_11 =
                    [ms_8_bits_col80, ms_8_bits_col81, xor_col83];

                let xor_rot_16_output_tmp_fe2d5_118 = PackedUInt64::from_uint32s([
                    PackedUInt32::from_limbs([
                        ((xor_col74) + ((xor_col75) * (M31_256))),
                        ((xor_col78) + ((xor_col79) * (M31_256))),
                    ]),
                    PackedUInt32::from_limbs([
                        ((xor_col82) + ((xor_col83) * (M31_256))),
                        ((xor_col70) + ((xor_col71) * (M31_256))),
                    ]),
                ]);
                let xor_rot_64_r_16_output_tmp_fe2d5_119 = xor_rot_16_output_tmp_fe2d5_118;

                // Triple Sum 64.

                let triple_sum64_res_tmp_fe2d5_120 = (((triple_sum_64_output_tmp_fe2d5_45)
                    + (xor_rot_64_r_16_output_tmp_fe2d5_119))
                    + (UInt64_0));
                let triple_sum64_res_limb_0_col84 =
                    triple_sum64_res_tmp_fe2d5_120.low().low().as_m31();
                *row[84] = triple_sum64_res_limb_0_col84;
                let triple_sum64_res_limb_1_col85 =
                    triple_sum64_res_tmp_fe2d5_120.low().high().as_m31();
                *row[85] = triple_sum64_res_limb_1_col85;
                let triple_sum64_res_limb_2_col86 =
                    triple_sum64_res_tmp_fe2d5_120.high().low().as_m31();
                *row[86] = triple_sum64_res_limb_2_col86;
                let triple_sum64_res_limb_3_col87 =
                    triple_sum64_res_tmp_fe2d5_120.high().high().as_m31();
                *row[87] = triple_sum64_res_limb_3_col87;
                let triple_sum_64_output_tmp_fe2d5_125 = triple_sum64_res_tmp_fe2d5_120;

                // Xor Rot 64 R 63.

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_126 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_79.low().low()) >> (UInt16_8));
                let ms_8_bits_col88 = ms_8_bits_tmp_fe2d5_126.as_m31();
                *row[88] = ms_8_bits_col88;
                let split_16_low_part_size_8_output_tmp_fe2d5_127 = [
                    ((xor_rot_24_output_tmp_fe2d5_78.low().low().as_m31())
                        - ((ms_8_bits_col88) * (M31_256))),
                    ms_8_bits_col88,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_128 =
                    ((triple_sum_64_output_tmp_fe2d5_125.low().low()) >> (UInt16_8));
                let ms_8_bits_col89 = ms_8_bits_tmp_fe2d5_128.as_m31();
                *row[89] = ms_8_bits_col89;
                let split_16_low_part_size_8_output_tmp_fe2d5_129 = [
                    ((triple_sum64_res_limb_0_col84) - ((ms_8_bits_col89) * (M31_256))),
                    ms_8_bits_col89,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_130 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_127[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_129[0],
                        )));
                let xor_col90 = xor_tmp_fe2d5_130.as_m31();
                *row[90] = xor_col90;
                *sub_component_inputs.verify_bitwise_xor_8[12] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_127[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_129[0],
                    xor_col90,
                ];
                *lookup_data.verify_bitwise_xor_8_12 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_127[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_129[0],
                    xor_col90,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_132 = ((PackedUInt16::from_m31(ms_8_bits_col88))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col89)));
                let xor_col91 = xor_tmp_fe2d5_132.as_m31();
                *row[91] = xor_col91;
                *sub_component_inputs.verify_bitwise_xor_8[13] =
                    [ms_8_bits_col88, ms_8_bits_col89, xor_col91];
                *lookup_data.verify_bitwise_xor_8_13 =
                    [ms_8_bits_col88, ms_8_bits_col89, xor_col91];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_134 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_79.low().high()) >> (UInt16_8));
                let ms_8_bits_col92 = ms_8_bits_tmp_fe2d5_134.as_m31();
                *row[92] = ms_8_bits_col92;
                let split_16_low_part_size_8_output_tmp_fe2d5_135 = [
                    ((xor_rot_24_output_tmp_fe2d5_78.low().high().as_m31())
                        - ((ms_8_bits_col92) * (M31_256))),
                    ms_8_bits_col92,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_136 =
                    ((triple_sum_64_output_tmp_fe2d5_125.low().high()) >> (UInt16_8));
                let ms_8_bits_col93 = ms_8_bits_tmp_fe2d5_136.as_m31();
                *row[93] = ms_8_bits_col93;
                let split_16_low_part_size_8_output_tmp_fe2d5_137 = [
                    ((triple_sum64_res_limb_1_col85) - ((ms_8_bits_col93) * (M31_256))),
                    ms_8_bits_col93,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_138 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_135[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_137[0],
                        )));
                let xor_col94 = xor_tmp_fe2d5_138.as_m31();
                *row[94] = xor_col94;
                *sub_component_inputs.verify_bitwise_xor_8[14] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_135[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_137[0],
                    xor_col94,
                ];
                *lookup_data.verify_bitwise_xor_8_14 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_135[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_137[0],
                    xor_col94,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_fe2d5_140 = ((PackedUInt16::from_m31(ms_8_bits_col92))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col93)));
                let xor_col95 = xor_tmp_fe2d5_140.as_m31();
                *row[95] = xor_col95;
                *sub_component_inputs.verify_bitwise_xor_8[15] =
                    [ms_8_bits_col92, ms_8_bits_col93, xor_col95];
                *lookup_data.verify_bitwise_xor_8_15 =
                    [ms_8_bits_col92, ms_8_bits_col93, xor_col95];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_142 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_79.high().low()) >> (UInt16_8));
                let ms_8_bits_col96 = ms_8_bits_tmp_fe2d5_142.as_m31();
                *row[96] = ms_8_bits_col96;
                let split_16_low_part_size_8_output_tmp_fe2d5_143 = [
                    ((xor_rot_24_output_tmp_fe2d5_78.high().low().as_m31())
                        - ((ms_8_bits_col96) * (M31_256))),
                    ms_8_bits_col96,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_144 =
                    ((triple_sum_64_output_tmp_fe2d5_125.high().low()) >> (UInt16_8));
                let ms_8_bits_col97 = ms_8_bits_tmp_fe2d5_144.as_m31();
                *row[97] = ms_8_bits_col97;
                let split_16_low_part_size_8_output_tmp_fe2d5_145 = [
                    ((triple_sum64_res_limb_2_col86) - ((ms_8_bits_col97) * (M31_256))),
                    ms_8_bits_col97,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_146 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_143[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_145[0],
                        )));
                let xor_col98 = xor_tmp_fe2d5_146.as_m31();
                *row[98] = xor_col98;
                *sub_component_inputs.verify_bitwise_xor_8_b[12] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_143[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_145[0],
                    xor_col98,
                ];
                *lookup_data.verify_bitwise_xor_8_b_12 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_143[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_145[0],
                    xor_col98,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_148 = ((PackedUInt16::from_m31(ms_8_bits_col96))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col97)));
                let xor_col99 = xor_tmp_fe2d5_148.as_m31();
                *row[99] = xor_col99;
                *sub_component_inputs.verify_bitwise_xor_8_b[13] =
                    [ms_8_bits_col96, ms_8_bits_col97, xor_col99];
                *lookup_data.verify_bitwise_xor_8_b_13 =
                    [ms_8_bits_col96, ms_8_bits_col97, xor_col99];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_150 =
                    ((xor_rot_64_r_24_output_tmp_fe2d5_79.high().high()) >> (UInt16_8));
                let ms_8_bits_col100 = ms_8_bits_tmp_fe2d5_150.as_m31();
                *row[100] = ms_8_bits_col100;
                let split_16_low_part_size_8_output_tmp_fe2d5_151 = [
                    ((xor_rot_24_output_tmp_fe2d5_78.high().high().as_m31())
                        - ((ms_8_bits_col100) * (M31_256))),
                    ms_8_bits_col100,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_fe2d5_152 =
                    ((triple_sum_64_output_tmp_fe2d5_125.high().high()) >> (UInt16_8));
                let ms_8_bits_col101 = ms_8_bits_tmp_fe2d5_152.as_m31();
                *row[101] = ms_8_bits_col101;
                let split_16_low_part_size_8_output_tmp_fe2d5_153 = [
                    ((triple_sum64_res_limb_3_col87) - ((ms_8_bits_col101) * (M31_256))),
                    ms_8_bits_col101,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_154 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_fe2d5_151[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_fe2d5_153[0],
                        )));
                let xor_col102 = xor_tmp_fe2d5_154.as_m31();
                *row[102] = xor_col102;
                *sub_component_inputs.verify_bitwise_xor_8_b[14] = [
                    split_16_low_part_size_8_output_tmp_fe2d5_151[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_153[0],
                    xor_col102,
                ];
                *lookup_data.verify_bitwise_xor_8_b_14 = [
                    split_16_low_part_size_8_output_tmp_fe2d5_151[0],
                    split_16_low_part_size_8_output_tmp_fe2d5_153[0],
                    xor_col102,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_fe2d5_156 = ((PackedUInt16::from_m31(ms_8_bits_col100))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col101)));
                let xor_col103 = xor_tmp_fe2d5_156.as_m31();
                *row[103] = xor_col103;
                *sub_component_inputs.verify_bitwise_xor_8_b[15] =
                    [ms_8_bits_col100, ms_8_bits_col101, xor_col103];
                *lookup_data.verify_bitwise_xor_8_b_15 =
                    [ms_8_bits_col100, ms_8_bits_col101, xor_col103];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_158 =
                    ((PackedUInt16::from_m31(((xor_col90) + ((xor_col91) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col104 = ms_1_bits_tmp_fe2d5_158.as_m31();
                *row[104] = ms_1_bits_col104;
                let split_16_low_part_size_15_output_tmp_fe2d5_159 = [
                    (((xor_col90) + ((xor_col91) * (M31_256)))
                        - ((ms_1_bits_col104) * (M31_32768))),
                    ms_1_bits_col104,
                ];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_160 =
                    ((PackedUInt16::from_m31(((xor_col94) + ((xor_col95) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col105 = ms_1_bits_tmp_fe2d5_160.as_m31();
                *row[105] = ms_1_bits_col105;
                let split_16_low_part_size_15_output_tmp_fe2d5_161 = [
                    (((xor_col94) + ((xor_col95) * (M31_256)))
                        - ((ms_1_bits_col105) * (M31_32768))),
                    ms_1_bits_col105,
                ];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_162 =
                    ((PackedUInt16::from_m31(((xor_col98) + ((xor_col99) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col106 = ms_1_bits_tmp_fe2d5_162.as_m31();
                *row[106] = ms_1_bits_col106;
                let split_16_low_part_size_15_output_tmp_fe2d5_163 = [
                    (((xor_col98) + ((xor_col99) * (M31_256)))
                        - ((ms_1_bits_col106) * (M31_32768))),
                    ms_1_bits_col106,
                ];

                // Split 16 Low Part Size 15.

                let ms_1_bits_tmp_fe2d5_164 =
                    ((PackedUInt16::from_m31(((xor_col102) + ((xor_col103) * (M31_256)))))
                        >> (UInt16_15));
                let ms_1_bits_col107 = ms_1_bits_tmp_fe2d5_164.as_m31();
                *row[107] = ms_1_bits_col107;
                let split_16_low_part_size_15_output_tmp_fe2d5_165 = [
                    (((xor_col102) + ((xor_col103) * (M31_256)))
                        - ((ms_1_bits_col107) * (M31_32768))),
                    ms_1_bits_col107,
                ];

                let xor_rot_63_output_tmp_fe2d5_166 = PackedUInt64::from_uint32s([
                    PackedUInt32::from_limbs([
                        ((ms_1_bits_col107)
                            + ((split_16_low_part_size_15_output_tmp_fe2d5_159[0]) * (M31_2))),
                        ((ms_1_bits_col104)
                            + ((split_16_low_part_size_15_output_tmp_fe2d5_161[0]) * (M31_2))),
                    ]),
                    PackedUInt32::from_limbs([
                        ((ms_1_bits_col105)
                            + ((split_16_low_part_size_15_output_tmp_fe2d5_163[0]) * (M31_2))),
                        ((ms_1_bits_col106)
                            + ((split_16_low_part_size_15_output_tmp_fe2d5_165[0]) * (M31_2))),
                    ]),
                ]);
                let xor_rot_64_r_63_output_tmp_fe2d5_167 = xor_rot_63_output_tmp_fe2d5_166;

                *lookup_data.blake_twob_g_0 = [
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
                    xor_rot_63_output_tmp_fe2d5_166.low().low().as_m31(),
                    xor_rot_63_output_tmp_fe2d5_166.low().high().as_m31(),
                    xor_rot_63_output_tmp_fe2d5_166.high().low().as_m31(),
                    xor_rot_63_output_tmp_fe2d5_166.high().high().as_m31(),
                    triple_sum64_res_limb_0_col84,
                    triple_sum64_res_limb_1_col85,
                    triple_sum64_res_limb_2_col86,
                    triple_sum64_res_limb_3_col87,
                    xor_rot_16_output_tmp_fe2d5_118.low().low().as_m31(),
                    xor_rot_16_output_tmp_fe2d5_118.low().high().as_m31(),
                    xor_rot_16_output_tmp_fe2d5_118.high().low().as_m31(),
                    xor_rot_16_output_tmp_fe2d5_118.high().high().as_m31(),
                ];
                *row[108] = enabler_col.packed_at(row_index);
            },
        );

    (trace, lookup_data, sub_component_inputs)
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct LookupData {
    blake_twob_g_0: Vec<[PackedM31; 40]>,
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
        blake_twob_g: &relations::BlakeTwobG,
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
        (col_gen.par_iter_mut(), &self.lookup_data.blake_twob_g_0)
            .into_par_iter()
            .enumerate()
            .for_each(|(i, (writer, values))| {
                let denom = blake_twob_g.combine(values);
                writer.write_frac(-PackedQM31::one() * enabler_col.packed_at(i), denom);
            });
        col_gen.finalize_col();

        let (trace, claimed_sum) = logup_gen.finalize_last();
        tree_builder.extend_evals(trace);

        InteractionClaim { claimed_sum }
    }
}
