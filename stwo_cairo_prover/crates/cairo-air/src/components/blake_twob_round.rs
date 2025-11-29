// This file was created by the AIR team.

use crate::components::prelude::*;
use crate::components::subroutines::read_blake_2_b_word::ReadBlake2BWord;

pub const N_TRACE_COLUMNS: usize = 404;
pub const RELATION_USES_PER_ROW: [RelationUse; 6] = [
    RelationUse {
        relation_id: "BlakeTwobG",
        uses: 8,
    },
    RelationUse {
        relation_id: "BlakeTwobRound",
        uses: 1,
    },
    RelationUse {
        relation_id: "BlakeTwobRoundSigma",
        uses: 1,
    },
    RelationUse {
        relation_id: "MemoryAddressToId",
        uses: 32,
    },
    RelationUse {
        relation_id: "MemoryIdToBig",
        uses: 32,
    },
    RelationUse {
        relation_id: "RangeCheck_7_2_5",
        uses: 32,
    },
];

pub struct Eval {
    pub claim: Claim,
    pub blake_twob_round_sigma_lookup_elements: relations::BlakeTwobRoundSigma,
    pub range_check_7_2_5_lookup_elements: relations::RangeCheck_7_2_5,
    pub memory_address_to_id_lookup_elements: relations::MemoryAddressToId,
    pub memory_id_to_big_lookup_elements: relations::MemoryIdToBig,
    pub blake_twob_g_lookup_elements: relations::BlakeTwobG,
    pub blake_twob_round_lookup_elements: relations::BlakeTwobRound,
}

