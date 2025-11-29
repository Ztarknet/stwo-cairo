// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::create_blake_2_b_output_null::CreateBlake2BOutputNull;
use crate::components::subroutines::create_blake_2_b_round_input_d8e0b::CreateBlake2BRoundInputD8E0B;
use crate::components::subroutines::decode_blake_2_b_opcode::DecodeBlake2BOpcode;
use crate::components::subroutines::verify_blake_2_b_word::VerifyBlake2BWord;

pub const N_TRACE_COLUMNS: usize = 319;
pub const RELATION_USES_PER_ROW: [RelationUse; 10] = [
    RelationUse {
        relation_id: "BlakeTwobRound",
        uses: 1,
    },
    RelationUse {
        relation_id: "MemoryAddressToId",
        uses: 20,
    },
    RelationUse {
        relation_id: "MemoryIdToBig",
        uses: 20,
    },
    RelationUse {
        relation_id: "Opcodes",
        uses: 1,
    },
    RelationUse {
        relation_id: "RangeCheck_1",
        uses: 17,
    },
    RelationUse {
        relation_id: "RangeCheck_4_3_6",
        uses: 17,
    },
    RelationUse {
        relation_id: "RangeCheck_7_2_5",
        uses: 17,
    },
    RelationUse {
        relation_id: "TripleXor64",
        uses: 8,
    },
    RelationUse {
        relation_id: "VerifyBitwiseXor_8",
        uses: 8,
    },
    RelationUse {
        relation_id: "VerifyInstruction",
        uses: 1,
    },
];

pub struct Eval {
    pub claim: Claim,
    pub verify_instruction_lookup_elements: relations::VerifyInstruction,
    pub memory_address_to_id_lookup_elements: relations::MemoryAddressToId,
    pub memory_id_to_big_lookup_elements: relations::MemoryIdToBig,
    pub range_check_7_2_5_lookup_elements: relations::RangeCheck_7_2_5,
    pub range_check_4_3_6_lookup_elements: relations::RangeCheck_4_3_6,
    pub range_check_1_lookup_elements: relations::RangeCheck_1,
    pub verify_bitwise_xor_8_lookup_elements: relations::VerifyBitwiseXor_8,
    pub blake_twob_round_lookup_elements: relations::BlakeTwobRound,
    pub triple_xor_64_lookup_elements: relations::TripleXor64,
    pub opcodes_lookup_elements: relations::Opcodes,
}

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize, CairoDeserialize)]
pub struct Claim {
    pub log_size: u32,
}
impl Claim {
    pub fn log_sizes(&self) -> TreeVec<Vec<u32>> {
        let trace_log_sizes = vec![self.log_size; N_TRACE_COLUMNS];
        let interaction_log_sizes = vec![self.log_size; SECURE_EXTENSION_DEGREE * 56];
        TreeVec::new(vec![vec![], trace_log_sizes, interaction_log_sizes])
    }

    pub fn mix_into(&self, channel: &mut impl Channel) {
        channel.mix_u64(self.log_size as u64);
    }
}

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize, CairoDeserialize)]
pub struct InteractionClaim {
    pub claimed_sum: SecureField,
}
impl InteractionClaim {
    pub fn mix_into(&self, channel: &mut impl Channel) {
        channel.mix_felts(&[self.claimed_sum]);
    }
}

pub type Component = FrameworkComponent<Eval>;

impl FrameworkEval for Eval {
    fn log_size(&self) -> u32 {
        self.claim.log_size
    }

