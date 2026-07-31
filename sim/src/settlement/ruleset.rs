//! impl-79 — `RulesetV1`: the named, versioned **product-integration baseline**.
//!
//! A frozen configuration the game's plumbing can be built and tested against. Not an
//! experiment and not a release-ready product economy: `docs/ruleset-v1-register.md`
//! enumerates the liabilities and composition hazards it knowingly carries, including
//! three release blockers.
//!
//! **Self-contained.** [`ruleset_v1`] calls no `frontier_*` constructor and no mutable
//! default: every field is written out. The ONE permitted subordinate constructor is
//! [`ContentSet::grain_flour_bread`], whose registry/ids/recipes are private and cannot
//! be written literally. Because that constructor is shared, content drift would move the
//! snapshot and any comparison literal together — so `sim/tests/ruleset_v1.rs`
//! *independently* pins the resolved good ids and both recipes it yields (AC9), and the
//! node/staple good ids below are written as resolved literals rather than read back off
//! the content set.
//!
//! **Provenance (mint-time only, not a runtime derivation).** The values transcribed here
//! are `SettlementConfig::frontier_capital()` — `frontier()` → `frontier_endogenous()` →
//! `frontier_endogenous_scaling()` → `frontier_capital()` — with exactly one flag flipped:
//! [`ChainConfig::stale_input_price_fix`] `= true` (C3R.h: off, role choice values a recipe
//! input at a frozen last-trade price and the baker class collapses). The provenance audit
//! in `sim/tests/ruleset_v1.rs` (AC8) pins that equality at mint time so a transcription
//! typo in this ~200-value literal fails loudly instead of being frozen forever; it is
//! documented as **severable** if upstream later drifts intentionally.
//!
//! **Frozen.** Once landed this function never changes. A product-economy change mints
//! `ruleset_v2()` and bumps the version; it does not mutate v1.

use super::*;

/// The v1 ruleset version number.
pub const RULESET_V1_VERSION: u32 = 1;

/// A ruleset identity tag carried from [`SettlementConfig`] into [`Settlement`].
///
/// `Some` asserts "this settlement runs a named, frozen ruleset". `Settlement::generate`
/// rejects any tagged config that is not equal to the pinned snapshot, so a caller cannot
/// mutate a `SettlementConfig` and keep the label. `None` (every other config) emits zero
/// digest bytes, so no existing byte stream moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RulesetVersion(pub u32);

impl RulesetVersion {
    /// The v1 tag.
    pub const V1: Self = Self(RULESET_V1_VERSION);
}

