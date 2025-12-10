use components::blake_2_b_g::InteractionClaimImpl as Blake2bGInteractionClaimImpl;
use components::blake_2_b_round::InteractionClaimImpl as Blake2bRoundInteractionClaimImpl;
use components::blake_2_b_round_sigma::InteractionClaimImpl as Blake2bRoundSigmaInteractionClaimImpl;
use components::triple_xor_64::InteractionClaimImpl as TripleXor64InteractionClaimImpl;
use components::verify_bitwise_xor_12::InteractionClaimImpl as VerifyBitwiseXor12InteractionClaimImpl;
use core::box::BoxImpl;
use core::num::traits::Zero;
use stwo_cairo_air::cairo_component::CairoComponent;
use stwo_cairo_air::claim::ClaimTrait;
use stwo_cairo_air::{CairoInteractionElements, RelationUsesDict, components, utils};
use stwo_constraint_framework::{
    LookupElementsImpl, PreprocessedMaskValues, PreprocessedMaskValuesImpl,
};
use stwo_verifier_core::channel::Channel;
use stwo_verifier_core::circle::CirclePoint;
use stwo_verifier_core::fields::qm31::QM31;
use stwo_verifier_core::pcs::verifier::CommitmentSchemeVerifierImpl;
use stwo_verifier_core::utils::{ArrayImpl, OptionImpl};
use stwo_verifier_core::{ColumnSpan, TreeArray};


#[derive(Drop, Serde)]
pub struct Blake2bClaim {
    pub blake_2_b_round: components::blake_2_b_round::Claim,
    pub blake_2_b_g: components::blake_2_b_g::Claim,
    pub blake_2_b_round_sigma: components::blake_2_b_round_sigma::Claim,
    pub triple_xor_64: components::triple_xor_64::Claim,
    pub verify_bitwise_xor_12: components::verify_bitwise_xor_12::Claim,
}

pub impl Blake2bClaimImpl of ClaimTrait<Blake2bClaim> {
    fn mix_into(self: @Blake2bClaim, ref channel: Channel) {
        self.blake_2_b_round.mix_into(ref channel);
        self.blake_2_b_g.mix_into(ref channel);
        self.blake_2_b_round_sigma.mix_into(ref channel);
        self.triple_xor_64.mix_into(ref channel);
        self.verify_bitwise_xor_12.mix_into(ref channel);
    }

    fn log_sizes(self: @Blake2bClaim) -> TreeArray<Span<u32>> {
        utils::tree_array_concat_cols(
            array![
                self.blake_2_b_round.log_sizes(), self.blake_2_b_g.log_sizes(),
                self.blake_2_b_round_sigma.log_sizes(), self.triple_xor_64.log_sizes(),
                self.verify_bitwise_xor_12.log_sizes(),
            ],
        )
    }

    fn accumulate_relation_uses(self: @Blake2bClaim, ref relation_uses: RelationUsesDict) {
        let Blake2bClaim {
            blake_2_b_round,
            blake_2_b_g,
            blake_2_b_round_sigma: _,
            triple_xor_64,
            verify_bitwise_xor_12: _,
        } = self;
        // NOTE: The following components do not USE relations:
        // - blake_2_b_sigma
        // - verify_bitwise_xor_12

        blake_2_b_round.accumulate_relation_uses(ref relation_uses);
        blake_2_b_g.accumulate_relation_uses(ref relation_uses);
        triple_xor_64.accumulate_relation_uses(ref relation_uses);
    }
}

#[derive(Drop, Serde)]
pub struct Blake2bInteractionClaim {
    pub blake_2_b_round: components::blake_2_b_round::InteractionClaim,
    pub blake_2_b_g: components::blake_2_b_g::InteractionClaim,
    pub blake_2_b_round_sigma: components::blake_2_b_round_sigma::InteractionClaim,
    pub triple_xor_64: components::triple_xor_64::InteractionClaim,
    pub verify_bitwise_xor_12: components::verify_bitwise_xor_12::InteractionClaim,
}