    fn max_constraint_log_degree_bound(&self) -> u32 {
        self.log_size() + 1
    }

    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    fn evaluate<E: EvalAtRow>(&self, mut eval: E) -> E {
        let M31_0 = E::F::from(M31::from(0));
        let M31_1 = E::F::from(M31::from(1));
        let M31_11070 = E::F::from(M31::from(11070));
        let M31_12 = E::F::from(M31::from(12));
        let M31_14065 = E::F::from(M31::from(14065));
        let M31_15470 = E::F::from(M31::from(15470));
        let M31_2 = E::F::from(M31::from(2));
        let M31_23520 = E::F::from(M31::from(23520));
        let M31_24349 = E::F::from(M31::from(24349));
        let M31_26764 = E::F::from(M31::from(26764));
        let M31_27145 = E::F::from(M31::from(27145));
        let M31_27679 = E::F::from(M31::from(27679));
        let M31_3 = E::F::from(M31::from(3));
        let M31_33994 = E::F::from(M31::from(33994));
        let M31_39685 = E::F::from(M31::from(39685));
        let M31_4 = E::F::from(M31::from(4));
        let M31_42319 = E::F::from(M31::from(42319));
        let M31_42811 = E::F::from(M31::from(42811));
        let M31_44677 = E::F::from(M31::from(44677));
        let M31_47975 = E::F::from(M31::from(47975));
        let M31_4990 = E::F::from(M31::from(4990));
        let M31_5 = E::F::from(M31::from(5));
        let M31_51464 = E::F::from(M31::from(51464));
        let M31_52505 = E::F::from(M31::from(52505));
        let M31_58983 = E::F::from(M31::from(58983));
        let M31_6 = E::F::from(M31::from(6));
        let M31_62322 = E::F::from(M31::from(62322));
        let M31_62396 = E::F::from(M31::from(62396));
        let M31_62778 = E::F::from(M31::from(62778));
        let M31_63531 = E::F::from(M31::from(63531));
        let M31_65172 = E::F::from(M31::from(65172));
        let M31_7 = E::F::from(M31::from(7));
        let M31_8569 = E::F::from(M31::from(8569));
        let seq = eval.get_preprocessed_column(Seq::new(self.log_size()).id());
        let input_pc_col0 = eval.next_trace_mask();
        let input_ap_col1 = eval.next_trace_mask();
        let input_fp_col2 = eval.next_trace_mask();
        let offset0_col3 = eval.next_trace_mask();
        let offset1_col4 = eval.next_trace_mask();
        let offset2_col5 = eval.next_trace_mask();
        let dst_base_fp_col6 = eval.next_trace_mask();
        let op0_base_fp_col7 = eval.next_trace_mask();
        let op1_base_fp_col8 = eval.next_trace_mask();
        let op1_base_ap_col9 = eval.next_trace_mask();
        let ap_update_add_1_col10 = eval.next_trace_mask();
        let opcode_extension_col11 = eval.next_trace_mask();
        let mem0_base_col12 = eval.next_trace_mask();
        let op0_id_col13 = eval.next_trace_mask();
        let op0_limb_0_col14 = eval.next_trace_mask();
        let op0_limb_1_col15 = eval.next_trace_mask();
        let op0_limb_2_col16 = eval.next_trace_mask();
        let op0_limb_3_col17 = eval.next_trace_mask();
        let partial_limb_msb_col18 = eval.next_trace_mask();
        let mem1_base_col19 = eval.next_trace_mask();
        let op1_id_col20 = eval.next_trace_mask();
        let op1_limb_0_col21 = eval.next_trace_mask();
        let op1_limb_1_col22 = eval.next_trace_mask();
        let op1_limb_2_col23 = eval.next_trace_mask();
        let op1_limb_3_col24 = eval.next_trace_mask();
        let partial_limb_msb_col25 = eval.next_trace_mask();
        let ap_id_col26 = eval.next_trace_mask();
        let ap_limb_0_col27 = eval.next_trace_mask();
        let ap_limb_1_col28 = eval.next_trace_mask();
        let ap_limb_2_col29 = eval.next_trace_mask();
        let ap_limb_3_col30 = eval.next_trace_mask();
        let partial_limb_msb_col31 = eval.next_trace_mask();
        let mem_dst_base_col32 = eval.next_trace_mask();
        let low_16_bits_low_col33 = eval.next_trace_mask();
        let low_16_bits_high_col34 = eval.next_trace_mask();
        let high_16_bits_low_col35 = eval.next_trace_mask();
        let high_16_bits_high_col36 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col37 = eval.next_trace_mask();
        let u16_1_shifted_2_col38 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col39 = eval.next_trace_mask();
        let u16_2_shifted_4_col40 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col41 = eval.next_trace_mask();
        let u16_3_shifted_6_col42 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col43 = eval.next_trace_mask();
        let dst_id_col44 = eval.next_trace_mask();
        let low_16_bits_low_col45 = eval.next_trace_mask();
        let low_16_bits_high_col46 = eval.next_trace_mask();
        let high_16_bits_low_col47 = eval.next_trace_mask();
        let high_16_bits_high_col48 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col49 = eval.next_trace_mask();
        let u16_1_shifted_2_col50 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col51 = eval.next_trace_mask();
        let u16_2_shifted_4_col52 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col53 = eval.next_trace_mask();
        let u16_3_shifted_6_col54 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col55 = eval.next_trace_mask();
        let h_0_id_col56 = eval.next_trace_mask();
        let low_16_bits_low_col57 = eval.next_trace_mask();
        let low_16_bits_high_col58 = eval.next_trace_mask();
        let high_16_bits_low_col59 = eval.next_trace_mask();
        let high_16_bits_high_col60 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col61 = eval.next_trace_mask();
        let u16_1_shifted_2_col62 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col63 = eval.next_trace_mask();
        let u16_2_shifted_4_col64 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col65 = eval.next_trace_mask();
        let u16_3_shifted_6_col66 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col67 = eval.next_trace_mask();
        let h_1_id_col68 = eval.next_trace_mask();
        let low_16_bits_low_col69 = eval.next_trace_mask();
        let low_16_bits_high_col70 = eval.next_trace_mask();
        let high_16_bits_low_col71 = eval.next_trace_mask();
        let high_16_bits_high_col72 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col73 = eval.next_trace_mask();
        let u16_1_shifted_2_col74 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col75 = eval.next_trace_mask();
        let u16_2_shifted_4_col76 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col77 = eval.next_trace_mask();
        let u16_3_shifted_6_col78 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col79 = eval.next_trace_mask();
        let h_2_id_col80 = eval.next_trace_mask();
        let low_16_bits_low_col81 = eval.next_trace_mask();
        let low_16_bits_high_col82 = eval.next_trace_mask();
        let high_16_bits_low_col83 = eval.next_trace_mask();
        let high_16_bits_high_col84 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col85 = eval.next_trace_mask();
        let u16_1_shifted_2_col86 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col87 = eval.next_trace_mask();
        let u16_2_shifted_4_col88 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col89 = eval.next_trace_mask();
        let u16_3_shifted_6_col90 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col91 = eval.next_trace_mask();
        let h_3_id_col92 = eval.next_trace_mask();
        let low_16_bits_low_col93 = eval.next_trace_mask();
        let low_16_bits_high_col94 = eval.next_trace_mask();
        let high_16_bits_low_col95 = eval.next_trace_mask();
        let high_16_bits_high_col96 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col97 = eval.next_trace_mask();
        let u16_1_shifted_2_col98 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col99 = eval.next_trace_mask();
        let u16_2_shifted_4_col100 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col101 = eval.next_trace_mask();
        let u16_3_shifted_6_col102 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col103 = eval.next_trace_mask();
        let h_4_id_col104 = eval.next_trace_mask();
        let low_16_bits_low_col105 = eval.next_trace_mask();
        let low_16_bits_high_col106 = eval.next_trace_mask();
        let high_16_bits_low_col107 = eval.next_trace_mask();
        let high_16_bits_high_col108 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col109 = eval.next_trace_mask();
        let u16_1_shifted_2_col110 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col111 = eval.next_trace_mask();
        let u16_2_shifted_4_col112 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col113 = eval.next_trace_mask();
        let u16_3_shifted_6_col114 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col115 = eval.next_trace_mask();
        let h_5_id_col116 = eval.next_trace_mask();
        let low_16_bits_low_col117 = eval.next_trace_mask();
        let low_16_bits_high_col118 = eval.next_trace_mask();
        let high_16_bits_low_col119 = eval.next_trace_mask();
        let high_16_bits_high_col120 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col121 = eval.next_trace_mask();
        let u16_1_shifted_2_col122 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col123 = eval.next_trace_mask();
        let u16_2_shifted_4_col124 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col125 = eval.next_trace_mask();
        let u16_3_shifted_6_col126 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col127 = eval.next_trace_mask();
        let h_6_id_col128 = eval.next_trace_mask();
        let low_16_bits_low_col129 = eval.next_trace_mask();
        let low_16_bits_high_col130 = eval.next_trace_mask();
        let high_16_bits_low_col131 = eval.next_trace_mask();
        let high_16_bits_high_col132 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col133 = eval.next_trace_mask();
        let u16_1_shifted_2_col134 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col135 = eval.next_trace_mask();
        let u16_2_shifted_4_col136 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col137 = eval.next_trace_mask();
        let u16_3_shifted_6_col138 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col139 = eval.next_trace_mask();
        let h_7_id_col140 = eval.next_trace_mask();
        let ms_8_bits_col141 = eval.next_trace_mask();
        let ms_8_bits_col142 = eval.next_trace_mask();
        let ms_8_bits_col143 = eval.next_trace_mask();
        let ms_8_bits_col144 = eval.next_trace_mask();
        let ms_8_bits_col145 = eval.next_trace_mask();
        let ms_8_bits_col146 = eval.next_trace_mask();
        let ms_8_bits_col147 = eval.next_trace_mask();
        let ms_8_bits_col148 = eval.next_trace_mask();
        let xor_col149 = eval.next_trace_mask();
        let xor_col150 = eval.next_trace_mask();
        let xor_col151 = eval.next_trace_mask();
        let xor_col152 = eval.next_trace_mask();
        let xor_col153 = eval.next_trace_mask();
        let xor_col154 = eval.next_trace_mask();
        let xor_col155 = eval.next_trace_mask();
        let xor_col156 = eval.next_trace_mask();
        let blake_twob_round_output_limb_0_col157 = eval.next_trace_mask();
        let blake_twob_round_output_limb_1_col158 = eval.next_trace_mask();
        let blake_twob_round_output_limb_2_col159 = eval.next_trace_mask();
        let blake_twob_round_output_limb_3_col160 = eval.next_trace_mask();
        let blake_twob_round_output_limb_4_col161 = eval.next_trace_mask();
        let blake_twob_round_output_limb_5_col162 = eval.next_trace_mask();
        let blake_twob_round_output_limb_6_col163 = eval.next_trace_mask();
        let blake_twob_round_output_limb_7_col164 = eval.next_trace_mask();
        let blake_twob_round_output_limb_8_col165 = eval.next_trace_mask();
        let blake_twob_round_output_limb_9_col166 = eval.next_trace_mask();
        let blake_twob_round_output_limb_10_col167 = eval.next_trace_mask();
        let blake_twob_round_output_limb_11_col168 = eval.next_trace_mask();
        let blake_twob_round_output_limb_12_col169 = eval.next_trace_mask();
        let blake_twob_round_output_limb_13_col170 = eval.next_trace_mask();
        let blake_twob_round_output_limb_14_col171 = eval.next_trace_mask();
        let blake_twob_round_output_limb_15_col172 = eval.next_trace_mask();
        let blake_twob_round_output_limb_16_col173 = eval.next_trace_mask();
        let blake_twob_round_output_limb_17_col174 = eval.next_trace_mask();
        let blake_twob_round_output_limb_18_col175 = eval.next_trace_mask();
        let blake_twob_round_output_limb_19_col176 = eval.next_trace_mask();
        let blake_twob_round_output_limb_20_col177 = eval.next_trace_mask();
        let blake_twob_round_output_limb_21_col178 = eval.next_trace_mask();
        let blake_twob_round_output_limb_22_col179 = eval.next_trace_mask();
        let blake_twob_round_output_limb_23_col180 = eval.next_trace_mask();
        let blake_twob_round_output_limb_24_col181 = eval.next_trace_mask();
        let blake_twob_round_output_limb_25_col182 = eval.next_trace_mask();
        let blake_twob_round_output_limb_26_col183 = eval.next_trace_mask();
        let blake_twob_round_output_limb_27_col184 = eval.next_trace_mask();
        let blake_twob_round_output_limb_28_col185 = eval.next_trace_mask();
        let blake_twob_round_output_limb_29_col186 = eval.next_trace_mask();
        let blake_twob_round_output_limb_30_col187 = eval.next_trace_mask();
        let blake_twob_round_output_limb_31_col188 = eval.next_trace_mask();
        let blake_twob_round_output_limb_32_col189 = eval.next_trace_mask();
        let blake_twob_round_output_limb_33_col190 = eval.next_trace_mask();
        let blake_twob_round_output_limb_34_col191 = eval.next_trace_mask();
        let blake_twob_round_output_limb_35_col192 = eval.next_trace_mask();
        let blake_twob_round_output_limb_36_col193 = eval.next_trace_mask();
        let blake_twob_round_output_limb_37_col194 = eval.next_trace_mask();
        let blake_twob_round_output_limb_38_col195 = eval.next_trace_mask();
        let blake_twob_round_output_limb_39_col196 = eval.next_trace_mask();
        let blake_twob_round_output_limb_40_col197 = eval.next_trace_mask();
        let blake_twob_round_output_limb_41_col198 = eval.next_trace_mask();
        let blake_twob_round_output_limb_42_col199 = eval.next_trace_mask();
        let blake_twob_round_output_limb_43_col200 = eval.next_trace_mask();
        let blake_twob_round_output_limb_44_col201 = eval.next_trace_mask();
        let blake_twob_round_output_limb_45_col202 = eval.next_trace_mask();
        let blake_twob_round_output_limb_46_col203 = eval.next_trace_mask();
        let blake_twob_round_output_limb_47_col204 = eval.next_trace_mask();
        let blake_twob_round_output_limb_48_col205 = eval.next_trace_mask();
        let blake_twob_round_output_limb_49_col206 = eval.next_trace_mask();
        let blake_twob_round_output_limb_50_col207 = eval.next_trace_mask();
        let blake_twob_round_output_limb_51_col208 = eval.next_trace_mask();
        let blake_twob_round_output_limb_52_col209 = eval.next_trace_mask();
        let blake_twob_round_output_limb_53_col210 = eval.next_trace_mask();
        let blake_twob_round_output_limb_54_col211 = eval.next_trace_mask();
        let blake_twob_round_output_limb_55_col212 = eval.next_trace_mask();
        let blake_twob_round_output_limb_56_col213 = eval.next_trace_mask();
        let blake_twob_round_output_limb_57_col214 = eval.next_trace_mask();
        let blake_twob_round_output_limb_58_col215 = eval.next_trace_mask();
        let blake_twob_round_output_limb_59_col216 = eval.next_trace_mask();
        let blake_twob_round_output_limb_60_col217 = eval.next_trace_mask();
        let blake_twob_round_output_limb_61_col218 = eval.next_trace_mask();
        let blake_twob_round_output_limb_62_col219 = eval.next_trace_mask();
        let blake_twob_round_output_limb_63_col220 = eval.next_trace_mask();
        let blake_twob_round_output_limb_64_col221 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col222 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col223 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col224 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col225 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col226 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col227 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col228 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col229 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col230 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col231 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col232 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col233 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col234 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col235 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col236 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col237 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col238 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col239 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col240 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col241 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col242 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col243 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col244 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col245 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col246 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col247 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col248 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col249 = eval.next_trace_mask();
        let triple_xor_64_output_limb_0_col250 = eval.next_trace_mask();
        let triple_xor_64_output_limb_1_col251 = eval.next_trace_mask();
        let triple_xor_64_output_limb_2_col252 = eval.next_trace_mask();
        let triple_xor_64_output_limb_3_col253 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col254 = eval.next_trace_mask();
        let u16_1_shifted_2_col255 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col256 = eval.next_trace_mask();
        let u16_2_shifted_4_col257 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col258 = eval.next_trace_mask();
        let u16_3_shifted_6_col259 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col260 = eval.next_trace_mask();
        let new_state_0_id_col261 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col262 = eval.next_trace_mask();
        let u16_1_shifted_2_col263 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col264 = eval.next_trace_mask();
        let u16_2_shifted_4_col265 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col266 = eval.next_trace_mask();
        let u16_3_shifted_6_col267 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col268 = eval.next_trace_mask();
        let new_state_1_id_col269 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col270 = eval.next_trace_mask();
        let u16_1_shifted_2_col271 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col272 = eval.next_trace_mask();
        let u16_2_shifted_4_col273 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col274 = eval.next_trace_mask();
        let u16_3_shifted_6_col275 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col276 = eval.next_trace_mask();
        let new_state_2_id_col277 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col278 = eval.next_trace_mask();
        let u16_1_shifted_2_col279 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col280 = eval.next_trace_mask();
        let u16_2_shifted_4_col281 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col282 = eval.next_trace_mask();
        let u16_3_shifted_6_col283 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col284 = eval.next_trace_mask();
        let new_state_3_id_col285 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col286 = eval.next_trace_mask();
        let u16_1_shifted_2_col287 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col288 = eval.next_trace_mask();
        let u16_2_shifted_4_col289 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col290 = eval.next_trace_mask();
        let u16_3_shifted_6_col291 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col292 = eval.next_trace_mask();
        let new_state_4_id_col293 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col294 = eval.next_trace_mask();
        let u16_1_shifted_2_col295 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col296 = eval.next_trace_mask();
        let u16_2_shifted_4_col297 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col298 = eval.next_trace_mask();
        let u16_3_shifted_6_col299 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col300 = eval.next_trace_mask();
        let new_state_5_id_col301 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col302 = eval.next_trace_mask();
        let u16_1_shifted_2_col303 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col304 = eval.next_trace_mask();
        let u16_2_shifted_4_col305 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col306 = eval.next_trace_mask();
        let u16_3_shifted_6_col307 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col308 = eval.next_trace_mask();
        let new_state_6_id_col309 = eval.next_trace_mask();
        let u16_0_7_ms_bits_col310 = eval.next_trace_mask();
        let u16_1_shifted_2_col311 = eval.next_trace_mask();
        let u16_1_5_ms_bits_col312 = eval.next_trace_mask();
        let u16_2_shifted_4_col313 = eval.next_trace_mask();
        let u16_2_3_ms_bits_col314 = eval.next_trace_mask();
        let u16_3_shifted_6_col315 = eval.next_trace_mask();
        let u16_3_1_ms_bit_col316 = eval.next_trace_mask();
        let new_state_7_id_col317 = eval.next_trace_mask();
        let enabler = eval.next_trace_mask();

        eval.add_constraint(enabler.clone() * enabler.clone() - enabler.clone());

        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [decode_blake_2_b_opcode_output_tmp_b4180_51_limb_0, decode_blake_2_b_opcode_output_tmp_b4180_51_limb_1, decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2, decode_blake_2_b_opcode_output_tmp_b4180_51_limb_8] =
            DecodeBlake2BOpcode::evaluate(
                [
                    input_pc_col0.clone(),
                    input_ap_col1.clone(),
                    input_fp_col2.clone(),
                ],
                offset0_col3.clone(),
                offset1_col4.clone(),
                offset2_col5.clone(),
                dst_base_fp_col6.clone(),
                op0_base_fp_col7.clone(),
                op1_base_fp_col8.clone(),
                op1_base_ap_col9.clone(),
                ap_update_add_1_col10.clone(),
                opcode_extension_col11.clone(),
                mem0_base_col12.clone(),
                op0_id_col13.clone(),
                op0_limb_0_col14.clone(),
                op0_limb_1_col15.clone(),
                op0_limb_2_col16.clone(),
                op0_limb_3_col17.clone(),
                partial_limb_msb_col18.clone(),
                mem1_base_col19.clone(),
                op1_id_col20.clone(),
                op1_limb_0_col21.clone(),
                op1_limb_1_col22.clone(),
                op1_limb_2_col23.clone(),
                op1_limb_3_col24.clone(),
                partial_limb_msb_col25.clone(),
                ap_id_col26.clone(),
                ap_limb_0_col27.clone(),
                ap_limb_1_col28.clone(),
                ap_limb_2_col29.clone(),
                ap_limb_3_col30.clone(),
                partial_limb_msb_col31.clone(),
                mem_dst_base_col32.clone(),
                low_16_bits_low_col33.clone(),
                low_16_bits_high_col34.clone(),
                high_16_bits_low_col35.clone(),
                high_16_bits_high_col36.clone(),
                u16_0_7_ms_bits_col37.clone(),
                u16_1_shifted_2_col38.clone(),
                u16_1_5_ms_bits_col39.clone(),
                u16_2_shifted_4_col40.clone(),
                u16_2_3_ms_bits_col41.clone(),
                u16_3_shifted_6_col42.clone(),
                u16_3_1_ms_bit_col43.clone(),
                dst_id_col44.clone(),
                &self.verify_instruction_lookup_elements,
                &self.memory_address_to_id_lookup_elements,
                &self.memory_id_to_big_lookup_elements,
                &self.range_check_7_2_5_lookup_elements,
                &self.range_check_4_3_6_lookup_elements,
                &self.range_check_1_lookup_elements,
                &mut eval,
            );
        #[allow(clippy::unused_unit)]
        #[allow(unused_variables)]
        let [create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_48, create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_49, create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_50, create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_51, create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_56, create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_57, create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_58, create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_59] =
            CreateBlake2BRoundInputD8E0B::evaluate(
                [
                    decode_blake_2_b_opcode_output_tmp_b4180_51_limb_0.clone(),
                    low_16_bits_low_col33.clone(),
                    low_16_bits_high_col34.clone(),
                    high_16_bits_low_col35.clone(),
                    high_16_bits_high_col36.clone(),
                    decode_blake_2_b_opcode_output_tmp_b4180_51_limb_8.clone(),
                ],
                low_16_bits_low_col45.clone(),
                low_16_bits_high_col46.clone(),
                high_16_bits_low_col47.clone(),
                high_16_bits_high_col48.clone(),
                u16_0_7_ms_bits_col49.clone(),
                u16_1_shifted_2_col50.clone(),
                u16_1_5_ms_bits_col51.clone(),
                u16_2_shifted_4_col52.clone(),
                u16_2_3_ms_bits_col53.clone(),
                u16_3_shifted_6_col54.clone(),
                u16_3_1_ms_bit_col55.clone(),
                h_0_id_col56.clone(),
                low_16_bits_low_col57.clone(),
                low_16_bits_high_col58.clone(),
                high_16_bits_low_col59.clone(),
                high_16_bits_high_col60.clone(),
                u16_0_7_ms_bits_col61.clone(),
                u16_1_shifted_2_col62.clone(),
                u16_1_5_ms_bits_col63.clone(),
                u16_2_shifted_4_col64.clone(),
                u16_2_3_ms_bits_col65.clone(),
                u16_3_shifted_6_col66.clone(),
                u16_3_1_ms_bit_col67.clone(),
                h_1_id_col68.clone(),
                low_16_bits_low_col69.clone(),
                low_16_bits_high_col70.clone(),
                high_16_bits_low_col71.clone(),
                high_16_bits_high_col72.clone(),
                u16_0_7_ms_bits_col73.clone(),
                u16_1_shifted_2_col74.clone(),
                u16_1_5_ms_bits_col75.clone(),
                u16_2_shifted_4_col76.clone(),
                u16_2_3_ms_bits_col77.clone(),
                u16_3_shifted_6_col78.clone(),
                u16_3_1_ms_bit_col79.clone(),
                h_2_id_col80.clone(),
                low_16_bits_low_col81.clone(),
                low_16_bits_high_col82.clone(),
                high_16_bits_low_col83.clone(),
                high_16_bits_high_col84.clone(),
                u16_0_7_ms_bits_col85.clone(),
                u16_1_shifted_2_col86.clone(),
                u16_1_5_ms_bits_col87.clone(),
                u16_2_shifted_4_col88.clone(),
                u16_2_3_ms_bits_col89.clone(),
                u16_3_shifted_6_col90.clone(),
                u16_3_1_ms_bit_col91.clone(),
                h_3_id_col92.clone(),
                low_16_bits_low_col93.clone(),
                low_16_bits_high_col94.clone(),
                high_16_bits_low_col95.clone(),
                high_16_bits_high_col96.clone(),
                u16_0_7_ms_bits_col97.clone(),
                u16_1_shifted_2_col98.clone(),
                u16_1_5_ms_bits_col99.clone(),
                u16_2_shifted_4_col100.clone(),
                u16_2_3_ms_bits_col101.clone(),
                u16_3_shifted_6_col102.clone(),
                u16_3_1_ms_bit_col103.clone(),
                h_4_id_col104.clone(),
                low_16_bits_low_col105.clone(),
                low_16_bits_high_col106.clone(),
                high_16_bits_low_col107.clone(),
                high_16_bits_high_col108.clone(),
                u16_0_7_ms_bits_col109.clone(),
                u16_1_shifted_2_col110.clone(),
                u16_1_5_ms_bits_col111.clone(),
                u16_2_shifted_4_col112.clone(),
                u16_2_3_ms_bits_col113.clone(),
                u16_3_shifted_6_col114.clone(),
                u16_3_1_ms_bit_col115.clone(),
                h_5_id_col116.clone(),
                low_16_bits_low_col117.clone(),
                low_16_bits_high_col118.clone(),
                high_16_bits_low_col119.clone(),
                high_16_bits_high_col120.clone(),
                u16_0_7_ms_bits_col121.clone(),
                u16_1_shifted_2_col122.clone(),
                u16_1_5_ms_bits_col123.clone(),
                u16_2_shifted_4_col124.clone(),
                u16_2_3_ms_bits_col125.clone(),
                u16_3_shifted_6_col126.clone(),
                u16_3_1_ms_bit_col127.clone(),
                h_6_id_col128.clone(),
                low_16_bits_low_col129.clone(),
                low_16_bits_high_col130.clone(),
                high_16_bits_low_col131.clone(),
                high_16_bits_high_col132.clone(),
                u16_0_7_ms_bits_col133.clone(),
                u16_1_shifted_2_col134.clone(),
                u16_1_5_ms_bits_col135.clone(),
                u16_2_shifted_4_col136.clone(),
                u16_2_3_ms_bits_col137.clone(),
                u16_3_shifted_6_col138.clone(),
                u16_3_1_ms_bit_col139.clone(),
                h_7_id_col140.clone(),
                ms_8_bits_col141.clone(),
                ms_8_bits_col142.clone(),
                ms_8_bits_col143.clone(),
                ms_8_bits_col144.clone(),
                ms_8_bits_col145.clone(),
                ms_8_bits_col146.clone(),
                ms_8_bits_col147.clone(),
                ms_8_bits_col148.clone(),
                xor_col149.clone(),
                xor_col150.clone(),
                xor_col151.clone(),
                xor_col152.clone(),
                xor_col153.clone(),
                xor_col154.clone(),
                xor_col155.clone(),
                xor_col156.clone(),
                &self.range_check_7_2_5_lookup_elements,
                &self.range_check_4_3_6_lookup_elements,
                &self.range_check_1_lookup_elements,
                &self.memory_address_to_id_lookup_elements,
                &self.memory_id_to_big_lookup_elements,
                &self.verify_bitwise_xor_8_lookup_elements,
                &mut eval,
            );
        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_round_lookup_elements,
            -E::EF::one(),
            &[
                seq.clone(),
                M31_0.clone(),
                low_16_bits_low_col45.clone(),
                low_16_bits_high_col46.clone(),
                high_16_bits_low_col47.clone(),
                high_16_bits_high_col48.clone(),
                low_16_bits_low_col57.clone(),
                low_16_bits_high_col58.clone(),
                high_16_bits_low_col59.clone(),
                high_16_bits_high_col60.clone(),
                low_16_bits_low_col69.clone(),
                low_16_bits_high_col70.clone(),
                high_16_bits_low_col71.clone(),
                high_16_bits_high_col72.clone(),
                low_16_bits_low_col81.clone(),
                low_16_bits_high_col82.clone(),
                high_16_bits_low_col83.clone(),
                high_16_bits_high_col84.clone(),
                low_16_bits_low_col93.clone(),
                low_16_bits_high_col94.clone(),
                high_16_bits_low_col95.clone(),
                high_16_bits_high_col96.clone(),
                low_16_bits_low_col105.clone(),
                low_16_bits_high_col106.clone(),
                high_16_bits_low_col107.clone(),
                high_16_bits_high_col108.clone(),
                low_16_bits_low_col117.clone(),
                low_16_bits_high_col118.clone(),
                high_16_bits_low_col119.clone(),
                high_16_bits_high_col120.clone(),
                low_16_bits_low_col129.clone(),
                low_16_bits_high_col130.clone(),
                high_16_bits_low_col131.clone(),
                high_16_bits_high_col132.clone(),
                M31_51464.clone(),
                M31_62396.clone(),
                M31_58983.clone(),
                M31_27145.clone(),
                M31_42811.clone(),
                M31_33994.clone(),
                M31_44677.clone(),
                M31_47975.clone(),
                M31_63531.clone(),
                M31_65172.clone(),
                M31_62322.clone(),
                M31_15470.clone(),
                M31_14065.clone(),
                M31_24349.clone(),
                M31_62778.clone(),
                M31_42319.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_48.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_49.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_50.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_51.clone(),
                M31_27679.clone(),
                M31_11070.clone(),
                M31_26764.clone(),
                M31_39685.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_56.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_57.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_58.clone(),
                create_blake_2_b_round_input_d8e0b_output_tmp_b4180_239_limb_59.clone(),
                M31_8569.clone(),
                M31_4990.clone(),
                M31_52505.clone(),
                M31_23520.clone(),
                decode_blake_2_b_opcode_output_tmp_b4180_51_limb_1.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_round_lookup_elements,
            E::EF::one(),
            &[
                seq.clone(),
                M31_12.clone(),
                blake_twob_round_output_limb_0_col157.clone(),
                blake_twob_round_output_limb_1_col158.clone(),
                blake_twob_round_output_limb_2_col159.clone(),
                blake_twob_round_output_limb_3_col160.clone(),
                blake_twob_round_output_limb_4_col161.clone(),
                blake_twob_round_output_limb_5_col162.clone(),
                blake_twob_round_output_limb_6_col163.clone(),
                blake_twob_round_output_limb_7_col164.clone(),
                blake_twob_round_output_limb_8_col165.clone(),
                blake_twob_round_output_limb_9_col166.clone(),
                blake_twob_round_output_limb_10_col167.clone(),
                blake_twob_round_output_limb_11_col168.clone(),
                blake_twob_round_output_limb_12_col169.clone(),
                blake_twob_round_output_limb_13_col170.clone(),
                blake_twob_round_output_limb_14_col171.clone(),
                blake_twob_round_output_limb_15_col172.clone(),
                blake_twob_round_output_limb_16_col173.clone(),
                blake_twob_round_output_limb_17_col174.clone(),
                blake_twob_round_output_limb_18_col175.clone(),
                blake_twob_round_output_limb_19_col176.clone(),
                blake_twob_round_output_limb_20_col177.clone(),
                blake_twob_round_output_limb_21_col178.clone(),
                blake_twob_round_output_limb_22_col179.clone(),
                blake_twob_round_output_limb_23_col180.clone(),
                blake_twob_round_output_limb_24_col181.clone(),
                blake_twob_round_output_limb_25_col182.clone(),
                blake_twob_round_output_limb_26_col183.clone(),
                blake_twob_round_output_limb_27_col184.clone(),
                blake_twob_round_output_limb_28_col185.clone(),
                blake_twob_round_output_limb_29_col186.clone(),
                blake_twob_round_output_limb_30_col187.clone(),
                blake_twob_round_output_limb_31_col188.clone(),
                blake_twob_round_output_limb_32_col189.clone(),
                blake_twob_round_output_limb_33_col190.clone(),
                blake_twob_round_output_limb_34_col191.clone(),
                blake_twob_round_output_limb_35_col192.clone(),
                blake_twob_round_output_limb_36_col193.clone(),
                blake_twob_round_output_limb_37_col194.clone(),
                blake_twob_round_output_limb_38_col195.clone(),
                blake_twob_round_output_limb_39_col196.clone(),
                blake_twob_round_output_limb_40_col197.clone(),
                blake_twob_round_output_limb_41_col198.clone(),
                blake_twob_round_output_limb_42_col199.clone(),
                blake_twob_round_output_limb_43_col200.clone(),
                blake_twob_round_output_limb_44_col201.clone(),
                blake_twob_round_output_limb_45_col202.clone(),
                blake_twob_round_output_limb_46_col203.clone(),
                blake_twob_round_output_limb_47_col204.clone(),
                blake_twob_round_output_limb_48_col205.clone(),
                blake_twob_round_output_limb_49_col206.clone(),
                blake_twob_round_output_limb_50_col207.clone(),
                blake_twob_round_output_limb_51_col208.clone(),
                blake_twob_round_output_limb_52_col209.clone(),
                blake_twob_round_output_limb_53_col210.clone(),
                blake_twob_round_output_limb_54_col211.clone(),
                blake_twob_round_output_limb_55_col212.clone(),
                blake_twob_round_output_limb_56_col213.clone(),
                blake_twob_round_output_limb_57_col214.clone(),
                blake_twob_round_output_limb_58_col215.clone(),
                blake_twob_round_output_limb_59_col216.clone(),
                blake_twob_round_output_limb_60_col217.clone(),
                blake_twob_round_output_limb_61_col218.clone(),
                blake_twob_round_output_limb_62_col219.clone(),
                blake_twob_round_output_limb_63_col220.clone(),
                blake_twob_round_output_limb_64_col221.clone(),
            ],
        ));