/// The **resolved, self-contained** `RulesetV1` snapshot. See the module docs.
pub fn ruleset_v1() -> SettlementConfig {
    // The chain's grain intermediate resolves to id 7 and WOOD to the lab id 2; both are
    // written out rather than read off the content set (AC9 pins the resolution).
    const GRAIN_GOOD: GoodId = GoodId(7);
    SettlementConfig {
        width: 64,
        height: 1,
        exchange: Pos { x: 0, y: 0 },
        exchange_cap: 1_000_000,
        nodes: vec![
            NodeSpec {
                good: GRAIN_GOOD,
                pos: Pos { x: 2, y: 0 },
                stock: 8_000,
                regen: 64,
                cap: 8_000,
            },
            NodeSpec {
                good: WOOD,
                pos: Pos { x: 3, y: 0 },
                stock: 8_000,
                regen: 64,
                cap: 8_000,
            },
        ],
        gatherers: 24,
        consumers: 44,
        carry_cap: 6,
        move_speed: 1,
        starting_gold_gatherer: 60,
        starting_gold_consumer: 60,
        gatherer_food_buffer: 0,
        gatherer_wood_buffer: 0,
        consumer_food_buffer: 0,
        consumer_wood_endowment: 0,
        gatherer_time_preference_base_bps: 400,
        consumer_time_preference_base_bps: 400,
        leisure_weight_base_bps: 3_000,
        forecast_bias_base_bps: 10_000,
        forecast_bias_jitter_bps: 4_000,
        // REGISTER ITEM 1 (release blocker): `hunger_critical = need_max + 1` — starvation
        // is unreachable colony-wide. Famine can kill nobody on this baseline.
        dynamics: NeedDynamics {
            need_max: 12,
            hunger_deplete: 2,
            warmth_deplete: 1,
            hunger_per_food: 3,
            warmth_per_wood: 2,
            rest_per_labor: 2,
            rest_recover: 3,
            hunger_critical: 13,
            death_window: 3,
        },
        resident_traders: Vec::new(),
        chain: Some(ChainConfig {
            // The ONE permitted subordinate constructor (private registry/ids/recipes).
            content: ContentSet::grain_flour_bread(),
            millers: 0,
            bakers: 0,
            latent_millers: 3,
            latent_bakers: 3,
            operating_cost: 1,
            bread_is_staple: true,
            // REGISTER ITEM 7: raw grain is a directly-edible subsistence floor, which makes
            // the roundabout chain optional specialization. Load-bearing and coupled to
            // register item 10 — L1 is `retire_food_mints` PLUS this turned off.
            subsistence_on_grain: true,
            own_labor_subsistence: false,
            forage_yield: 0,
            forage_hunger_in: 8,
            forage_hunger_out: 4,
            forage_commons: None,
            own_use_cultivation: false,
            cultivate_hunger_in: 10,
            cultivate_hunger_out: 6,
            cultivate_consume: 0,
            cultivate_patience: 4,
            cultivation_sells_surplus: false,
            multigood_money: false,
            household_barter_cultivation: false,
            endogenous_cultivation_entry: false,
            cultivation_skill: false,
            profit_driven_retention: false,
            return_window: 48,
            retention_margin_bps: 0,
            retention_material_floor: 2,
            skill_gain: 50,
            skill_decay: 5,
            skill_cap: 1_000,
            skill_haul_ceiling: 2,
            durable_cultivation_tool: false,
            tool_build_patience: 12,
            cultivation_tool_haul_ceiling: 3,
            cultivation_tool_non_durable: false,
            endowed_cultivation_capital: false,
            endowed_tool_count: 0,
            cultivation_tool_inheritance: true,
            voluntary_cultivation_commitment: false,
            commitment_term: 48,
            commitment_entry_floor: 2,
            commitment_fiat_pin: 0,
            commitment_norm_spread: false,
            abandonable_norm: false,
            group_payoff_imitation: false,
            fixed_commitment_norm_prevalence: None,
            commitment_seed_share_bps: 1_500,
            imitation_period: 24,
            imitation_window: 48,
            imitation_margin_bps: 1_500,
            imitation_radius: 1,
            imitation_max_models: 8,
            food_window_target: 48,
            no_imitation: false,
            random_imitation: false,
            salt_in_score: false,
            private_land_tenure: false,
            land_idle_limit: 12,
            harvest_gate: true,
            forfeit_on_idle: true,
            reclaim_reserved_for_prior_owner: false,
            land_good_plots: 4,
            land_marginal_plots: 44,
            land_marginal_regen: 12,
            secure_land_tenure: false,
            inheritance_regime: InheritanceRegime::Impartible,
            land_market: false,
            mortal_landowner_demography: false,
            rival_subsistence_commons: false,
            rival_subsistence_commons_phi_bps: 0,
            // REGISTER ITEM 2b (release blocker): with wage labor off, buyers have no
            // recurring income — v1 runs on seeded gold and mints, which is a subsistence
            // colony with a market attached, not a circular flow.
            wage_labor: false,
            wage_labor_mode: WageLaborMode::Voluntary,
            share_tenancy: false,
            share_tenancy_mode: ShareTenancyMode::Voluntary,
            share_forward_provisioning: false,
            share_contract_succession: false,
            in_kind_wage: false,
            // REGISTER ITEM 1 (release blocker): the mortal chain-producer gate is OFF.
            mortal_chain_producers: false,
            mortal_producer_inheritance: false,
            mortal_producer_tool_inheritance: true,
            producer_house_cap: 2,
            earned_provisioning: false,
            producer_stock_provisioning_control: false,
            birth_stock_saving: false,
            birth_stock_saving_mode: BirthStockSavingMode::Off,
            saving_allocation_obs: false,
            birth_gate_obs: false,
            share_bps: 5_000,
            share_term: 12,
            land_carrying_cost: 1,
            land_price_cap_factor: 1,
            // v2 HAZARD: `retire_food_mints` (L1) composed onto v1's L2 COLLAPSES the chain
            // (C3R.h cut 2, `baker_roundtrip_2x2.rs:3-26`). Register item 10.
            retire_food_mints: false,
            acquisition_ledger: false,
            capital_advance: false,
            // REGISTER ITEM 5: a satiation patch, not a spoilage model.
            perishable_decay_bps: 1_500,
            subsistence_advance: false,
            input_advance: false,
            recurring_motive: true,
            project_input_bids: true,
            // REGISTER ITEM 3: a producer staple + WOOD floor, minted before the market.
            producer_subsistence: 4,
            productive_reentry: true,
            reentry_hunger_in: 8,
            reentry_hunger_out: 4,
            tool_acquisition_eligibility: true,
            producible_capital: true,
            // REGISTER ITEM 8: retains the S7 settlement-level cardinal capital planner.
            per_agent_capital: false,
            entrepreneurial_forecasts: false,
            // THE ONE DELTA from the provenance base. REGISTER ITEM 9: an optimistic
            // appraisal proxy (the minimum non-self holder reservation ask), not an
            // executable quote.
            stale_input_price_fix: true,
            capital_payback_cycles: 16,
            tool_build_wood: 6,
            tool_build_labor: 4,
            capital_build_hunger_max: 4,
            throughput: 1,
            miller_grain_buffer: 0,
            baker_flour_buffer: 0,
            // REGISTER ITEM 6: the assisted cold start.
            latent_flour_seed: 12,
            bread_buffer: 8,
            seeded_surplus_bread: 0,
            consumer_staple_buffer: 2,
            wood_buffer: 48,
            consumer_wood_buffer: 1,
            producer_gold: 16,
            scholars: 0,
            confectioners: 0,
            tier2_threshold: 0,
            scholar_grain_buffer: 0,
            confectioner_flour_buffer: 0,
            cycle_a_producers: 0,
            cycle_b_producers: 0,
            cycle_c_producers: 0,
            cycle_a_input_buffer: 0,
            cycle_b_input_buffer: 0,
            cycle_c_input_buffer: 0,
            gatherer_food_cushion: 0,
            emergency_hunger_threshold: 0,
            birth_stock_ignition_at: None,
            producer_house_starting_staple: 0,
            producer_support_until_tick: None,
            satiated_surplus_ask_at: None,
            satiated_surplus_ask_scope: SurplusAskScope::AllGoods,
        }),
        // REGISTER ITEM 4: the lineage hearth is a mint. Only lineage members get a
        // lifespan, so every non-lineage colonist is immortal (register item 1).
        demography: Some(DemographyConfig {
            households: vec![
                HouseholdSpec {
                    founders: 2,
                    time_preference_base_bps: 500,
                    food_provision: 3,
                    wood_provision: 3,
                    starting_gold: 60,
                    starting_food: 8,
                    starting_wood: 6,
                },
                HouseholdSpec {
                    founders: 2,
                    time_preference_base_bps: 9_400,
                    food_provision: 3,
                    wood_provision: 0,
                    starting_gold: 60,
                    starting_food: 8,
                    starting_wood: 6,
                },
            ],
            ticks_per_year: 6,
            old_age_onset_years: 3,
            lifespan_span_years: 3,
            birth_interval: 4,
            birth_hunger_ceiling: 12,
            max_household_size: 8,
            child_food_endowment: 4,
            child_gold_endowment: 16,
            mutation_delta_bps: 200,
            spatial_households: false,
        }),
        // REGISTER ITEM 2 (release blocker): money is DESIGNATED gold (`barter = None` plus
        // seeded endowments), not emergent.
        barter: None,
        m3: false,
        bank: None,
        cycle: None,
        tender_bench: None,
        tax: None,
        closed_circulation: false,
        ruleset_version: Some(RulesetVersion::V1),
    }
}