#[generate_trait]
pub impl Blake2bInteractionClaimImpl of Blake2bInteractionClaimTrait {
    fn mix_into(self: @Blake2bInteractionClaim, ref channel: Channel) {
        self.blake_2_b_round.mix_into(ref channel);
        self.blake_2_b_g.mix_into(ref channel);
        self.blake_2_b_round_sigma.mix_into(ref channel);
        self.triple_xor_64.mix_into(ref channel);
        self.verify_bitwise_xor_12.mix_into(ref channel);
    }

    fn sum(self: @Blake2bInteractionClaim) -> QM31 {
        let mut sum = Zero::zero();
        sum += *self.blake_2_b_round.claimed_sum;
        sum += *self.blake_2_b_g.claimed_sum;
        sum += *self.blake_2_b_round_sigma.claimed_sum;
        sum += *self.triple_xor_64.claimed_sum;
        sum += *self.verify_bitwise_xor_12.claimed_sum;
        sum
    }
}

#[derive(Drop, Serde)]
pub struct Blake2bContextClaim {
    pub claim: Option<Blake2bClaim>,
}

pub impl Blake2bContextClaimImpl of ClaimTrait<Blake2bContextClaim> {
    fn mix_into(self: @Blake2bContextClaim, ref channel: Channel) {
        if let Some(claim) = self.claim {
            claim.mix_into(ref channel);
        }
    }

    fn log_sizes(self: @Blake2bContextClaim) -> TreeArray<Span<u32>> {
        if let Some(claim) = self.claim {
            claim.log_sizes()
        } else {
            array![]
        }
    }

    fn accumulate_relation_uses(self: @Blake2bContextClaim, ref relation_uses: RelationUsesDict) {
        if let Some(claim) = self.claim {
            claim.accumulate_relation_uses(ref relation_uses);
        }
    }
}


#[derive(Drop, Serde)]
pub struct Blake2bContextInteractionClaim {
    pub interaction_claim: Option<Blake2bInteractionClaim>,
}

#[generate_trait]
pub impl Blake2bContextInteractionClaimImpl of Blake2bContextInteractionClaimTrait {
    fn mix_into(self: @Blake2bContextInteractionClaim, ref channel: Channel) {
        if let Some(interaction_claim) = self.interaction_claim {
            interaction_claim.mix_into(ref channel);
        }
    }

    fn sum(self: @Blake2bContextInteractionClaim) -> QM31 {
        if let Some(interaction_claim) = self.interaction_claim {
            interaction_claim.sum()
        } else {
            Zero::zero()
        }
    }
}


#[derive(Drop)]
pub struct Blake2bContextComponents {
    components: Option<Blake2bComponents>,
}

#[generate_trait]
pub impl Blake2bContextComponentsImpl of Blake2bContextComponentsTrait {
    fn new(
        claim: @Blake2bContextClaim,
        interaction_elements: @CairoInteractionElements,
        interaction_claim: @Blake2bContextInteractionClaim,
    ) -> Blake2bContextComponents {
        if let Some(claim) = claim.claim {
            Blake2bContextComponents {
                components: Some(
                    Blake2bComponentsImpl::new(
                        claim,
                        interaction_elements,
                        interaction_claim.interaction_claim.as_snap().unwrap(),
                    ),
                ),
            }
        } else {
            Blake2bContextComponents { components: None }
        }
    }

    fn evaluate_constraints_at_point(
        self: @Blake2bContextComponents,
        ref sum: QM31,
        ref preprocessed_mask_values: PreprocessedMaskValues,
        ref trace_mask_values: ColumnSpan<Span<QM31>>,
        ref interaction_trace_mask_values: ColumnSpan<Span<QM31>>,
        random_coeff: QM31,
        point: CirclePoint<QM31>,
    ) {
        if let Option::Some(components) = self.components {
            components
                .evaluate_constraints_at_point(
                    ref sum,
                    ref preprocessed_mask_values,
                    ref trace_mask_values,
                    ref interaction_trace_mask_values,
                    random_coeff,
                    point,
                );
        }
    }
}