        CreateBlake2BOutputNull::evaluate(
            [
                low_16_bits_low_col45.clone(),
                low_16_bits_high_col46.clone(),
                high_16_bits_low_col47.clone(),
                high_16_bits_high_col48.clone(),
                low_16_bits_low_col57.clone(),
                low_16_bits_high_col58.clone(),
                high_16_bits_low_col59.clone(),
                high_16_bits_high_col60.clone(),
                low_16_bits_low_col69.clone(),
                low_16_bits_high_col70.clone(),
                high_16_bits_low_col71.clone(),
                high_16_bits_high_col72.clone(),
                low_16_bits_low_col81.clone(),
                low_16_bits_high_col82.clone(),
                high_16_bits_low_col83.clone(),
                high_16_bits_high_col84.clone(),
                low_16_bits_low_col93.clone(),
                low_16_bits_high_col94.clone(),
                high_16_bits_low_col95.clone(),
                high_16_bits_high_col96.clone(),
                low_16_bits_low_col105.clone(),
                low_16_bits_high_col106.clone(),
                high_16_bits_low_col107.clone(),
                high_16_bits_high_col108.clone(),
                low_16_bits_low_col117.clone(),
                low_16_bits_high_col118.clone(),
                high_16_bits_low_col119.clone(),
                high_16_bits_high_col120.clone(),
                low_16_bits_low_col129.clone(),
                low_16_bits_high_col130.clone(),
                high_16_bits_low_col131.clone(),
                high_16_bits_high_col132.clone(),
                blake_twob_round_output_limb_0_col157.clone(),
                blake_twob_round_output_limb_1_col158.clone(),
                blake_twob_round_output_limb_2_col159.clone(),
                blake_twob_round_output_limb_3_col160.clone(),
                blake_twob_round_output_limb_4_col161.clone(),
                blake_twob_round_output_limb_5_col162.clone(),
                blake_twob_round_output_limb_6_col163.clone(),
                blake_twob_round_output_limb_7_col164.clone(),
                blake_twob_round_output_limb_8_col165.clone(),
                blake_twob_round_output_limb_9_col166.clone(),
                blake_twob_round_output_limb_10_col167.clone(),
                blake_twob_round_output_limb_11_col168.clone(),
                blake_twob_round_output_limb_12_col169.clone(),
                blake_twob_round_output_limb_13_col170.clone(),
                blake_twob_round_output_limb_14_col171.clone(),
                blake_twob_round_output_limb_15_col172.clone(),
                blake_twob_round_output_limb_16_col173.clone(),
                blake_twob_round_output_limb_17_col174.clone(),
                blake_twob_round_output_limb_18_col175.clone(),
                blake_twob_round_output_limb_19_col176.clone(),
                blake_twob_round_output_limb_20_col177.clone(),
                blake_twob_round_output_limb_21_col178.clone(),
                blake_twob_round_output_limb_22_col179.clone(),
                blake_twob_round_output_limb_23_col180.clone(),
                blake_twob_round_output_limb_24_col181.clone(),
                blake_twob_round_output_limb_25_col182.clone(),
                blake_twob_round_output_limb_26_col183.clone(),
                blake_twob_round_output_limb_27_col184.clone(),
                blake_twob_round_output_limb_28_col185.clone(),
                blake_twob_round_output_limb_29_col186.clone(),
                blake_twob_round_output_limb_30_col187.clone(),
                blake_twob_round_output_limb_31_col188.clone(),
                blake_twob_round_output_limb_32_col189.clone(),
                blake_twob_round_output_limb_33_col190.clone(),
                blake_twob_round_output_limb_34_col191.clone(),
                blake_twob_round_output_limb_35_col192.clone(),
                blake_twob_round_output_limb_36_col193.clone(),
                blake_twob_round_output_limb_37_col194.clone(),
                blake_twob_round_output_limb_38_col195.clone(),
                blake_twob_round_output_limb_39_col196.clone(),
                blake_twob_round_output_limb_40_col197.clone(),
                blake_twob_round_output_limb_41_col198.clone(),
                blake_twob_round_output_limb_42_col199.clone(),
                blake_twob_round_output_limb_43_col200.clone(),
                blake_twob_round_output_limb_44_col201.clone(),
                blake_twob_round_output_limb_45_col202.clone(),
                blake_twob_round_output_limb_46_col203.clone(),
                blake_twob_round_output_limb_47_col204.clone(),
                blake_twob_round_output_limb_48_col205.clone(),
                blake_twob_round_output_limb_49_col206.clone(),
                blake_twob_round_output_limb_50_col207.clone(),
                blake_twob_round_output_limb_51_col208.clone(),
                blake_twob_round_output_limb_52_col209.clone(),
                blake_twob_round_output_limb_53_col210.clone(),
                blake_twob_round_output_limb_54_col211.clone(),
                blake_twob_round_output_limb_55_col212.clone(),
                blake_twob_round_output_limb_56_col213.clone(),
                blake_twob_round_output_limb_57_col214.clone(),
                blake_twob_round_output_limb_58_col215.clone(),
                blake_twob_round_output_limb_59_col216.clone(),
                blake_twob_round_output_limb_60_col217.clone(),
                blake_twob_round_output_limb_61_col218.clone(),
                blake_twob_round_output_limb_62_col219.clone(),
                blake_twob_round_output_limb_63_col220.clone(),
            ],
            triple_xor_64_output_limb_0_col222.clone(),
            triple_xor_64_output_limb_1_col223.clone(),
            triple_xor_64_output_limb_2_col224.clone(),
            triple_xor_64_output_limb_3_col225.clone(),
            triple_xor_64_output_limb_0_col226.clone(),
            triple_xor_64_output_limb_1_col227.clone(),
            triple_xor_64_output_limb_2_col228.clone(),
            triple_xor_64_output_limb_3_col229.clone(),
            triple_xor_64_output_limb_0_col230.clone(),
            triple_xor_64_output_limb_1_col231.clone(),
            triple_xor_64_output_limb_2_col232.clone(),
            triple_xor_64_output_limb_3_col233.clone(),
            triple_xor_64_output_limb_0_col234.clone(),
            triple_xor_64_output_limb_1_col235.clone(),
            triple_xor_64_output_limb_2_col236.clone(),
            triple_xor_64_output_limb_3_col237.clone(),
            triple_xor_64_output_limb_0_col238.clone(),
            triple_xor_64_output_limb_1_col239.clone(),
            triple_xor_64_output_limb_2_col240.clone(),
            triple_xor_64_output_limb_3_col241.clone(),
            triple_xor_64_output_limb_0_col242.clone(),
            triple_xor_64_output_limb_1_col243.clone(),
            triple_xor_64_output_limb_2_col244.clone(),
            triple_xor_64_output_limb_3_col245.clone(),
            triple_xor_64_output_limb_0_col246.clone(),
            triple_xor_64_output_limb_1_col247.clone(),
            triple_xor_64_output_limb_2_col248.clone(),
            triple_xor_64_output_limb_3_col249.clone(),
            triple_xor_64_output_limb_0_col250.clone(),
            triple_xor_64_output_limb_1_col251.clone(),
            triple_xor_64_output_limb_2_col252.clone(),
            triple_xor_64_output_limb_3_col253.clone(),
            &self.triple_xor_64_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone(),
                triple_xor_64_output_limb_0_col222.clone(),
                triple_xor_64_output_limb_1_col223.clone(),
                triple_xor_64_output_limb_2_col224.clone(),
                triple_xor_64_output_limb_3_col225.clone(),
            ],
            u16_0_7_ms_bits_col254.clone(),
            u16_1_shifted_2_col255.clone(),
            u16_1_5_ms_bits_col256.clone(),
            u16_2_shifted_4_col257.clone(),
            u16_2_3_ms_bits_col258.clone(),
            u16_3_shifted_6_col259.clone(),
            u16_3_1_ms_bit_col260.clone(),
            new_state_0_id_col261.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                (decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone() + M31_1.clone()),
                triple_xor_64_output_limb_0_col226.clone(),
                triple_xor_64_output_limb_1_col227.clone(),
                triple_xor_64_output_limb_2_col228.clone(),
                triple_xor_64_output_limb_3_col229.clone(),
            ],
            u16_0_7_ms_bits_col262.clone(),
            u16_1_shifted_2_col263.clone(),
            u16_1_5_ms_bits_col264.clone(),
            u16_2_shifted_4_col265.clone(),
            u16_2_3_ms_bits_col266.clone(),
            u16_3_shifted_6_col267.clone(),
            u16_3_1_ms_bit_col268.clone(),
            new_state_1_id_col269.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                (decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone() + M31_2.clone()),
                triple_xor_64_output_limb_0_col230.clone(),
                triple_xor_64_output_limb_1_col231.clone(),
                triple_xor_64_output_limb_2_col232.clone(),
                triple_xor_64_output_limb_3_col233.clone(),
            ],
            u16_0_7_ms_bits_col270.clone(),
            u16_1_shifted_2_col271.clone(),
            u16_1_5_ms_bits_col272.clone(),
            u16_2_shifted_4_col273.clone(),
            u16_2_3_ms_bits_col274.clone(),
            u16_3_shifted_6_col275.clone(),
            u16_3_1_ms_bit_col276.clone(),
            new_state_2_id_col277.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                (decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone() + M31_3.clone()),
                triple_xor_64_output_limb_0_col234.clone(),
                triple_xor_64_output_limb_1_col235.clone(),
                triple_xor_64_output_limb_2_col236.clone(),
                triple_xor_64_output_limb_3_col237.clone(),
            ],
            u16_0_7_ms_bits_col278.clone(),
            u16_1_shifted_2_col279.clone(),
            u16_1_5_ms_bits_col280.clone(),
            u16_2_shifted_4_col281.clone(),
            u16_2_3_ms_bits_col282.clone(),
            u16_3_shifted_6_col283.clone(),
            u16_3_1_ms_bit_col284.clone(),
            new_state_3_id_col285.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                (decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone() + M31_4.clone()),
                triple_xor_64_output_limb_0_col238.clone(),
                triple_xor_64_output_limb_1_col239.clone(),
                triple_xor_64_output_limb_2_col240.clone(),
                triple_xor_64_output_limb_3_col241.clone(),
            ],
            u16_0_7_ms_bits_col286.clone(),
            u16_1_shifted_2_col287.clone(),
            u16_1_5_ms_bits_col288.clone(),
            u16_2_shifted_4_col289.clone(),
            u16_2_3_ms_bits_col290.clone(),
            u16_3_shifted_6_col291.clone(),
            u16_3_1_ms_bit_col292.clone(),
            new_state_4_id_col293.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                (decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone() + M31_5.clone()),
                triple_xor_64_output_limb_0_col242.clone(),
                triple_xor_64_output_limb_1_col243.clone(),
                triple_xor_64_output_limb_2_col244.clone(),
                triple_xor_64_output_limb_3_col245.clone(),
            ],
            u16_0_7_ms_bits_col294.clone(),
            u16_1_shifted_2_col295.clone(),
            u16_1_5_ms_bits_col296.clone(),
            u16_2_shifted_4_col297.clone(),
            u16_2_3_ms_bits_col298.clone(),
            u16_3_shifted_6_col299.clone(),
            u16_3_1_ms_bit_col300.clone(),
            new_state_5_id_col301.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                (decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone() + M31_6.clone()),
                triple_xor_64_output_limb_0_col246.clone(),
                triple_xor_64_output_limb_1_col247.clone(),
                triple_xor_64_output_limb_2_col248.clone(),
                triple_xor_64_output_limb_3_col249.clone(),
            ],
            u16_0_7_ms_bits_col302.clone(),
            u16_1_shifted_2_col303.clone(),
            u16_1_5_ms_bits_col304.clone(),
            u16_2_shifted_4_col305.clone(),
            u16_2_3_ms_bits_col306.clone(),
            u16_3_shifted_6_col307.clone(),
            u16_3_1_ms_bit_col308.clone(),
            new_state_6_id_col309.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        VerifyBlake2BWord::evaluate(
            [
                (decode_blake_2_b_opcode_output_tmp_b4180_51_limb_2.clone() + M31_7.clone()),
                triple_xor_64_output_limb_0_col250.clone(),
                triple_xor_64_output_limb_1_col251.clone(),
                triple_xor_64_output_limb_2_col252.clone(),
                triple_xor_64_output_limb_3_col253.clone(),
            ],
            u16_0_7_ms_bits_col310.clone(),
            u16_1_shifted_2_col311.clone(),
            u16_1_5_ms_bits_col312.clone(),
            u16_2_shifted_4_col313.clone(),
            u16_2_3_ms_bits_col314.clone(),
            u16_3_shifted_6_col315.clone(),
            u16_3_1_ms_bit_col316.clone(),
            new_state_7_id_col317.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.range_check_4_3_6_lookup_elements,
            &self.range_check_1_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        eval.add_to_relation(RelationEntry::new(
            &self.opcodes_lookup_elements,
            E::EF::from(enabler.clone()),
            &[
                input_pc_col0.clone(),
                input_ap_col1.clone(),
                input_fp_col2.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.opcodes_lookup_elements,
            -E::EF::from(enabler.clone()),
            &[
                (input_pc_col0.clone() + M31_1.clone()),
                (input_ap_col1.clone() + ap_update_add_1_col10.clone()),
                input_fp_col2.clone(),
            ],
        ));

        eval.finalize_logup_in_pairs();
        eval
    }
}

