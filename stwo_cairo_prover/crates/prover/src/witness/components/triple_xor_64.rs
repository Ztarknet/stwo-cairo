// This file was created by the AIR team.

#![allow(unused_parens)]
use cairo_air::components::triple_xor_64::{Claim, InteractionClaim, N_TRACE_COLUMNS};

use crate::witness::components::{verify_bitwise_xor_8, verify_bitwise_xor_8_b};
use crate::witness::prelude::*;

pub type PackedInputType = [PackedUInt64; 3];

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
    verify_bitwise_xor_8: [Vec<verify_bitwise_xor_8::PackedInputType>; 8],
    verify_bitwise_xor_8_b: [Vec<verify_bitwise_xor_8_b::PackedInputType>; 8],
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

    let M31_256 = PackedM31::broadcast(M31::from(256));
    let UInt16_8 = PackedUInt16::broadcast(UInt16::from(8));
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
            |(row_index, (row, lookup_data, sub_component_inputs, triple_xor_64_input))| {
                let input_limb_0_col0 = triple_xor_64_input[0].low().low().as_m31();
                *row[0] = input_limb_0_col0;
                let input_limb_1_col1 = triple_xor_64_input[0].low().high().as_m31();
                *row[1] = input_limb_1_col1;
                let input_limb_2_col2 = triple_xor_64_input[0].high().low().as_m31();
                *row[2] = input_limb_2_col2;
                let input_limb_3_col3 = triple_xor_64_input[0].high().high().as_m31();
                *row[3] = input_limb_3_col3;
                let input_limb_4_col4 = triple_xor_64_input[1].low().low().as_m31();
                *row[4] = input_limb_4_col4;
                let input_limb_5_col5 = triple_xor_64_input[1].low().high().as_m31();
                *row[5] = input_limb_5_col5;
                let input_limb_6_col6 = triple_xor_64_input[1].high().low().as_m31();
                *row[6] = input_limb_6_col6;
                let input_limb_7_col7 = triple_xor_64_input[1].high().high().as_m31();
                *row[7] = input_limb_7_col7;
                let input_limb_8_col8 = triple_xor_64_input[2].low().low().as_m31();
                *row[8] = input_limb_8_col8;
                let input_limb_9_col9 = triple_xor_64_input[2].low().high().as_m31();
                *row[9] = input_limb_9_col9;
                let input_limb_10_col10 = triple_xor_64_input[2].high().low().as_m31();
                *row[10] = input_limb_10_col10;
                let input_limb_11_col11 = triple_xor_64_input[2].high().high().as_m31();
                *row[11] = input_limb_11_col11;

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_0 = ((triple_xor_64_input[0].low().low()) >> (UInt16_8));
                let ms_8_bits_col12 = ms_8_bits_tmp_8eb2a_0.as_m31();
                *row[12] = ms_8_bits_col12;
                let split_16_low_part_size_8_output_tmp_8eb2a_1 = [
                    ((input_limb_0_col0) - ((ms_8_bits_col12) * (M31_256))),
                    ms_8_bits_col12,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_2 = ((triple_xor_64_input[0].low().high()) >> (UInt16_8));
                let ms_8_bits_col13 = ms_8_bits_tmp_8eb2a_2.as_m31();
                *row[13] = ms_8_bits_col13;
                let split_16_low_part_size_8_output_tmp_8eb2a_3 = [
                    ((input_limb_1_col1) - ((ms_8_bits_col13) * (M31_256))),
                    ms_8_bits_col13,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_4 = ((triple_xor_64_input[0].high().low()) >> (UInt16_8));
                let ms_8_bits_col14 = ms_8_bits_tmp_8eb2a_4.as_m31();
                *row[14] = ms_8_bits_col14;
                let split_16_low_part_size_8_output_tmp_8eb2a_5 = [
                    ((input_limb_2_col2) - ((ms_8_bits_col14) * (M31_256))),
                    ms_8_bits_col14,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_6 = ((triple_xor_64_input[0].high().high()) >> (UInt16_8));
                let ms_8_bits_col15 = ms_8_bits_tmp_8eb2a_6.as_m31();
                *row[15] = ms_8_bits_col15;
                let split_16_low_part_size_8_output_tmp_8eb2a_7 = [
                    ((input_limb_3_col3) - ((ms_8_bits_col15) * (M31_256))),
                    ms_8_bits_col15,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_8 = ((triple_xor_64_input[1].low().low()) >> (UInt16_8));
                let ms_8_bits_col16 = ms_8_bits_tmp_8eb2a_8.as_m31();
                *row[16] = ms_8_bits_col16;
                let split_16_low_part_size_8_output_tmp_8eb2a_9 = [
                    ((input_limb_4_col4) - ((ms_8_bits_col16) * (M31_256))),
                    ms_8_bits_col16,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_10 = ((triple_xor_64_input[1].low().high()) >> (UInt16_8));
                let ms_8_bits_col17 = ms_8_bits_tmp_8eb2a_10.as_m31();
                *row[17] = ms_8_bits_col17;
                let split_16_low_part_size_8_output_tmp_8eb2a_11 = [
                    ((input_limb_5_col5) - ((ms_8_bits_col17) * (M31_256))),
                    ms_8_bits_col17,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_12 = ((triple_xor_64_input[1].high().low()) >> (UInt16_8));
                let ms_8_bits_col18 = ms_8_bits_tmp_8eb2a_12.as_m31();
                *row[18] = ms_8_bits_col18;
                let split_16_low_part_size_8_output_tmp_8eb2a_13 = [
                    ((input_limb_6_col6) - ((ms_8_bits_col18) * (M31_256))),
                    ms_8_bits_col18,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_14 = ((triple_xor_64_input[1].high().high()) >> (UInt16_8));
                let ms_8_bits_col19 = ms_8_bits_tmp_8eb2a_14.as_m31();
                *row[19] = ms_8_bits_col19;
                let split_16_low_part_size_8_output_tmp_8eb2a_15 = [
                    ((input_limb_7_col7) - ((ms_8_bits_col19) * (M31_256))),
                    ms_8_bits_col19,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_16 = ((triple_xor_64_input[2].low().low()) >> (UInt16_8));
                let ms_8_bits_col20 = ms_8_bits_tmp_8eb2a_16.as_m31();
                *row[20] = ms_8_bits_col20;
                let split_16_low_part_size_8_output_tmp_8eb2a_17 = [
                    ((input_limb_8_col8) - ((ms_8_bits_col20) * (M31_256))),
                    ms_8_bits_col20,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_18 = ((triple_xor_64_input[2].low().high()) >> (UInt16_8));
                let ms_8_bits_col21 = ms_8_bits_tmp_8eb2a_18.as_m31();
                *row[21] = ms_8_bits_col21;
                let split_16_low_part_size_8_output_tmp_8eb2a_19 = [
                    ((input_limb_9_col9) - ((ms_8_bits_col21) * (M31_256))),
                    ms_8_bits_col21,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_20 = ((triple_xor_64_input[2].high().low()) >> (UInt16_8));
                let ms_8_bits_col22 = ms_8_bits_tmp_8eb2a_20.as_m31();
                *row[22] = ms_8_bits_col22;
                let split_16_low_part_size_8_output_tmp_8eb2a_21 = [
                    ((input_limb_10_col10) - ((ms_8_bits_col22) * (M31_256))),
                    ms_8_bits_col22,
                ];

                // Split 16 Low Part Size 8.

                let ms_8_bits_tmp_8eb2a_22 = ((triple_xor_64_input[2].high().high()) >> (UInt16_8));
                let ms_8_bits_col23 = ms_8_bits_tmp_8eb2a_22.as_m31();
                *row[23] = ms_8_bits_col23;
                let split_16_low_part_size_8_output_tmp_8eb2a_23 = [
                    ((input_limb_11_col11) - ((ms_8_bits_col23) * (M31_256))),
                    ms_8_bits_col23,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_24 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_1[0]))
                        ^ (PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_9[0])));
                let xor_col24 = xor_tmp_8eb2a_24.as_m31();
                *row[24] = xor_col24;
                *sub_component_inputs.verify_bitwise_xor_8[0] = [
                    split_16_low_part_size_8_output_tmp_8eb2a_1[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_9[0],
                    xor_col24,
                ];
                *lookup_data.verify_bitwise_xor_8_0 = [
                    split_16_low_part_size_8_output_tmp_8eb2a_1[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_9[0],
                    xor_col24,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_26 = ((PackedUInt16::from_m31(xor_col24))
                    ^ (PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_17[0])));
                let xor_col25 = xor_tmp_8eb2a_26.as_m31();
                *row[25] = xor_col25;
                *sub_component_inputs.verify_bitwise_xor_8[1] = [
                    xor_col24,
                    split_16_low_part_size_8_output_tmp_8eb2a_17[0],
                    xor_col25,
                ];
                *lookup_data.verify_bitwise_xor_8_1 = [
                    xor_col24,
                    split_16_low_part_size_8_output_tmp_8eb2a_17[0],
                    xor_col25,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_28 = ((PackedUInt16::from_m31(ms_8_bits_col12))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col16)));
                let xor_col26 = xor_tmp_8eb2a_28.as_m31();
                *row[26] = xor_col26;
                *sub_component_inputs.verify_bitwise_xor_8[2] =
                    [ms_8_bits_col12, ms_8_bits_col16, xor_col26];
                *lookup_data.verify_bitwise_xor_8_2 = [ms_8_bits_col12, ms_8_bits_col16, xor_col26];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_30 = ((PackedUInt16::from_m31(xor_col26))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col20)));
                let xor_col27 = xor_tmp_8eb2a_30.as_m31();
                *row[27] = xor_col27;
                *sub_component_inputs.verify_bitwise_xor_8[3] =
                    [xor_col26, ms_8_bits_col20, xor_col27];
                *lookup_data.verify_bitwise_xor_8_3 = [xor_col26, ms_8_bits_col20, xor_col27];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_32 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_3[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_8eb2a_11[0],
                        )));
                let xor_col28 = xor_tmp_8eb2a_32.as_m31();
                *row[28] = xor_col28;
                *sub_component_inputs.verify_bitwise_xor_8[4] = [
                    split_16_low_part_size_8_output_tmp_8eb2a_3[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_11[0],
                    xor_col28,
                ];
                *lookup_data.verify_bitwise_xor_8_4 = [
                    split_16_low_part_size_8_output_tmp_8eb2a_3[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_11[0],
                    xor_col28,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_34 = ((PackedUInt16::from_m31(xor_col28))
                    ^ (PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_19[0])));
                let xor_col29 = xor_tmp_8eb2a_34.as_m31();
                *row[29] = xor_col29;
                *sub_component_inputs.verify_bitwise_xor_8[5] = [
                    xor_col28,
                    split_16_low_part_size_8_output_tmp_8eb2a_19[0],
                    xor_col29,
                ];
                *lookup_data.verify_bitwise_xor_8_5 = [
                    xor_col28,
                    split_16_low_part_size_8_output_tmp_8eb2a_19[0],
                    xor_col29,
                ];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_36 = ((PackedUInt16::from_m31(ms_8_bits_col13))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col17)));
                let xor_col30 = xor_tmp_8eb2a_36.as_m31();
                *row[30] = xor_col30;
                *sub_component_inputs.verify_bitwise_xor_8[6] =
                    [ms_8_bits_col13, ms_8_bits_col17, xor_col30];
                *lookup_data.verify_bitwise_xor_8_6 = [ms_8_bits_col13, ms_8_bits_col17, xor_col30];

                // Bitwise Xor Num Bits 8.

                let xor_tmp_8eb2a_38 = ((PackedUInt16::from_m31(xor_col30))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col21)));
                let xor_col31 = xor_tmp_8eb2a_38.as_m31();
                *row[31] = xor_col31;
                *sub_component_inputs.verify_bitwise_xor_8[7] =
                    [xor_col30, ms_8_bits_col21, xor_col31];
                *lookup_data.verify_bitwise_xor_8_7 = [xor_col30, ms_8_bits_col21, xor_col31];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_40 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_5[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_8eb2a_13[0],
                        )));
                let xor_col32 = xor_tmp_8eb2a_40.as_m31();
                *row[32] = xor_col32;
                *sub_component_inputs.verify_bitwise_xor_8_b[0] = [
                    split_16_low_part_size_8_output_tmp_8eb2a_5[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_13[0],
                    xor_col32,
                ];
                *lookup_data.verify_bitwise_xor_8_b_0 = [
                    split_16_low_part_size_8_output_tmp_8eb2a_5[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_13[0],
                    xor_col32,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_42 = ((PackedUInt16::from_m31(xor_col32))
                    ^ (PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_21[0])));
                let xor_col33 = xor_tmp_8eb2a_42.as_m31();
                *row[33] = xor_col33;
                *sub_component_inputs.verify_bitwise_xor_8_b[1] = [
                    xor_col32,
                    split_16_low_part_size_8_output_tmp_8eb2a_21[0],
                    xor_col33,
                ];
                *lookup_data.verify_bitwise_xor_8_b_1 = [
                    xor_col32,
                    split_16_low_part_size_8_output_tmp_8eb2a_21[0],
                    xor_col33,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_44 = ((PackedUInt16::from_m31(ms_8_bits_col14))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col18)));
                let xor_col34 = xor_tmp_8eb2a_44.as_m31();
                *row[34] = xor_col34;
                *sub_component_inputs.verify_bitwise_xor_8_b[2] =
                    [ms_8_bits_col14, ms_8_bits_col18, xor_col34];
                *lookup_data.verify_bitwise_xor_8_b_2 =
                    [ms_8_bits_col14, ms_8_bits_col18, xor_col34];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_46 = ((PackedUInt16::from_m31(xor_col34))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col22)));
                let xor_col35 = xor_tmp_8eb2a_46.as_m31();
                *row[35] = xor_col35;
                *sub_component_inputs.verify_bitwise_xor_8_b[3] =
                    [xor_col34, ms_8_bits_col22, xor_col35];
                *lookup_data.verify_bitwise_xor_8_b_3 = [xor_col34, ms_8_bits_col22, xor_col35];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_48 =
                    ((PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_7[0]))
                        ^ (PackedUInt16::from_m31(
                            split_16_low_part_size_8_output_tmp_8eb2a_15[0],
                        )));
                let xor_col36 = xor_tmp_8eb2a_48.as_m31();
                *row[36] = xor_col36;
                *sub_component_inputs.verify_bitwise_xor_8_b[4] = [
                    split_16_low_part_size_8_output_tmp_8eb2a_7[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_15[0],
                    xor_col36,
                ];
                *lookup_data.verify_bitwise_xor_8_b_4 = [
                    split_16_low_part_size_8_output_tmp_8eb2a_7[0],
                    split_16_low_part_size_8_output_tmp_8eb2a_15[0],
                    xor_col36,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_50 = ((PackedUInt16::from_m31(xor_col36))
                    ^ (PackedUInt16::from_m31(split_16_low_part_size_8_output_tmp_8eb2a_23[0])));
                let xor_col37 = xor_tmp_8eb2a_50.as_m31();
                *row[37] = xor_col37;
                *sub_component_inputs.verify_bitwise_xor_8_b[5] = [
                    xor_col36,
                    split_16_low_part_size_8_output_tmp_8eb2a_23[0],
                    xor_col37,
                ];
                *lookup_data.verify_bitwise_xor_8_b_5 = [
                    xor_col36,
                    split_16_low_part_size_8_output_tmp_8eb2a_23[0],
                    xor_col37,
                ];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_52 = ((PackedUInt16::from_m31(ms_8_bits_col15))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col19)));
                let xor_col38 = xor_tmp_8eb2a_52.as_m31();
                *row[38] = xor_col38;
                *sub_component_inputs.verify_bitwise_xor_8_b[6] =
                    [ms_8_bits_col15, ms_8_bits_col19, xor_col38];
                *lookup_data.verify_bitwise_xor_8_b_6 =
                    [ms_8_bits_col15, ms_8_bits_col19, xor_col38];

                // Bitwise Xor Num Bits 8 B.

                let xor_tmp_8eb2a_54 = ((PackedUInt16::from_m31(xor_col38))
                    ^ (PackedUInt16::from_m31(ms_8_bits_col23)));
                let xor_col39 = xor_tmp_8eb2a_54.as_m31();
                *row[39] = xor_col39;
                *sub_component_inputs.verify_bitwise_xor_8_b[7] =
                    [xor_col38, ms_8_bits_col23, xor_col39];
                *lookup_data.verify_bitwise_xor_8_b_7 = [xor_col38, ms_8_bits_col23, xor_col39];

                let triple_xor64_output_low_tmp_8eb2a_56 = PackedUInt32::from_limbs([
                    ((xor_col25) + ((xor_col27) * (M31_256))),
                    ((xor_col29) + ((xor_col31) * (M31_256))),
                ]);
                let triple_xor64_output_high_tmp_8eb2a_57 = PackedUInt32::from_limbs([
                    ((xor_col33) + ((xor_col35) * (M31_256))),
                    ((xor_col37) + ((xor_col39) * (M31_256))),
                ]);
                let triple_xor64_output_tmp_8eb2a_58 = PackedUInt64::from_limbs([
                    triple_xor64_output_low_tmp_8eb2a_56.low().as_m31(),
                    triple_xor64_output_low_tmp_8eb2a_56.high().as_m31(),
                    triple_xor64_output_high_tmp_8eb2a_57.low().as_m31(),
                    triple_xor64_output_high_tmp_8eb2a_57.high().as_m31(),
                ]);
                *lookup_data.triple_xor_64_0 = [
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
                    triple_xor64_output_low_tmp_8eb2a_56.low().as_m31(),
                    triple_xor64_output_low_tmp_8eb2a_56.high().as_m31(),
                    triple_xor64_output_high_tmp_8eb2a_57.low().as_m31(),
                    triple_xor64_output_high_tmp_8eb2a_57.high().as_m31(),
                ];
                *row[40] = enabler_col.packed_at(row_index);
            },
        );

    (trace, lookup_data, sub_component_inputs)
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct LookupData {
    triple_xor_64_0: Vec<[PackedM31; 16]>,
    verify_bitwise_xor_8_0: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_1: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_2: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_3: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_4: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_5: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_6: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_7: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_0: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_1: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_2: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_3: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_4: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_5: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_6: Vec<[PackedM31; 3]>,
    verify_bitwise_xor_8_b_7: Vec<[PackedM31; 3]>,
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
        triple_xor_64: &relations::TripleXor64,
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

        // Sum last logup term.
        let mut col_gen = logup_gen.new_col();
        (col_gen.par_iter_mut(), &self.lookup_data.triple_xor_64_0)
            .into_par_iter()
            .enumerate()
            .for_each(|(i, (writer, values))| {
                let denom = triple_xor_64.combine(values);
                writer.write_frac(-PackedQM31::one() * enabler_col.packed_at(i), denom);
            });
        col_gen.finalize_col();

        let (trace, claimed_sum) = logup_gen.finalize_last();
        tree_builder.extend_evals(trace);

        InteractionClaim { claimed_sum }
    }
}