#[derive(Drop)]
pub struct Blake2bComponents {
    pub blake_2_b_round: components::blake_2_b_round::Component,
    pub blake_2_b_g: components::blake_2_b_g::Component,
    pub blake_2_b_round_sigma: components::blake_2_b_round_sigma::Component,
    pub triple_xor_64: components::triple_xor_64::Component,
    pub verify_bitwise_xor_12: components::verify_bitwise_xor_12::Component,
}

#[generate_trait]
pub impl Blake2bComponentsImpl of Blake2bComponentsTrait {
    fn new(
        claim: @Blake2bClaim,
        interaction_elements: @CairoInteractionElements,
        interaction_claim: @Blake2bInteractionClaim,
    ) -> Blake2bComponents {
        let blake_2_b_round_component = components::blake_2_b_round::NewComponentImpl::new(
            claim.blake_2_b_round, interaction_claim.blake_2_b_round, interaction_elements,
        );

        let blake_2_b_g_component = components::blake_2_b_g::NewComponentImpl::new(
            claim.blake_2_b_g, interaction_claim.blake_2_b_g, interaction_elements,
        );

        let blake_2_b_round_sigma_component =
            components::blake_2_b_round_sigma::NewComponentImpl::new(
            claim.blake_2_b_round_sigma,
            interaction_claim.blake_2_b_round_sigma,
            interaction_elements,
        );

        let triple_xor_64_component = components::triple_xor_64::NewComponentImpl::new(
            claim.triple_xor_64, interaction_claim.triple_xor_64, interaction_elements,
        );

        let verify_bitwise_xor_12_component =
            components::verify_bitwise_xor_12::NewComponentImpl::new(
            claim.verify_bitwise_xor_12,
            interaction_claim.verify_bitwise_xor_12,
            interaction_elements,
        );

        Blake2bComponents {
            blake_2_b_round: blake_2_b_round_component,
            blake_2_b_g: blake_2_b_g_component,
            blake_2_b_round_sigma: blake_2_b_round_sigma_component,
            triple_xor_64: triple_xor_64_component,
            verify_bitwise_xor_12: verify_bitwise_xor_12_component,
        }
    }

    fn evaluate_constraints_at_point(
        self: @Blake2bComponents,
        ref sum: QM31,
        ref preprocessed_mask_values: PreprocessedMaskValues,
        ref trace_mask_values: ColumnSpan<Span<QM31>>,
        ref interaction_trace_mask_values: ColumnSpan<Span<QM31>>,
        random_coeff: QM31,
        point: CirclePoint<QM31>,
    ) {
        self
            .blake_2_b_round
            .evaluate_constraints_at_point(
                ref sum,
                ref preprocessed_mask_values,
                ref trace_mask_values,
                ref interaction_trace_mask_values,
                random_coeff,
                point,
            );
        self
            .blake_2_b_g
            .evaluate_constraints_at_point(
                ref sum,
                ref preprocessed_mask_values,
                ref trace_mask_values,
                ref interaction_trace_mask_values,
                random_coeff,
                point,
            );
        self
            .blake_2_b_round_sigma
            .evaluate_constraints_at_point(
                ref sum,
                ref preprocessed_mask_values,
                ref trace_mask_values,
                ref interaction_trace_mask_values,
                random_coeff,
                point,
            );
        self
            .triple_xor_64
            .evaluate_constraints_at_point(
                ref sum,
                ref preprocessed_mask_values,
                ref trace_mask_values,
                ref interaction_trace_mask_values,
                random_coeff,
                point,
            );
        self
            .verify_bitwise_xor_12
            .evaluate_constraints_at_point(
                ref sum,
                ref preprocessed_mask_values,
                ref trace_mask_values,
                ref interaction_trace_mask_values,
                random_coeff,
                point,
            );
    }
}