#[derive(Copy, Clone, Serialize, Deserialize, CairoSerialize, CairoDeserialize)]
pub struct Claim {
    pub log_size: u32,
}
impl Claim {
    pub fn log_sizes(&self) -> TreeVec<Vec<u32>> {
        let trace_log_sizes = vec![self.log_size; N_TRACE_COLUMNS];
        let interaction_log_sizes = vec![self.log_size; SECURE_EXTENSION_DEGREE * 54];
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
        let M31_1 = E::F::from(M31::from(1));
        let M31_2 = E::F::from(M31::from(2));
        let input_limb_0_col0 = eval.next_trace_mask();
        let input_limb_1_col1 = eval.next_trace_mask();
        let input_limb_2_col2 = eval.next_trace_mask();
        let input_limb_3_col3 = eval.next_trace_mask();
        let input_limb_4_col4 = eval.next_trace_mask();
        let input_limb_5_col5 = eval.next_trace_mask();
        let input_limb_6_col6 = eval.next_trace_mask();
        let input_limb_7_col7 = eval.next_trace_mask();
        let input_limb_8_col8 = eval.next_trace_mask();
        let input_limb_9_col9 = eval.next_trace_mask();
        let input_limb_10_col10 = eval.next_trace_mask();
        let input_limb_11_col11 = eval.next_trace_mask();
        let input_limb_12_col12 = eval.next_trace_mask();
        let input_limb_13_col13 = eval.next_trace_mask();
        let input_limb_14_col14 = eval.next_trace_mask();
        let input_limb_15_col15 = eval.next_trace_mask();
        let input_limb_16_col16 = eval.next_trace_mask();
        let input_limb_17_col17 = eval.next_trace_mask();
        let input_limb_18_col18 = eval.next_trace_mask();
        let input_limb_19_col19 = eval.next_trace_mask();
        let input_limb_20_col20 = eval.next_trace_mask();
        let input_limb_21_col21 = eval.next_trace_mask();
        let input_limb_22_col22 = eval.next_trace_mask();
        let input_limb_23_col23 = eval.next_trace_mask();
        let input_limb_24_col24 = eval.next_trace_mask();
        let input_limb_25_col25 = eval.next_trace_mask();
        let input_limb_26_col26 = eval.next_trace_mask();
        let input_limb_27_col27 = eval.next_trace_mask();
        let input_limb_28_col28 = eval.next_trace_mask();
        let input_limb_29_col29 = eval.next_trace_mask();
        let input_limb_30_col30 = eval.next_trace_mask();
        let input_limb_31_col31 = eval.next_trace_mask();
        let input_limb_32_col32 = eval.next_trace_mask();
        let input_limb_33_col33 = eval.next_trace_mask();
        let input_limb_34_col34 = eval.next_trace_mask();
        let input_limb_35_col35 = eval.next_trace_mask();
        let input_limb_36_col36 = eval.next_trace_mask();
        let input_limb_37_col37 = eval.next_trace_mask();
        let input_limb_38_col38 = eval.next_trace_mask();
        let input_limb_39_col39 = eval.next_trace_mask();
        let input_limb_40_col40 = eval.next_trace_mask();
        let input_limb_41_col41 = eval.next_trace_mask();
        let input_limb_42_col42 = eval.next_trace_mask();
        let input_limb_43_col43 = eval.next_trace_mask();
        let input_limb_44_col44 = eval.next_trace_mask();
        let input_limb_45_col45 = eval.next_trace_mask();
        let input_limb_46_col46 = eval.next_trace_mask();
        let input_limb_47_col47 = eval.next_trace_mask();
        let input_limb_48_col48 = eval.next_trace_mask();
        let input_limb_49_col49 = eval.next_trace_mask();
        let input_limb_50_col50 = eval.next_trace_mask();
        let input_limb_51_col51 = eval.next_trace_mask();
        let input_limb_52_col52 = eval.next_trace_mask();
        let input_limb_53_col53 = eval.next_trace_mask();
        let input_limb_54_col54 = eval.next_trace_mask();
        let input_limb_55_col55 = eval.next_trace_mask();
        let input_limb_56_col56 = eval.next_trace_mask();
        let input_limb_57_col57 = eval.next_trace_mask();
        let input_limb_58_col58 = eval.next_trace_mask();
        let input_limb_59_col59 = eval.next_trace_mask();
        let input_limb_60_col60 = eval.next_trace_mask();
        let input_limb_61_col61 = eval.next_trace_mask();
        let input_limb_62_col62 = eval.next_trace_mask();
        let input_limb_63_col63 = eval.next_trace_mask();
        let input_limb_64_col64 = eval.next_trace_mask();
        let input_limb_65_col65 = eval.next_trace_mask();
        let input_limb_66_col66 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_0_col67 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_1_col68 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_2_col69 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_3_col70 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_4_col71 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_5_col72 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_6_col73 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_7_col74 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_8_col75 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_9_col76 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_10_col77 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_11_col78 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_12_col79 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_13_col80 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_14_col81 = eval.next_trace_mask();
        let blake_twob_round_sigma_output_limb_15_col82 = eval.next_trace_mask();
        let low_16_bits_low_col83 = eval.next_trace_mask();
        let low_16_bits_high_col84 = eval.next_trace_mask();
        let high_16_bits_low_col85 = eval.next_trace_mask();
        let high_16_bits_high_col86 = eval.next_trace_mask();
        let low_7_ms_bits_col87 = eval.next_trace_mask();
        let high_14_ms_bits_col88 = eval.next_trace_mask();
        let high_5_ms_bits_col89 = eval.next_trace_mask();
        let message_word_0_id_col90 = eval.next_trace_mask();
        let low_7_ms_bits_col91 = eval.next_trace_mask();
        let high_14_ms_bits_col92 = eval.next_trace_mask();
        let high_5_ms_bits_col93 = eval.next_trace_mask();
        let blake2b_word_high_id_col94 = eval.next_trace_mask();
        let low_16_bits_low_col95 = eval.next_trace_mask();
        let low_16_bits_high_col96 = eval.next_trace_mask();
        let high_16_bits_low_col97 = eval.next_trace_mask();
        let high_16_bits_high_col98 = eval.next_trace_mask();
        let low_7_ms_bits_col99 = eval.next_trace_mask();
        let high_14_ms_bits_col100 = eval.next_trace_mask();
        let high_5_ms_bits_col101 = eval.next_trace_mask();
        let message_word_1_id_col102 = eval.next_trace_mask();
        let low_7_ms_bits_col103 = eval.next_trace_mask();
        let high_14_ms_bits_col104 = eval.next_trace_mask();
        let high_5_ms_bits_col105 = eval.next_trace_mask();
        let blake2b_word_high_id_col106 = eval.next_trace_mask();
        let low_16_bits_low_col107 = eval.next_trace_mask();
        let low_16_bits_high_col108 = eval.next_trace_mask();
        let high_16_bits_low_col109 = eval.next_trace_mask();
        let high_16_bits_high_col110 = eval.next_trace_mask();
        let low_7_ms_bits_col111 = eval.next_trace_mask();
        let high_14_ms_bits_col112 = eval.next_trace_mask();
        let high_5_ms_bits_col113 = eval.next_trace_mask();
        let message_word_2_id_col114 = eval.next_trace_mask();
        let low_7_ms_bits_col115 = eval.next_trace_mask();
        let high_14_ms_bits_col116 = eval.next_trace_mask();
        let high_5_ms_bits_col117 = eval.next_trace_mask();
        let blake2b_word_high_id_col118 = eval.next_trace_mask();
        let low_16_bits_low_col119 = eval.next_trace_mask();
        let low_16_bits_high_col120 = eval.next_trace_mask();
        let high_16_bits_low_col121 = eval.next_trace_mask();
        let high_16_bits_high_col122 = eval.next_trace_mask();
        let low_7_ms_bits_col123 = eval.next_trace_mask();
        let high_14_ms_bits_col124 = eval.next_trace_mask();
        let high_5_ms_bits_col125 = eval.next_trace_mask();
        let message_word_3_id_col126 = eval.next_trace_mask();
        let low_7_ms_bits_col127 = eval.next_trace_mask();
        let high_14_ms_bits_col128 = eval.next_trace_mask();
        let high_5_ms_bits_col129 = eval.next_trace_mask();
        let blake2b_word_high_id_col130 = eval.next_trace_mask();
        let low_16_bits_low_col131 = eval.next_trace_mask();
        let low_16_bits_high_col132 = eval.next_trace_mask();
        let high_16_bits_low_col133 = eval.next_trace_mask();
        let high_16_bits_high_col134 = eval.next_trace_mask();
        let low_7_ms_bits_col135 = eval.next_trace_mask();
        let high_14_ms_bits_col136 = eval.next_trace_mask();
        let high_5_ms_bits_col137 = eval.next_trace_mask();
        let message_word_4_id_col138 = eval.next_trace_mask();
        let low_7_ms_bits_col139 = eval.next_trace_mask();
        let high_14_ms_bits_col140 = eval.next_trace_mask();
        let high_5_ms_bits_col141 = eval.next_trace_mask();
        let blake2b_word_high_id_col142 = eval.next_trace_mask();
        let low_16_bits_low_col143 = eval.next_trace_mask();
        let low_16_bits_high_col144 = eval.next_trace_mask();
        let high_16_bits_low_col145 = eval.next_trace_mask();
        let high_16_bits_high_col146 = eval.next_trace_mask();
        let low_7_ms_bits_col147 = eval.next_trace_mask();
        let high_14_ms_bits_col148 = eval.next_trace_mask();
        let high_5_ms_bits_col149 = eval.next_trace_mask();
        let message_word_5_id_col150 = eval.next_trace_mask();
        let low_7_ms_bits_col151 = eval.next_trace_mask();
        let high_14_ms_bits_col152 = eval.next_trace_mask();
        let high_5_ms_bits_col153 = eval.next_trace_mask();
        let blake2b_word_high_id_col154 = eval.next_trace_mask();
        let low_16_bits_low_col155 = eval.next_trace_mask();
        let low_16_bits_high_col156 = eval.next_trace_mask();
        let high_16_bits_low_col157 = eval.next_trace_mask();
        let high_16_bits_high_col158 = eval.next_trace_mask();
        let low_7_ms_bits_col159 = eval.next_trace_mask();
        let high_14_ms_bits_col160 = eval.next_trace_mask();
        let high_5_ms_bits_col161 = eval.next_trace_mask();
        let message_word_6_id_col162 = eval.next_trace_mask();
        let low_7_ms_bits_col163 = eval.next_trace_mask();
        let high_14_ms_bits_col164 = eval.next_trace_mask();
        let high_5_ms_bits_col165 = eval.next_trace_mask();
        let blake2b_word_high_id_col166 = eval.next_trace_mask();
        let low_16_bits_low_col167 = eval.next_trace_mask();
        let low_16_bits_high_col168 = eval.next_trace_mask();
        let high_16_bits_low_col169 = eval.next_trace_mask();
        let high_16_bits_high_col170 = eval.next_trace_mask();
        let low_7_ms_bits_col171 = eval.next_trace_mask();
        let high_14_ms_bits_col172 = eval.next_trace_mask();
        let high_5_ms_bits_col173 = eval.next_trace_mask();
        let message_word_7_id_col174 = eval.next_trace_mask();
        let low_7_ms_bits_col175 = eval.next_trace_mask();
        let high_14_ms_bits_col176 = eval.next_trace_mask();
        let high_5_ms_bits_col177 = eval.next_trace_mask();
        let blake2b_word_high_id_col178 = eval.next_trace_mask();
        let low_16_bits_low_col179 = eval.next_trace_mask();
        let low_16_bits_high_col180 = eval.next_trace_mask();
        let high_16_bits_low_col181 = eval.next_trace_mask();
        let high_16_bits_high_col182 = eval.next_trace_mask();
        let low_7_ms_bits_col183 = eval.next_trace_mask();
        let high_14_ms_bits_col184 = eval.next_trace_mask();
        let high_5_ms_bits_col185 = eval.next_trace_mask();
        let message_word_8_id_col186 = eval.next_trace_mask();
        let low_7_ms_bits_col187 = eval.next_trace_mask();
        let high_14_ms_bits_col188 = eval.next_trace_mask();
        let high_5_ms_bits_col189 = eval.next_trace_mask();
        let blake2b_word_high_id_col190 = eval.next_trace_mask();
        let low_16_bits_low_col191 = eval.next_trace_mask();
        let low_16_bits_high_col192 = eval.next_trace_mask();
        let high_16_bits_low_col193 = eval.next_trace_mask();
        let high_16_bits_high_col194 = eval.next_trace_mask();
        let low_7_ms_bits_col195 = eval.next_trace_mask();
        let high_14_ms_bits_col196 = eval.next_trace_mask();
        let high_5_ms_bits_col197 = eval.next_trace_mask();
        let message_word_9_id_col198 = eval.next_trace_mask();
        let low_7_ms_bits_col199 = eval.next_trace_mask();
        let high_14_ms_bits_col200 = eval.next_trace_mask();
        let high_5_ms_bits_col201 = eval.next_trace_mask();
        let blake2b_word_high_id_col202 = eval.next_trace_mask();
        let low_16_bits_low_col203 = eval.next_trace_mask();
        let low_16_bits_high_col204 = eval.next_trace_mask();
        let high_16_bits_low_col205 = eval.next_trace_mask();
        let high_16_bits_high_col206 = eval.next_trace_mask();
        let low_7_ms_bits_col207 = eval.next_trace_mask();
        let high_14_ms_bits_col208 = eval.next_trace_mask();
        let high_5_ms_bits_col209 = eval.next_trace_mask();
        let message_word_10_id_col210 = eval.next_trace_mask();
        let low_7_ms_bits_col211 = eval.next_trace_mask();
        let high_14_ms_bits_col212 = eval.next_trace_mask();
        let high_5_ms_bits_col213 = eval.next_trace_mask();
        let blake2b_word_high_id_col214 = eval.next_trace_mask();
        let low_16_bits_low_col215 = eval.next_trace_mask();
        let low_16_bits_high_col216 = eval.next_trace_mask();
        let high_16_bits_low_col217 = eval.next_trace_mask();
        let high_16_bits_high_col218 = eval.next_trace_mask();
        let low_7_ms_bits_col219 = eval.next_trace_mask();
        let high_14_ms_bits_col220 = eval.next_trace_mask();
        let high_5_ms_bits_col221 = eval.next_trace_mask();
        let message_word_11_id_col222 = eval.next_trace_mask();
        let low_7_ms_bits_col223 = eval.next_trace_mask();
        let high_14_ms_bits_col224 = eval.next_trace_mask();
        let high_5_ms_bits_col225 = eval.next_trace_mask();
        let blake2b_word_high_id_col226 = eval.next_trace_mask();
        let low_16_bits_low_col227 = eval.next_trace_mask();
        let low_16_bits_high_col228 = eval.next_trace_mask();
        let high_16_bits_low_col229 = eval.next_trace_mask();
        let high_16_bits_high_col230 = eval.next_trace_mask();
        let low_7_ms_bits_col231 = eval.next_trace_mask();
        let high_14_ms_bits_col232 = eval.next_trace_mask();
        let high_5_ms_bits_col233 = eval.next_trace_mask();
        let message_word_12_id_col234 = eval.next_trace_mask();
        let low_7_ms_bits_col235 = eval.next_trace_mask();
        let high_14_ms_bits_col236 = eval.next_trace_mask();
        let high_5_ms_bits_col237 = eval.next_trace_mask();
        let blake2b_word_high_id_col238 = eval.next_trace_mask();
        let low_16_bits_low_col239 = eval.next_trace_mask();
        let low_16_bits_high_col240 = eval.next_trace_mask();
        let high_16_bits_low_col241 = eval.next_trace_mask();
        let high_16_bits_high_col242 = eval.next_trace_mask();
        let low_7_ms_bits_col243 = eval.next_trace_mask();
        let high_14_ms_bits_col244 = eval.next_trace_mask();
        let high_5_ms_bits_col245 = eval.next_trace_mask();
        let message_word_13_id_col246 = eval.next_trace_mask();
        let low_7_ms_bits_col247 = eval.next_trace_mask();
        let high_14_ms_bits_col248 = eval.next_trace_mask();
        let high_5_ms_bits_col249 = eval.next_trace_mask();
        let blake2b_word_high_id_col250 = eval.next_trace_mask();
        let low_16_bits_low_col251 = eval.next_trace_mask();
        let low_16_bits_high_col252 = eval.next_trace_mask();
        let high_16_bits_low_col253 = eval.next_trace_mask();
        let high_16_bits_high_col254 = eval.next_trace_mask();
        let low_7_ms_bits_col255 = eval.next_trace_mask();
        let high_14_ms_bits_col256 = eval.next_trace_mask();
        let high_5_ms_bits_col257 = eval.next_trace_mask();
        let message_word_14_id_col258 = eval.next_trace_mask();
        let low_7_ms_bits_col259 = eval.next_trace_mask();
        let high_14_ms_bits_col260 = eval.next_trace_mask();
        let high_5_ms_bits_col261 = eval.next_trace_mask();
        let blake2b_word_high_id_col262 = eval.next_trace_mask();
        let low_16_bits_low_col263 = eval.next_trace_mask();
        let low_16_bits_high_col264 = eval.next_trace_mask();
        let high_16_bits_low_col265 = eval.next_trace_mask();
        let high_16_bits_high_col266 = eval.next_trace_mask();
        let low_7_ms_bits_col267 = eval.next_trace_mask();
        let high_14_ms_bits_col268 = eval.next_trace_mask();
        let high_5_ms_bits_col269 = eval.next_trace_mask();
        let message_word_15_id_col270 = eval.next_trace_mask();
        let low_7_ms_bits_col271 = eval.next_trace_mask();
        let high_14_ms_bits_col272 = eval.next_trace_mask();
        let high_5_ms_bits_col273 = eval.next_trace_mask();
        let blake2b_word_high_id_col274 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col275 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col276 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col277 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col278 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col279 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col280 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col281 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col282 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col283 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col284 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col285 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col286 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col287 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col288 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col289 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col290 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col291 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col292 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col293 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col294 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col295 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col296 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col297 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col298 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col299 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col300 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col301 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col302 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col303 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col304 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col305 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col306 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col307 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col308 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col309 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col310 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col311 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col312 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col313 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col314 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col315 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col316 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col317 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col318 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col319 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col320 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col321 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col322 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col323 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col324 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col325 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col326 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col327 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col328 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col329 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col330 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col331 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col332 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col333 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col334 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col335 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col336 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col337 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col338 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col339 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col340 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col341 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col342 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col343 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col344 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col345 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col346 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col347 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col348 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col349 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col350 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col351 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col352 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col353 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col354 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col355 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col356 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col357 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col358 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col359 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col360 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col361 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col362 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col363 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col364 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col365 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col366 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col367 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col368 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col369 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col370 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col371 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col372 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col373 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col374 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col375 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col376 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col377 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col378 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col379 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col380 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col381 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col382 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col383 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col384 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col385 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col386 = eval.next_trace_mask();
        let blake_twob_g_output_limb_0_col387 = eval.next_trace_mask();
        let blake_twob_g_output_limb_1_col388 = eval.next_trace_mask();
        let blake_twob_g_output_limb_2_col389 = eval.next_trace_mask();
        let blake_twob_g_output_limb_3_col390 = eval.next_trace_mask();
        let blake_twob_g_output_limb_4_col391 = eval.next_trace_mask();
        let blake_twob_g_output_limb_5_col392 = eval.next_trace_mask();
        let blake_twob_g_output_limb_6_col393 = eval.next_trace_mask();
        let blake_twob_g_output_limb_7_col394 = eval.next_trace_mask();
        let blake_twob_g_output_limb_8_col395 = eval.next_trace_mask();
        let blake_twob_g_output_limb_9_col396 = eval.next_trace_mask();
        let blake_twob_g_output_limb_10_col397 = eval.next_trace_mask();
        let blake_twob_g_output_limb_11_col398 = eval.next_trace_mask();
        let blake_twob_g_output_limb_12_col399 = eval.next_trace_mask();
        let blake_twob_g_output_limb_13_col400 = eval.next_trace_mask();
        let blake_twob_g_output_limb_14_col401 = eval.next_trace_mask();
        let blake_twob_g_output_limb_15_col402 = eval.next_trace_mask();
        let enabler = eval.next_trace_mask();

        eval.add_constraint(enabler.clone() * enabler.clone() - enabler.clone());

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_round_sigma_lookup_elements,
            E::EF::one(),
            &[
                input_limb_1_col1.clone(),
                blake_twob_round_sigma_output_limb_0_col67.clone(),
                blake_twob_round_sigma_output_limb_1_col68.clone(),
                blake_twob_round_sigma_output_limb_2_col69.clone(),
                blake_twob_round_sigma_output_limb_3_col70.clone(),
                blake_twob_round_sigma_output_limb_4_col71.clone(),
                blake_twob_round_sigma_output_limb_5_col72.clone(),
                blake_twob_round_sigma_output_limb_6_col73.clone(),
                blake_twob_round_sigma_output_limb_7_col74.clone(),
                blake_twob_round_sigma_output_limb_8_col75.clone(),
                blake_twob_round_sigma_output_limb_9_col76.clone(),
                blake_twob_round_sigma_output_limb_10_col77.clone(),
                blake_twob_round_sigma_output_limb_11_col78.clone(),
                blake_twob_round_sigma_output_limb_12_col79.clone(),
                blake_twob_round_sigma_output_limb_13_col80.clone(),
                blake_twob_round_sigma_output_limb_14_col81.clone(),
                blake_twob_round_sigma_output_limb_15_col82.clone(),
            ],
        ));

        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_0_col67.clone() * M31_2.clone()))],
            low_16_bits_low_col83.clone(),
            low_16_bits_high_col84.clone(),
            high_16_bits_low_col85.clone(),
            high_16_bits_high_col86.clone(),
            low_7_ms_bits_col87.clone(),
            high_14_ms_bits_col88.clone(),
            high_5_ms_bits_col89.clone(),
            message_word_0_id_col90.clone(),
            low_7_ms_bits_col91.clone(),
            high_14_ms_bits_col92.clone(),
            high_5_ms_bits_col93.clone(),
            blake2b_word_high_id_col94.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_1_col68.clone() * M31_2.clone()))],
            low_16_bits_low_col95.clone(),
            low_16_bits_high_col96.clone(),
            high_16_bits_low_col97.clone(),
            high_16_bits_high_col98.clone(),
            low_7_ms_bits_col99.clone(),
            high_14_ms_bits_col100.clone(),
            high_5_ms_bits_col101.clone(),
            message_word_1_id_col102.clone(),
            low_7_ms_bits_col103.clone(),
            high_14_ms_bits_col104.clone(),
            high_5_ms_bits_col105.clone(),
            blake2b_word_high_id_col106.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_2_col69.clone() * M31_2.clone()))],
            low_16_bits_low_col107.clone(),
            low_16_bits_high_col108.clone(),
            high_16_bits_low_col109.clone(),
            high_16_bits_high_col110.clone(),
            low_7_ms_bits_col111.clone(),
            high_14_ms_bits_col112.clone(),
            high_5_ms_bits_col113.clone(),
            message_word_2_id_col114.clone(),
            low_7_ms_bits_col115.clone(),
            high_14_ms_bits_col116.clone(),
            high_5_ms_bits_col117.clone(),
            blake2b_word_high_id_col118.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_3_col70.clone() * M31_2.clone()))],
            low_16_bits_low_col119.clone(),
            low_16_bits_high_col120.clone(),
            high_16_bits_low_col121.clone(),
            high_16_bits_high_col122.clone(),
            low_7_ms_bits_col123.clone(),
            high_14_ms_bits_col124.clone(),
            high_5_ms_bits_col125.clone(),
            message_word_3_id_col126.clone(),
            low_7_ms_bits_col127.clone(),
            high_14_ms_bits_col128.clone(),
            high_5_ms_bits_col129.clone(),
            blake2b_word_high_id_col130.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_4_col71.clone() * M31_2.clone()))],
            low_16_bits_low_col131.clone(),
            low_16_bits_high_col132.clone(),
            high_16_bits_low_col133.clone(),
            high_16_bits_high_col134.clone(),
            low_7_ms_bits_col135.clone(),
            high_14_ms_bits_col136.clone(),
            high_5_ms_bits_col137.clone(),
            message_word_4_id_col138.clone(),
            low_7_ms_bits_col139.clone(),
            high_14_ms_bits_col140.clone(),
            high_5_ms_bits_col141.clone(),
            blake2b_word_high_id_col142.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_5_col72.clone() * M31_2.clone()))],
            low_16_bits_low_col143.clone(),
            low_16_bits_high_col144.clone(),
            high_16_bits_low_col145.clone(),
            high_16_bits_high_col146.clone(),
            low_7_ms_bits_col147.clone(),
            high_14_ms_bits_col148.clone(),
            high_5_ms_bits_col149.clone(),
            message_word_5_id_col150.clone(),
            low_7_ms_bits_col151.clone(),
            high_14_ms_bits_col152.clone(),
            high_5_ms_bits_col153.clone(),
            blake2b_word_high_id_col154.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_6_col73.clone() * M31_2.clone()))],
            low_16_bits_low_col155.clone(),
            low_16_bits_high_col156.clone(),
            high_16_bits_low_col157.clone(),
            high_16_bits_high_col158.clone(),
            low_7_ms_bits_col159.clone(),
            high_14_ms_bits_col160.clone(),
            high_5_ms_bits_col161.clone(),
            message_word_6_id_col162.clone(),
            low_7_ms_bits_col163.clone(),
            high_14_ms_bits_col164.clone(),
            high_5_ms_bits_col165.clone(),
            blake2b_word_high_id_col166.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_7_col74.clone() * M31_2.clone()))],
            low_16_bits_low_col167.clone(),
            low_16_bits_high_col168.clone(),
            high_16_bits_low_col169.clone(),
            high_16_bits_high_col170.clone(),
            low_7_ms_bits_col171.clone(),
            high_14_ms_bits_col172.clone(),
            high_5_ms_bits_col173.clone(),
            message_word_7_id_col174.clone(),
            low_7_ms_bits_col175.clone(),
            high_14_ms_bits_col176.clone(),
            high_5_ms_bits_col177.clone(),
            blake2b_word_high_id_col178.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_8_col75.clone() * M31_2.clone()))],
            low_16_bits_low_col179.clone(),
            low_16_bits_high_col180.clone(),
            high_16_bits_low_col181.clone(),
            high_16_bits_high_col182.clone(),
            low_7_ms_bits_col183.clone(),
            high_14_ms_bits_col184.clone(),
            high_5_ms_bits_col185.clone(),
            message_word_8_id_col186.clone(),
            low_7_ms_bits_col187.clone(),
            high_14_ms_bits_col188.clone(),
            high_5_ms_bits_col189.clone(),
            blake2b_word_high_id_col190.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_9_col76.clone() * M31_2.clone()))],
            low_16_bits_low_col191.clone(),
            low_16_bits_high_col192.clone(),
            high_16_bits_low_col193.clone(),
            high_16_bits_high_col194.clone(),
            low_7_ms_bits_col195.clone(),
            high_14_ms_bits_col196.clone(),
            high_5_ms_bits_col197.clone(),
            message_word_9_id_col198.clone(),
            low_7_ms_bits_col199.clone(),
            high_14_ms_bits_col200.clone(),
            high_5_ms_bits_col201.clone(),
            blake2b_word_high_id_col202.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_10_col77.clone() * M31_2.clone()))],
            low_16_bits_low_col203.clone(),
            low_16_bits_high_col204.clone(),
            high_16_bits_low_col205.clone(),
            high_16_bits_high_col206.clone(),
            low_7_ms_bits_col207.clone(),
            high_14_ms_bits_col208.clone(),
            high_5_ms_bits_col209.clone(),
            message_word_10_id_col210.clone(),
            low_7_ms_bits_col211.clone(),
            high_14_ms_bits_col212.clone(),
            high_5_ms_bits_col213.clone(),
            blake2b_word_high_id_col214.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_11_col78.clone() * M31_2.clone()))],
            low_16_bits_low_col215.clone(),
            low_16_bits_high_col216.clone(),
            high_16_bits_low_col217.clone(),
            high_16_bits_high_col218.clone(),
            low_7_ms_bits_col219.clone(),
            high_14_ms_bits_col220.clone(),
            high_5_ms_bits_col221.clone(),
            message_word_11_id_col222.clone(),
            low_7_ms_bits_col223.clone(),
            high_14_ms_bits_col224.clone(),
            high_5_ms_bits_col225.clone(),
            blake2b_word_high_id_col226.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_12_col79.clone() * M31_2.clone()))],
            low_16_bits_low_col227.clone(),
            low_16_bits_high_col228.clone(),
            high_16_bits_low_col229.clone(),
            high_16_bits_high_col230.clone(),
            low_7_ms_bits_col231.clone(),
            high_14_ms_bits_col232.clone(),
            high_5_ms_bits_col233.clone(),
            message_word_12_id_col234.clone(),
            low_7_ms_bits_col235.clone(),
            high_14_ms_bits_col236.clone(),
            high_5_ms_bits_col237.clone(),
            blake2b_word_high_id_col238.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_13_col80.clone() * M31_2.clone()))],
            low_16_bits_low_col239.clone(),
            low_16_bits_high_col240.clone(),
            high_16_bits_low_col241.clone(),
            high_16_bits_high_col242.clone(),
            low_7_ms_bits_col243.clone(),
            high_14_ms_bits_col244.clone(),
            high_5_ms_bits_col245.clone(),
            message_word_13_id_col246.clone(),
            low_7_ms_bits_col247.clone(),
            high_14_ms_bits_col248.clone(),
            high_5_ms_bits_col249.clone(),
            blake2b_word_high_id_col250.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_14_col81.clone() * M31_2.clone()))],
            low_16_bits_low_col251.clone(),
            low_16_bits_high_col252.clone(),
            high_16_bits_low_col253.clone(),
            high_16_bits_high_col254.clone(),
            low_7_ms_bits_col255.clone(),
            high_14_ms_bits_col256.clone(),
            high_5_ms_bits_col257.clone(),
            message_word_14_id_col258.clone(),
            low_7_ms_bits_col259.clone(),
            high_14_ms_bits_col260.clone(),
            high_5_ms_bits_col261.clone(),
            blake2b_word_high_id_col262.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        ReadBlake2BWord::evaluate(
            [(input_limb_66_col66.clone()
                + (blake_twob_round_sigma_output_limb_15_col82.clone() * M31_2.clone()))],
            low_16_bits_low_col263.clone(),
            low_16_bits_high_col264.clone(),
            high_16_bits_low_col265.clone(),
            high_16_bits_high_col266.clone(),
            low_7_ms_bits_col267.clone(),
            high_14_ms_bits_col268.clone(),
            high_5_ms_bits_col269.clone(),
            message_word_15_id_col270.clone(),
            low_7_ms_bits_col271.clone(),
            high_14_ms_bits_col272.clone(),
            high_5_ms_bits_col273.clone(),
            blake2b_word_high_id_col274.clone(),
            &self.range_check_7_2_5_lookup_elements,
            &self.memory_address_to_id_lookup_elements,
            &self.memory_id_to_big_lookup_elements,
            &mut eval,
        );
        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                input_limb_2_col2.clone(),
                input_limb_3_col3.clone(),
                input_limb_4_col4.clone(),
                input_limb_5_col5.clone(),
                input_limb_18_col18.clone(),
                input_limb_19_col19.clone(),
                input_limb_20_col20.clone(),
                input_limb_21_col21.clone(),
                input_limb_34_col34.clone(),
                input_limb_35_col35.clone(),
                input_limb_36_col36.clone(),
                input_limb_37_col37.clone(),
                input_limb_50_col50.clone(),
                input_limb_51_col51.clone(),
                input_limb_52_col52.clone(),
                input_limb_53_col53.clone(),
                low_16_bits_low_col83.clone(),
                low_16_bits_high_col84.clone(),
                high_16_bits_low_col85.clone(),
                high_16_bits_high_col86.clone(),
                low_16_bits_low_col95.clone(),
                low_16_bits_high_col96.clone(),
                high_16_bits_low_col97.clone(),
                high_16_bits_high_col98.clone(),
                blake_twob_g_output_limb_0_col275.clone(),
                blake_twob_g_output_limb_1_col276.clone(),
                blake_twob_g_output_limb_2_col277.clone(),
                blake_twob_g_output_limb_3_col278.clone(),
                blake_twob_g_output_limb_4_col279.clone(),
                blake_twob_g_output_limb_5_col280.clone(),
                blake_twob_g_output_limb_6_col281.clone(),
                blake_twob_g_output_limb_7_col282.clone(),
                blake_twob_g_output_limb_8_col283.clone(),
                blake_twob_g_output_limb_9_col284.clone(),
                blake_twob_g_output_limb_10_col285.clone(),
                blake_twob_g_output_limb_11_col286.clone(),
                blake_twob_g_output_limb_12_col287.clone(),
                blake_twob_g_output_limb_13_col288.clone(),
                blake_twob_g_output_limb_14_col289.clone(),
                blake_twob_g_output_limb_15_col290.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                input_limb_6_col6.clone(),
                input_limb_7_col7.clone(),
                input_limb_8_col8.clone(),
                input_limb_9_col9.clone(),
                input_limb_22_col22.clone(),
                input_limb_23_col23.clone(),
                input_limb_24_col24.clone(),
                input_limb_25_col25.clone(),
                input_limb_38_col38.clone(),
                input_limb_39_col39.clone(),
                input_limb_40_col40.clone(),
                input_limb_41_col41.clone(),
                input_limb_54_col54.clone(),
                input_limb_55_col55.clone(),
                input_limb_56_col56.clone(),
                input_limb_57_col57.clone(),
                low_16_bits_low_col107.clone(),
                low_16_bits_high_col108.clone(),
                high_16_bits_low_col109.clone(),
                high_16_bits_high_col110.clone(),
                low_16_bits_low_col119.clone(),
                low_16_bits_high_col120.clone(),
                high_16_bits_low_col121.clone(),
                high_16_bits_high_col122.clone(),
                blake_twob_g_output_limb_0_col291.clone(),
                blake_twob_g_output_limb_1_col292.clone(),
                blake_twob_g_output_limb_2_col293.clone(),
                blake_twob_g_output_limb_3_col294.clone(),
                blake_twob_g_output_limb_4_col295.clone(),
                blake_twob_g_output_limb_5_col296.clone(),
                blake_twob_g_output_limb_6_col297.clone(),
                blake_twob_g_output_limb_7_col298.clone(),
                blake_twob_g_output_limb_8_col299.clone(),
                blake_twob_g_output_limb_9_col300.clone(),
                blake_twob_g_output_limb_10_col301.clone(),
                blake_twob_g_output_limb_11_col302.clone(),
                blake_twob_g_output_limb_12_col303.clone(),
                blake_twob_g_output_limb_13_col304.clone(),
                blake_twob_g_output_limb_14_col305.clone(),
                blake_twob_g_output_limb_15_col306.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                input_limb_10_col10.clone(),
                input_limb_11_col11.clone(),
                input_limb_12_col12.clone(),
                input_limb_13_col13.clone(),
                input_limb_26_col26.clone(),
                input_limb_27_col27.clone(),
                input_limb_28_col28.clone(),
                input_limb_29_col29.clone(),
                input_limb_42_col42.clone(),
                input_limb_43_col43.clone(),
                input_limb_44_col44.clone(),
                input_limb_45_col45.clone(),
                input_limb_58_col58.clone(),
                input_limb_59_col59.clone(),
                input_limb_60_col60.clone(),
                input_limb_61_col61.clone(),
                low_16_bits_low_col131.clone(),
                low_16_bits_high_col132.clone(),
                high_16_bits_low_col133.clone(),
                high_16_bits_high_col134.clone(),
                low_16_bits_low_col143.clone(),
                low_16_bits_high_col144.clone(),
                high_16_bits_low_col145.clone(),
                high_16_bits_high_col146.clone(),
                blake_twob_g_output_limb_0_col307.clone(),
                blake_twob_g_output_limb_1_col308.clone(),
                blake_twob_g_output_limb_2_col309.clone(),
                blake_twob_g_output_limb_3_col310.clone(),
                blake_twob_g_output_limb_4_col311.clone(),
                blake_twob_g_output_limb_5_col312.clone(),
                blake_twob_g_output_limb_6_col313.clone(),
                blake_twob_g_output_limb_7_col314.clone(),
                blake_twob_g_output_limb_8_col315.clone(),
                blake_twob_g_output_limb_9_col316.clone(),
                blake_twob_g_output_limb_10_col317.clone(),
                blake_twob_g_output_limb_11_col318.clone(),
                blake_twob_g_output_limb_12_col319.clone(),
                blake_twob_g_output_limb_13_col320.clone(),
                blake_twob_g_output_limb_14_col321.clone(),
                blake_twob_g_output_limb_15_col322.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                input_limb_14_col14.clone(),
                input_limb_15_col15.clone(),
                input_limb_16_col16.clone(),
                input_limb_17_col17.clone(),
                input_limb_30_col30.clone(),
                input_limb_31_col31.clone(),
                input_limb_32_col32.clone(),
                input_limb_33_col33.clone(),
                input_limb_46_col46.clone(),
                input_limb_47_col47.clone(),
                input_limb_48_col48.clone(),
                input_limb_49_col49.clone(),
                input_limb_62_col62.clone(),
                input_limb_63_col63.clone(),
                input_limb_64_col64.clone(),
                input_limb_65_col65.clone(),
                low_16_bits_low_col155.clone(),
                low_16_bits_high_col156.clone(),
                high_16_bits_low_col157.clone(),
                high_16_bits_high_col158.clone(),
                low_16_bits_low_col167.clone(),
                low_16_bits_high_col168.clone(),
                high_16_bits_low_col169.clone(),
                high_16_bits_high_col170.clone(),
                blake_twob_g_output_limb_0_col323.clone(),
                blake_twob_g_output_limb_1_col324.clone(),
                blake_twob_g_output_limb_2_col325.clone(),
                blake_twob_g_output_limb_3_col326.clone(),
                blake_twob_g_output_limb_4_col327.clone(),
                blake_twob_g_output_limb_5_col328.clone(),
                blake_twob_g_output_limb_6_col329.clone(),
                blake_twob_g_output_limb_7_col330.clone(),
                blake_twob_g_output_limb_8_col331.clone(),
                blake_twob_g_output_limb_9_col332.clone(),
                blake_twob_g_output_limb_10_col333.clone(),
                blake_twob_g_output_limb_11_col334.clone(),
                blake_twob_g_output_limb_12_col335.clone(),
                blake_twob_g_output_limb_13_col336.clone(),
                blake_twob_g_output_limb_14_col337.clone(),
                blake_twob_g_output_limb_15_col338.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                blake_twob_g_output_limb_0_col275.clone(),
                blake_twob_g_output_limb_1_col276.clone(),
                blake_twob_g_output_limb_2_col277.clone(),
                blake_twob_g_output_limb_3_col278.clone(),
                blake_twob_g_output_limb_4_col295.clone(),
                blake_twob_g_output_limb_5_col296.clone(),
                blake_twob_g_output_limb_6_col297.clone(),
                blake_twob_g_output_limb_7_col298.clone(),
                blake_twob_g_output_limb_8_col315.clone(),
                blake_twob_g_output_limb_9_col316.clone(),
                blake_twob_g_output_limb_10_col317.clone(),
                blake_twob_g_output_limb_11_col318.clone(),
                blake_twob_g_output_limb_12_col335.clone(),
                blake_twob_g_output_limb_13_col336.clone(),
                blake_twob_g_output_limb_14_col337.clone(),
                blake_twob_g_output_limb_15_col338.clone(),
                low_16_bits_low_col179.clone(),
                low_16_bits_high_col180.clone(),
                high_16_bits_low_col181.clone(),
                high_16_bits_high_col182.clone(),
                low_16_bits_low_col191.clone(),
                low_16_bits_high_col192.clone(),
                high_16_bits_low_col193.clone(),
                high_16_bits_high_col194.clone(),
                blake_twob_g_output_limb_0_col339.clone(),
                blake_twob_g_output_limb_1_col340.clone(),
                blake_twob_g_output_limb_2_col341.clone(),
                blake_twob_g_output_limb_3_col342.clone(),
                blake_twob_g_output_limb_4_col343.clone(),
                blake_twob_g_output_limb_5_col344.clone(),
                blake_twob_g_output_limb_6_col345.clone(),
                blake_twob_g_output_limb_7_col346.clone(),
                blake_twob_g_output_limb_8_col347.clone(),
                blake_twob_g_output_limb_9_col348.clone(),
                blake_twob_g_output_limb_10_col349.clone(),
                blake_twob_g_output_limb_11_col350.clone(),
                blake_twob_g_output_limb_12_col351.clone(),
                blake_twob_g_output_limb_13_col352.clone(),
                blake_twob_g_output_limb_14_col353.clone(),
                blake_twob_g_output_limb_15_col354.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                blake_twob_g_output_limb_0_col291.clone(),
                blake_twob_g_output_limb_1_col292.clone(),
                blake_twob_g_output_limb_2_col293.clone(),
                blake_twob_g_output_limb_3_col294.clone(),
                blake_twob_g_output_limb_4_col311.clone(),
                blake_twob_g_output_limb_5_col312.clone(),
                blake_twob_g_output_limb_6_col313.clone(),
                blake_twob_g_output_limb_7_col314.clone(),
                blake_twob_g_output_limb_8_col331.clone(),
                blake_twob_g_output_limb_9_col332.clone(),
                blake_twob_g_output_limb_10_col333.clone(),
                blake_twob_g_output_limb_11_col334.clone(),
                blake_twob_g_output_limb_12_col287.clone(),
                blake_twob_g_output_limb_13_col288.clone(),
                blake_twob_g_output_limb_14_col289.clone(),
                blake_twob_g_output_limb_15_col290.clone(),
                low_16_bits_low_col203.clone(),
                low_16_bits_high_col204.clone(),
                high_16_bits_low_col205.clone(),
                high_16_bits_high_col206.clone(),
                low_16_bits_low_col215.clone(),
                low_16_bits_high_col216.clone(),
                high_16_bits_low_col217.clone(),
                high_16_bits_high_col218.clone(),
                blake_twob_g_output_limb_0_col355.clone(),
                blake_twob_g_output_limb_1_col356.clone(),
                blake_twob_g_output_limb_2_col357.clone(),
                blake_twob_g_output_limb_3_col358.clone(),
                blake_twob_g_output_limb_4_col359.clone(),
                blake_twob_g_output_limb_5_col360.clone(),
                blake_twob_g_output_limb_6_col361.clone(),
                blake_twob_g_output_limb_7_col362.clone(),
                blake_twob_g_output_limb_8_col363.clone(),
                blake_twob_g_output_limb_9_col364.clone(),
                blake_twob_g_output_limb_10_col365.clone(),
                blake_twob_g_output_limb_11_col366.clone(),
                blake_twob_g_output_limb_12_col367.clone(),
                blake_twob_g_output_limb_13_col368.clone(),
                blake_twob_g_output_limb_14_col369.clone(),
                blake_twob_g_output_limb_15_col370.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                blake_twob_g_output_limb_0_col307.clone(),
                blake_twob_g_output_limb_1_col308.clone(),
                blake_twob_g_output_limb_2_col309.clone(),
                blake_twob_g_output_limb_3_col310.clone(),
                blake_twob_g_output_limb_4_col327.clone(),
                blake_twob_g_output_limb_5_col328.clone(),
                blake_twob_g_output_limb_6_col329.clone(),
                blake_twob_g_output_limb_7_col330.clone(),
                blake_twob_g_output_limb_8_col283.clone(),
                blake_twob_g_output_limb_9_col284.clone(),
                blake_twob_g_output_limb_10_col285.clone(),
                blake_twob_g_output_limb_11_col286.clone(),
                blake_twob_g_output_limb_12_col303.clone(),
                blake_twob_g_output_limb_13_col304.clone(),
                blake_twob_g_output_limb_14_col305.clone(),
                blake_twob_g_output_limb_15_col306.clone(),
                low_16_bits_low_col227.clone(),
                low_16_bits_high_col228.clone(),
                high_16_bits_low_col229.clone(),
                high_16_bits_high_col230.clone(),
                low_16_bits_low_col239.clone(),
                low_16_bits_high_col240.clone(),
                high_16_bits_low_col241.clone(),
                high_16_bits_high_col242.clone(),
                blake_twob_g_output_limb_0_col371.clone(),
                blake_twob_g_output_limb_1_col372.clone(),
                blake_twob_g_output_limb_2_col373.clone(),
                blake_twob_g_output_limb_3_col374.clone(),
                blake_twob_g_output_limb_4_col375.clone(),
                blake_twob_g_output_limb_5_col376.clone(),
                blake_twob_g_output_limb_6_col377.clone(),
                blake_twob_g_output_limb_7_col378.clone(),
                blake_twob_g_output_limb_8_col379.clone(),
                blake_twob_g_output_limb_9_col380.clone(),
                blake_twob_g_output_limb_10_col381.clone(),
                blake_twob_g_output_limb_11_col382.clone(),
                blake_twob_g_output_limb_12_col383.clone(),
                blake_twob_g_output_limb_13_col384.clone(),
                blake_twob_g_output_limb_14_col385.clone(),
                blake_twob_g_output_limb_15_col386.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_g_lookup_elements,
            E::EF::one(),
            &[
                blake_twob_g_output_limb_0_col323.clone(),
                blake_twob_g_output_limb_1_col324.clone(),
                blake_twob_g_output_limb_2_col325.clone(),
                blake_twob_g_output_limb_3_col326.clone(),
                blake_twob_g_output_limb_4_col279.clone(),
                blake_twob_g_output_limb_5_col280.clone(),
                blake_twob_g_output_limb_6_col281.clone(),
                blake_twob_g_output_limb_7_col282.clone(),
                blake_twob_g_output_limb_8_col299.clone(),
                blake_twob_g_output_limb_9_col300.clone(),
                blake_twob_g_output_limb_10_col301.clone(),
                blake_twob_g_output_limb_11_col302.clone(),
                blake_twob_g_output_limb_12_col319.clone(),
                blake_twob_g_output_limb_13_col320.clone(),
                blake_twob_g_output_limb_14_col321.clone(),
                blake_twob_g_output_limb_15_col322.clone(),
                low_16_bits_low_col251.clone(),
                low_16_bits_high_col252.clone(),
                high_16_bits_low_col253.clone(),
                high_16_bits_high_col254.clone(),
                low_16_bits_low_col263.clone(),
                low_16_bits_high_col264.clone(),
                high_16_bits_low_col265.clone(),
                high_16_bits_high_col266.clone(),
                blake_twob_g_output_limb_0_col387.clone(),
                blake_twob_g_output_limb_1_col388.clone(),
                blake_twob_g_output_limb_2_col389.clone(),
                blake_twob_g_output_limb_3_col390.clone(),
                blake_twob_g_output_limb_4_col391.clone(),
                blake_twob_g_output_limb_5_col392.clone(),
                blake_twob_g_output_limb_6_col393.clone(),
                blake_twob_g_output_limb_7_col394.clone(),
                blake_twob_g_output_limb_8_col395.clone(),
                blake_twob_g_output_limb_9_col396.clone(),
                blake_twob_g_output_limb_10_col397.clone(),
                blake_twob_g_output_limb_11_col398.clone(),
                blake_twob_g_output_limb_12_col399.clone(),
                blake_twob_g_output_limb_13_col400.clone(),
                blake_twob_g_output_limb_14_col401.clone(),
                blake_twob_g_output_limb_15_col402.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_round_lookup_elements,
            E::EF::from(enabler.clone()),
            &[
                input_limb_0_col0.clone(),
                input_limb_1_col1.clone(),
                input_limb_2_col2.clone(),
                input_limb_3_col3.clone(),
                input_limb_4_col4.clone(),
                input_limb_5_col5.clone(),
                input_limb_6_col6.clone(),
                input_limb_7_col7.clone(),
                input_limb_8_col8.clone(),
                input_limb_9_col9.clone(),
                input_limb_10_col10.clone(),
                input_limb_11_col11.clone(),
                input_limb_12_col12.clone(),
                input_limb_13_col13.clone(),
                input_limb_14_col14.clone(),
                input_limb_15_col15.clone(),
                input_limb_16_col16.clone(),
                input_limb_17_col17.clone(),
                input_limb_18_col18.clone(),
                input_limb_19_col19.clone(),
                input_limb_20_col20.clone(),
                input_limb_21_col21.clone(),
                input_limb_22_col22.clone(),
                input_limb_23_col23.clone(),
                input_limb_24_col24.clone(),
                input_limb_25_col25.clone(),
                input_limb_26_col26.clone(),
                input_limb_27_col27.clone(),
                input_limb_28_col28.clone(),
                input_limb_29_col29.clone(),
                input_limb_30_col30.clone(),
                input_limb_31_col31.clone(),
                input_limb_32_col32.clone(),
                input_limb_33_col33.clone(),
                input_limb_34_col34.clone(),
                input_limb_35_col35.clone(),
                input_limb_36_col36.clone(),
                input_limb_37_col37.clone(),
                input_limb_38_col38.clone(),
                input_limb_39_col39.clone(),
                input_limb_40_col40.clone(),
                input_limb_41_col41.clone(),
                input_limb_42_col42.clone(),
                input_limb_43_col43.clone(),
                input_limb_44_col44.clone(),
                input_limb_45_col45.clone(),
                input_limb_46_col46.clone(),
                input_limb_47_col47.clone(),
                input_limb_48_col48.clone(),
                input_limb_49_col49.clone(),
                input_limb_50_col50.clone(),
                input_limb_51_col51.clone(),
                input_limb_52_col52.clone(),
                input_limb_53_col53.clone(),
                input_limb_54_col54.clone(),
                input_limb_55_col55.clone(),
                input_limb_56_col56.clone(),
                input_limb_57_col57.clone(),
                input_limb_58_col58.clone(),
                input_limb_59_col59.clone(),
                input_limb_60_col60.clone(),
                input_limb_61_col61.clone(),
                input_limb_62_col62.clone(),
                input_limb_63_col63.clone(),
                input_limb_64_col64.clone(),
                input_limb_65_col65.clone(),
                input_limb_66_col66.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.blake_twob_round_lookup_elements,
            -E::EF::from(enabler.clone()),
            &[
                input_limb_0_col0.clone(),
                (input_limb_1_col1.clone() + M31_1.clone()),
                blake_twob_g_output_limb_0_col339.clone(),
                blake_twob_g_output_limb_1_col340.clone(),
                blake_twob_g_output_limb_2_col341.clone(),
                blake_twob_g_output_limb_3_col342.clone(),
                blake_twob_g_output_limb_0_col355.clone(),
                blake_twob_g_output_limb_1_col356.clone(),
                blake_twob_g_output_limb_2_col357.clone(),
                blake_twob_g_output_limb_3_col358.clone(),
                blake_twob_g_output_limb_0_col371.clone(),
                blake_twob_g_output_limb_1_col372.clone(),
                blake_twob_g_output_limb_2_col373.clone(),
                blake_twob_g_output_limb_3_col374.clone(),
                blake_twob_g_output_limb_0_col387.clone(),
                blake_twob_g_output_limb_1_col388.clone(),
                blake_twob_g_output_limb_2_col389.clone(),
                blake_twob_g_output_limb_3_col390.clone(),
                blake_twob_g_output_limb_4_col391.clone(),
                blake_twob_g_output_limb_5_col392.clone(),
                blake_twob_g_output_limb_6_col393.clone(),
                blake_twob_g_output_limb_7_col394.clone(),
                blake_twob_g_output_limb_4_col343.clone(),
                blake_twob_g_output_limb_5_col344.clone(),
                blake_twob_g_output_limb_6_col345.clone(),
                blake_twob_g_output_limb_7_col346.clone(),
                blake_twob_g_output_limb_4_col359.clone(),
                blake_twob_g_output_limb_5_col360.clone(),
                blake_twob_g_output_limb_6_col361.clone(),
                blake_twob_g_output_limb_7_col362.clone(),
                blake_twob_g_output_limb_4_col375.clone(),
                blake_twob_g_output_limb_5_col376.clone(),
                blake_twob_g_output_limb_6_col377.clone(),
                blake_twob_g_output_limb_7_col378.clone(),
                blake_twob_g_output_limb_8_col379.clone(),
                blake_twob_g_output_limb_9_col380.clone(),
                blake_twob_g_output_limb_10_col381.clone(),
                blake_twob_g_output_limb_11_col382.clone(),
                blake_twob_g_output_limb_8_col395.clone(),
                blake_twob_g_output_limb_9_col396.clone(),
                blake_twob_g_output_limb_10_col397.clone(),
                blake_twob_g_output_limb_11_col398.clone(),
                blake_twob_g_output_limb_8_col347.clone(),
                blake_twob_g_output_limb_9_col348.clone(),
                blake_twob_g_output_limb_10_col349.clone(),
                blake_twob_g_output_limb_11_col350.clone(),
                blake_twob_g_output_limb_8_col363.clone(),
                blake_twob_g_output_limb_9_col364.clone(),
                blake_twob_g_output_limb_10_col365.clone(),
                blake_twob_g_output_limb_11_col366.clone(),
                blake_twob_g_output_limb_12_col367.clone(),
                blake_twob_g_output_limb_13_col368.clone(),
                blake_twob_g_output_limb_14_col369.clone(),
                blake_twob_g_output_limb_15_col370.clone(),
                blake_twob_g_output_limb_12_col383.clone(),
                blake_twob_g_output_limb_13_col384.clone(),
                blake_twob_g_output_limb_14_col385.clone(),
                blake_twob_g_output_limb_15_col386.clone(),
                blake_twob_g_output_limb_12_col399.clone(),
                blake_twob_g_output_limb_13_col400.clone(),
                blake_twob_g_output_limb_14_col401.clone(),
                blake_twob_g_output_limb_15_col402.clone(),
                blake_twob_g_output_limb_12_col351.clone(),
                blake_twob_g_output_limb_13_col352.clone(),
                blake_twob_g_output_limb_14_col353.clone(),
                blake_twob_g_output_limb_15_col354.clone(),
                input_limb_66_col66.clone(),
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
    use crate::components::constraints_regression_test_values::BLAKE_TWOB_ROUND;

    #[test]
    fn blake_twob_round_constraints_regression() {
        let mut rng = SmallRng::seed_from_u64(0);
        let eval = Eval {
            claim: Claim { log_size: 4 },
            blake_twob_round_sigma_lookup_elements: relations::BlakeTwobRoundSigma::dummy(),
            range_check_7_2_5_lookup_elements: relations::RangeCheck_7_2_5::dummy(),
            memory_address_to_id_lookup_elements: relations::MemoryAddressToId::dummy(),
            memory_id_to_big_lookup_elements: relations::MemoryIdToBig::dummy(),
            blake_twob_g_lookup_elements: relations::BlakeTwobG::dummy(),
            blake_twob_round_lookup_elements: relations::BlakeTwobRound::dummy(),
        };
        let expr_eval = eval.evaluate(ExprEvaluator::new());
        let assignment = expr_eval.random_assignment();

        let mut sum = QM31::zero();
        for c in expr_eval.constraints {
            sum += c.assign(&assignment) * rng.gen::<QM31>();
        }

        assert_eq!(sum, BLAKE_TWOB_ROUND);
    }
}