#[cfg(test)]
mod tests {
    use num_traits::Zero;
    use rand::rngs::SmallRng;
    use rand::{Rng, SeedableRng};
    use stwo::core::fields::qm31::QM31;
    use stwo_constraint_framework::expr::ExprEvaluator;

    use super::*;
    use crate::components::constraints_regression_test_values::BLAKE_2_B_COMPRESS_OPCODE_B_4180;

    #[test]
    fn blake_2_b_compress_opcode_b4180_constraints_regression() {
        let mut rng = SmallRng::seed_from_u64(0);
        let eval = Eval {
            claim: Claim { log_size: 4 },
            verify_instruction_lookup_elements: relations::VerifyInstruction::dummy(),
            memory_address_to_id_lookup_elements: relations::MemoryAddressToId::dummy(),
            memory_id_to_big_lookup_elements: relations::MemoryIdToBig::dummy(),
            range_check_7_2_5_lookup_elements: relations::RangeCheck_7_2_5::dummy(),
            range_check_4_3_6_lookup_elements: relations::RangeCheck_4_3_6::dummy(),
            range_check_1_lookup_elements: relations::RangeCheck_1::dummy(),
            verify_bitwise_xor_8_lookup_elements: relations::VerifyBitwiseXor_8::dummy(),
            blake_twob_round_lookup_elements: relations::BlakeTwobRound::dummy(),
            triple_xor_64_lookup_elements: relations::TripleXor64::dummy(),
            opcodes_lookup_elements: relations::Opcodes::dummy(),
        };
        let expr_eval = eval.evaluate(ExprEvaluator::new());
        let assignment = expr_eval.random_assignment();

        let mut sum = QM31::zero();
        for c in expr_eval.constraints {
            sum += c.assign(&assignment) * rng.gen::<QM31>();
        }

        assert_eq!(sum, BLAKE_2_B_COMPRESS_OPCODE_B_4180);
    }
}
