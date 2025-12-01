// This file was created by the AIR team.

use crate::prelude::*;


pub fn create_blake_2_b_output_evaluate(
    input: [QM31; 96],
    triple_xor_64_output_limb_0_col0: QM31,
    triple_xor_64_output_limb_1_col1: QM31,
    triple_xor_64_output_limb_2_col2: QM31,
    triple_xor_64_output_limb_3_col3: QM31,
    triple_xor_64_output_limb_0_col4: QM31,
    triple_xor_64_output_limb_1_col5: QM31,
    triple_xor_64_output_limb_2_col6: QM31,
    triple_xor_64_output_limb_3_col7: QM31,
    triple_xor_64_output_limb_0_col8: QM31,
    triple_xor_64_output_limb_1_col9: QM31,
    triple_xor_64_output_limb_2_col10: QM31,
    triple_xor_64_output_limb_3_col11: QM31,
    triple_xor_64_output_limb_0_col12: QM31,
    triple_xor_64_output_limb_1_col13: QM31,
    triple_xor_64_output_limb_2_col14: QM31,
    triple_xor_64_output_limb_3_col15: QM31,
    triple_xor_64_output_limb_0_col16: QM31,
    triple_xor_64_output_limb_1_col17: QM31,
    triple_xor_64_output_limb_2_col18: QM31,
    triple_xor_64_output_limb_3_col19: QM31,
    triple_xor_64_output_limb_0_col20: QM31,
    triple_xor_64_output_limb_1_col21: QM31,
    triple_xor_64_output_limb_2_col22: QM31,
    triple_xor_64_output_limb_3_col23: QM31,
    triple_xor_64_output_limb_0_col24: QM31,
    triple_xor_64_output_limb_1_col25: QM31,
    triple_xor_64_output_limb_2_col26: QM31,
    triple_xor_64_output_limb_3_col27: QM31,
    triple_xor_64_output_limb_0_col28: QM31,
    triple_xor_64_output_limb_1_col29: QM31,
    triple_xor_64_output_limb_2_col30: QM31,
    triple_xor_64_output_limb_3_col31: QM31,
    triple_xor_64_lookup_elements: @crate::TripleXor64Elements,
    ref triple_xor_64_sum_0: QM31,
    ref triple_xor_64_sum_1: QM31,
    ref triple_xor_64_sum_2: QM31,
    ref triple_xor_64_sum_3: QM31,
    ref triple_xor_64_sum_4: QM31,
    ref triple_xor_64_sum_5: QM31,
    ref triple_xor_64_sum_6: QM31,
    ref triple_xor_64_sum_7: QM31,
    ref sum: QM31,
    domain_vanishing_eval_inv: QM31,
    random_coeff: QM31,
) -> [QM31; 0] {
    let [
        create_blake_2_b_output_input_limb_0,
        create_blake_2_b_output_input_limb_1,
        create_blake_2_b_output_input_limb_2,
        create_blake_2_b_output_input_limb_3,
        create_blake_2_b_output_input_limb_4,
        create_blake_2_b_output_input_limb_5,
        create_blake_2_b_output_input_limb_6,
        create_blake_2_b_output_input_limb_7,
        create_blake_2_b_output_input_limb_8,
        create_blake_2_b_output_input_limb_9,
        create_blake_2_b_output_input_limb_10,
        create_blake_2_b_output_input_limb_11,
        create_blake_2_b_output_input_limb_12,
        create_blake_2_b_output_input_limb_13,
        create_blake_2_b_output_input_limb_14,
        create_blake_2_b_output_input_limb_15,
        create_blake_2_b_output_input_limb_16,
        create_blake_2_b_output_input_limb_17,
        create_blake_2_b_output_input_limb_18,
        create_blake_2_b_output_input_limb_19,
        create_blake_2_b_output_input_limb_20,
        create_blake_2_b_output_input_limb_21,
        create_blake_2_b_output_input_limb_22,
        create_blake_2_b_output_input_limb_23,
        create_blake_2_b_output_input_limb_24,
        create_blake_2_b_output_input_limb_25,
        create_blake_2_b_output_input_limb_26,
        create_blake_2_b_output_input_limb_27,
        create_blake_2_b_output_input_limb_28,
        create_blake_2_b_output_input_limb_29,
        create_blake_2_b_output_input_limb_30,
        create_blake_2_b_output_input_limb_31,
        create_blake_2_b_output_input_limb_32,
        create_blake_2_b_output_input_limb_33,
        create_blake_2_b_output_input_limb_34,
        create_blake_2_b_output_input_limb_35,
        create_blake_2_b_output_input_limb_36,
        create_blake_2_b_output_input_limb_37,
        create_blake_2_b_output_input_limb_38,
        create_blake_2_b_output_input_limb_39,
        create_blake_2_b_output_input_limb_40,
        create_blake_2_b_output_input_limb_41,
        create_blake_2_b_output_input_limb_42,
        create_blake_2_b_output_input_limb_43,
        create_blake_2_b_output_input_limb_44,
        create_blake_2_b_output_input_limb_45,
        create_blake_2_b_output_input_limb_46,
        create_blake_2_b_output_input_limb_47,
        create_blake_2_b_output_input_limb_48,
        create_blake_2_b_output_input_limb_49,
        create_blake_2_b_output_input_limb_50,
        create_blake_2_b_output_input_limb_51,
        create_blake_2_b_output_input_limb_52,
        create_blake_2_b_output_input_limb_53,
        create_blake_2_b_output_input_limb_54,
        create_blake_2_b_output_input_limb_55,
        create_blake_2_b_output_input_limb_56,
        create_blake_2_b_output_input_limb_57,
        create_blake_2_b_output_input_limb_58,
        create_blake_2_b_output_input_limb_59,
        create_blake_2_b_output_input_limb_60,
        create_blake_2_b_output_input_limb_61,
        create_blake_2_b_output_input_limb_62,
        create_blake_2_b_output_input_limb_63,
        create_blake_2_b_output_input_limb_64,
        create_blake_2_b_output_input_limb_65,
        create_blake_2_b_output_input_limb_66,
        create_blake_2_b_output_input_limb_67,
        create_blake_2_b_output_input_limb_68,
        create_blake_2_b_output_input_limb_69,
        create_blake_2_b_output_input_limb_70,
        create_blake_2_b_output_input_limb_71,
        create_blake_2_b_output_input_limb_72,
        create_blake_2_b_output_input_limb_73,
        create_blake_2_b_output_input_limb_74,
        create_blake_2_b_output_input_limb_75,
        create_blake_2_b_output_input_limb_76,
        create_blake_2_b_output_input_limb_77,
        create_blake_2_b_output_input_limb_78,
        create_blake_2_b_output_input_limb_79,
        create_blake_2_b_output_input_limb_80,
        create_blake_2_b_output_input_limb_81,
        create_blake_2_b_output_input_limb_82,
        create_blake_2_b_output_input_limb_83,
        create_blake_2_b_output_input_limb_84,
        create_blake_2_b_output_input_limb_85,
        create_blake_2_b_output_input_limb_86,
        create_blake_2_b_output_input_limb_87,
        create_blake_2_b_output_input_limb_88,
        create_blake_2_b_output_input_limb_89,
        create_blake_2_b_output_input_limb_90,
        create_blake_2_b_output_input_limb_91,
        create_blake_2_b_output_input_limb_92,
        create_blake_2_b_output_input_limb_93,
        create_blake_2_b_output_input_limb_94,
        create_blake_2_b_output_input_limb_95,
    ] =
        input;

    triple_xor_64_sum_0 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_32, create_blake_2_b_output_input_limb_33,
                create_blake_2_b_output_input_limb_34, create_blake_2_b_output_input_limb_35,
                create_blake_2_b_output_input_limb_64, create_blake_2_b_output_input_limb_65,
                create_blake_2_b_output_input_limb_66, create_blake_2_b_output_input_limb_67,
                create_blake_2_b_output_input_limb_0, create_blake_2_b_output_input_limb_1,
                create_blake_2_b_output_input_limb_2, create_blake_2_b_output_input_limb_3,
                triple_xor_64_output_limb_0_col0, triple_xor_64_output_limb_1_col1,
                triple_xor_64_output_limb_2_col2, triple_xor_64_output_limb_3_col3,
            ],
        );

    triple_xor_64_sum_1 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_36, create_blake_2_b_output_input_limb_37,
                create_blake_2_b_output_input_limb_38, create_blake_2_b_output_input_limb_39,
                create_blake_2_b_output_input_limb_68, create_blake_2_b_output_input_limb_69,
                create_blake_2_b_output_input_limb_70, create_blake_2_b_output_input_limb_71,
                create_blake_2_b_output_input_limb_4, create_blake_2_b_output_input_limb_5,
                create_blake_2_b_output_input_limb_6, create_blake_2_b_output_input_limb_7,
                triple_xor_64_output_limb_0_col4, triple_xor_64_output_limb_1_col5,
                triple_xor_64_output_limb_2_col6, triple_xor_64_output_limb_3_col7,
            ],
        );

    triple_xor_64_sum_2 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_40, create_blake_2_b_output_input_limb_41,
                create_blake_2_b_output_input_limb_42, create_blake_2_b_output_input_limb_43,
                create_blake_2_b_output_input_limb_72, create_blake_2_b_output_input_limb_73,
                create_blake_2_b_output_input_limb_74, create_blake_2_b_output_input_limb_75,
                create_blake_2_b_output_input_limb_8, create_blake_2_b_output_input_limb_9,
                create_blake_2_b_output_input_limb_10, create_blake_2_b_output_input_limb_11,
                triple_xor_64_output_limb_0_col8, triple_xor_64_output_limb_1_col9,
                triple_xor_64_output_limb_2_col10, triple_xor_64_output_limb_3_col11,
            ],
        );

    triple_xor_64_sum_3 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_44, create_blake_2_b_output_input_limb_45,
                create_blake_2_b_output_input_limb_46, create_blake_2_b_output_input_limb_47,
                create_blake_2_b_output_input_limb_76, create_blake_2_b_output_input_limb_77,
                create_blake_2_b_output_input_limb_78, create_blake_2_b_output_input_limb_79,
                create_blake_2_b_output_input_limb_12, create_blake_2_b_output_input_limb_13,
                create_blake_2_b_output_input_limb_14, create_blake_2_b_output_input_limb_15,
                triple_xor_64_output_limb_0_col12, triple_xor_64_output_limb_1_col13,
                triple_xor_64_output_limb_2_col14, triple_xor_64_output_limb_3_col15,
            ],
        );

    triple_xor_64_sum_4 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_48, create_blake_2_b_output_input_limb_49,
                create_blake_2_b_output_input_limb_50, create_blake_2_b_output_input_limb_51,
                create_blake_2_b_output_input_limb_80, create_blake_2_b_output_input_limb_81,
                create_blake_2_b_output_input_limb_82, create_blake_2_b_output_input_limb_83,
                create_blake_2_b_output_input_limb_16, create_blake_2_b_output_input_limb_17,
                create_blake_2_b_output_input_limb_18, create_blake_2_b_output_input_limb_19,
                triple_xor_64_output_limb_0_col16, triple_xor_64_output_limb_1_col17,
                triple_xor_64_output_limb_2_col18, triple_xor_64_output_limb_3_col19,
            ],
        );

    triple_xor_64_sum_5 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_52, create_blake_2_b_output_input_limb_53,
                create_blake_2_b_output_input_limb_54, create_blake_2_b_output_input_limb_55,
                create_blake_2_b_output_input_limb_84, create_blake_2_b_output_input_limb_85,
                create_blake_2_b_output_input_limb_86, create_blake_2_b_output_input_limb_87,
                create_blake_2_b_output_input_limb_20, create_blake_2_b_output_input_limb_21,
                create_blake_2_b_output_input_limb_22, create_blake_2_b_output_input_limb_23,
                triple_xor_64_output_limb_0_col20, triple_xor_64_output_limb_1_col21,
                triple_xor_64_output_limb_2_col22, triple_xor_64_output_limb_3_col23,
            ],
        );

    triple_xor_64_sum_6 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_56, create_blake_2_b_output_input_limb_57,
                create_blake_2_b_output_input_limb_58, create_blake_2_b_output_input_limb_59,
                create_blake_2_b_output_input_limb_88, create_blake_2_b_output_input_limb_89,
                create_blake_2_b_output_input_limb_90, create_blake_2_b_output_input_limb_91,
                create_blake_2_b_output_input_limb_24, create_blake_2_b_output_input_limb_25,
                create_blake_2_b_output_input_limb_26, create_blake_2_b_output_input_limb_27,
                triple_xor_64_output_limb_0_col24, triple_xor_64_output_limb_1_col25,
                triple_xor_64_output_limb_2_col26, triple_xor_64_output_limb_3_col27,
            ],
        );

    triple_xor_64_sum_7 = triple_xor_64_lookup_elements
        .combine_qm31(
            [
                create_blake_2_b_output_input_limb_60, create_blake_2_b_output_input_limb_61,
                create_blake_2_b_output_input_limb_62, create_blake_2_b_output_input_limb_63,
                create_blake_2_b_output_input_limb_92, create_blake_2_b_output_input_limb_93,
                create_blake_2_b_output_input_limb_94, create_blake_2_b_output_input_limb_95,
                create_blake_2_b_output_input_limb_28, create_blake_2_b_output_input_limb_29,
                create_blake_2_b_output_input_limb_30, create_blake_2_b_output_input_limb_31,
                triple_xor_64_output_limb_0_col28, triple_xor_64_output_limb_1_col29,
                triple_xor_64_output_limb_2_col30, triple_xor_64_output_limb_3_col31,
            ],
        );

    []
}
