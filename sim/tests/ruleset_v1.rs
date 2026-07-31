//! impl-79 — the `RulesetV1` product lane.
//!
//! Three things live here, in the order the milestone requires them:
//!
//! 1. **Identity** — the frozen-value pin (AC2), the mint-time provenance audit (AC8), the
//!    independent `ContentSet` pin (AC9), the enumerated diagnostic/research-lever guard
//!    (AC7), the non-forgeability rejection (AC3), and the digest/accessor carry (AC5).
//! 2. **The §6 chain-integration viability gate** (AC4) — a PERMANENT test, not a one-off
//!    pre-mint check. Its constants are frozen in `docs/impl-ruleset-v1.md` §6 (taken from
//!    `baker_roundtrip_2x2.rs:31-40`, chosen for C3R.h before RulesetV1 existed) and may not
//!    be changed to make it pass. It certifies the production chain composes and RUNS on this
//!    config; it does **not** certify a market economy — see release blocker 2b (buyer
//!    income) in `docs/ruleset-v1-register.md`.
//! 3. **The product golden** — one consolidated fixture pinning the digest on the gate seed
//!    set at the gate horizon. Product goldens are IMMUTABLE under a given version: a moved
//!    product golden is either a bug to revert or a `v2` mint, never a regeneration.

use econ::project::{Recipe, RecipeId};
use sim::{
    ruleset_v1, ChainConfig, ContentSet, GoodId, RulesetVersion, Settlement, SettlementConfig,
    Vocation, RULESET_V1_VERSION,
};

// ---------------------------------------------------------------------------
// 1. IDENTITY
// ---------------------------------------------------------------------------

/// FNV-1a 64 over the pretty-`Debug` rendering of a config — a value-complete canonical
/// form (`derive(Debug)` prints every field of every nested struct, including
/// `ContentSet`'s private registry/ids/recipes).
fn config_hash(cfg: &SettlementConfig) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in format!("{cfg:#?}").as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// AC2 — the frozen-value pin. `ruleset_v1()` is self-contained, so a VALUE change reaching
/// this hash is either an edit to `ruleset.rs` itself or drift in the one permitted
/// subordinate constructor (`ContentSet::grain_flour_bread`, independently pinned by
/// [`content_set_pin`]). v1 is FROZEN: for either of those, revert the edit or mint a `v2` —
/// never re-pin.
///
/// There is a third, non-semantic way to move it, because the hash is taken over a
/// pretty-`Debug` *rendering* and not over the values directly: a field rename or reorder in
/// `SettlementConfig`/`ChainConfig`, or a `Debug` change in a nested type. That case is
/// distinguishable, not a loophole — it is rendering drift ONLY when all three hold:
/// [`mint_time_provenance`] is still green (it compares by `PartialEq`, so it is
/// rendering-independent), [`product_golden_ruleset_v1`] has not moved (the digest is over
/// `canonical_bytes`, not `Debug`), and the `ruleset.rs` diff adds, removes, and retypes
/// nothing. Only then is re-pinning correct, and the re-pin must say which rename caused it.
const FROZEN_CONFIG_HASH: u64 = 0xe9f1_2412_a96e_669f;

#[test]
fn frozen_value_pin() {
    let cfg = ruleset_v1();
    assert_eq!(RULESET_V1_VERSION, 1);
    assert_eq!(cfg.ruleset_version, Some(RulesetVersion::V1));
    assert_eq!(
        config_hash(&cfg),
        FROZEN_CONFIG_HASH,
        "the frozen RulesetV1 snapshot moved. v1 never changes: revert the edit, or mint a \
         ruleset_v2() and bump the version. Do NOT re-pin this hash for a value change. The \
         one exception is pure Debug-RENDERING drift (a field rename/reorder or a nested \
         Debug change, with no value touched) — and only when mint_time_provenance is green, \
         the product golden has not moved, and the ruleset.rs diff shows no value edit. \
         Actual config:\n{cfg:#?}"
    );
}

/// AC8 — the mint-time provenance audit. `ruleset_v1()`, version tag aside, is
/// `frontier_capital()` with only `stale_input_price_fix` flipped. This exists to catch a
/// transcription typo in the ~200-value literal, which [`frozen_value_pin`] would otherwise
/// faithfully freeze forever. The two fail in OPPOSITE patterns — pin alone failing means
/// *v1 changed*; provenance alone failing means *upstream drifted* — so this is diagnostic,
/// not circular.
///
/// **Severable.** If `frontier_capital()` is later changed intentionally, delete this test
/// (with a note); the frozen pin, not this, is what defines v1.
#[test]
fn mint_time_provenance() {
    let mut base = SettlementConfig::frontier_capital();
    assert_eq!(
        base.ruleset_version, None,
        "the provenance base must be untagged"
    );
    let chain = base
        .chain
        .as_mut()
        .expect("frontier_capital carries a chain");
    assert!(
        !chain.stale_input_price_fix,
        "the delta must be a real flip: the base has the L2 fix OFF (mod.rs:1708)"
    );
    chain.stale_input_price_fix = true;
    base.ruleset_version = Some(RulesetVersion::V1);
    assert_eq!(
        base,
        ruleset_v1(),
        "the v1 literal is no longer frontier_capital() + the one flag. Either the literal \
         carries a transcription typo (fix the literal), or upstream drifted intentionally \
         (then this audit is severable — delete it and say so)."
    );
}

/// AC9 — independently pin the resolved goods and full recipes of the ONE permitted
/// subordinate constructor. Without this, content drift would move the snapshot and any
/// comparison literal TOGETHER and the pin would still pass.
#[test]
fn content_set_pin() {
    let content = ContentSet::grain_flour_bread();
    let (grain, flour, bread, mill, oven) =
        (GoodId(7), GoodId(8), GoodId(9), GoodId(10), GoodId(11));
    assert_eq!(content.grain(), grain);
    assert_eq!(content.flour(), flour);
    assert_eq!(content.bread(), bread);
    assert_eq!(content.mill(), mill);
    assert_eq!(content.oven(), oven);
    assert_eq!(
        content.goods(),
        vec![grain, flour, bread, mill, oven],
        "the conserved chain goods moved"
    );
    assert_eq!(
        content.good_entries(),
        vec![
            ("grain", grain),
            ("flour", flour),
            ("bread", bread),
            ("mill", mill),
            ("oven", oven),
        ],
        "the interned name→id catalog moved"
    );
    assert_eq!(
        content.recipes().to_vec(),
        vec![
            Recipe {
                id: RecipeId::Mill,
                name: "Mill",
                labor: 1,
                input_good: Some((grain, 1)),
                required_tool: Some(mill),
                output_good: flour,
                output_qty: 3,
                enabled: true,
            },
            Recipe {
                id: RecipeId::Bake,
                name: "Bake",
                labor: 1,
                input_good: Some((flour, 1)),
                required_tool: Some(oven),
                output_good: bread,
                output_qty: 3,
                enabled: true,
            },
        ],
        "the chain recipes moved — the snapshot's resolved economy is not what v1 froze"
    );
    // The node/staple ids `ruleset.rs` writes out as literals resolve to this content.
    let cfg = ruleset_v1();
    assert_eq!(cfg.nodes[0].good, grain);
    assert_eq!(
        cfg.chain.as_ref().expect("v1 carries a chain").content,
        content
    );
}

/// AC3 — a named ruleset is non-forgeable: `generate` rejects a version-tagged config that
/// is not equal to the pinned snapshot.
#[test]
#[should_panic(expected = "is not equal to the pinned")]
fn generation_rejects_a_forged_version_tag() {
    let mut forged = ruleset_v1();
    forged
        .chain
        .as_mut()
        .expect("v1 carries a chain")
        .producer_gold += 1;
    let _ = Settlement::generate(3, &forged);
}

/// AC3 — the check sits AHEAD of the finance early return, so a tagged finance config
/// cannot skip it (`generation.rs:25-26`).
#[test]
#[should_panic(expected = "is not equal to the pinned")]
fn generation_rejects_a_tagged_finance_config() {
    let mut forged = SettlementConfig::credit_cycle();
    forged.ruleset_version = Some(RulesetVersion::V1);
    let _ = Settlement::generate(3, &forged);
}

/// AC3 — an unknown version is rejected too: equality with the pinned snapshot is the whole
/// test, and only v1 is pinned.
#[test]
#[should_panic(expected = "is not equal to the pinned")]
fn generation_rejects_an_unknown_version() {
    let mut forged = ruleset_v1();
    forged.ruleset_version = Some(RulesetVersion(2));
    let _ = Settlement::generate(3, &forged);
}

/// AC5 — the version reaches the digest (ON-only tag 38) and is readable. `None` emits
/// ZERO bytes: the ON stream is the OFF stream with exactly `[38, 1, 0, 0, 0]` spliced in
/// at one position, which is why no existing golden can move.
#[test]
fn version_reaches_the_digest_and_is_readable() {
    let on = Settlement::generate(3, &ruleset_v1());
    let off = Settlement::generate(3, &untagged_v1());

    assert_eq!(on.ruleset_version(), Some(RulesetVersion::V1));
    assert_eq!(off.ruleset_version(), None);

    let (on_bytes, off_bytes) = (on.canonical_bytes(), off.canonical_bytes());
    assert_ne!(on_bytes, off_bytes, "the tag must reach canonical_bytes");
    let split = on_bytes
        .iter()
        .zip(off_bytes.iter())
        .position(|(a, b)| a != b)
        .expect("the streams must differ somewhere");
    assert_eq!(
        &on_bytes[split..split + 5],
        &[38u8, 1, 0, 0, 0],
        "tag 38 + the little-endian version word is the entire ON footprint"
    );
    assert_eq!(
        &on_bytes[split + 5..],
        &off_bytes[split..],
        "the tag is purely additive — OFF emits zero bytes, so no existing stream moves"
    );
    assert_ne!(on.digest(), off.digest());
}

/// The matched control: a COPY of the frozen snapshot with only `stale_input_price_fix`
/// flipped off and the version unset — deliberately NOT a fresh call to a live constructor,
/// which would drift away from the snapshot under it.
fn matched_control() -> SettlementConfig {
    let mut cfg = untagged_v1();
    cfg.chain
        .as_mut()
        .expect("the v1 snapshot carries a chain")
        .stale_input_price_fix = false;
    cfg
}

/// The frozen snapshot with the version tag removed and nothing else changed — the shared
/// base of the control and of the "None emits zero bytes" identity check.
fn untagged_v1() -> SettlementConfig {
    let mut cfg = ruleset_v1();
    cfg.ruleset_version = None;
    cfg
}

/// AC7 — an ENUMERATED assertion that every diagnostic-only flag and excluded research
/// lever is off in `ruleset_v1()`, via an exhaustive destructure (no `..`) of BOTH
/// `SettlementConfig` and `ChainConfig`. `closed_circulation` is a *top-level* field, so a
/// chain-only guard could not classify it.
///
/// Adding a field to either struct is a compile error here until it is classified: bound and
/// asserted OFF (a diagnostic/research lever), or `_`-bound as a shipped v1 mechanism or
/// magnitude — whose exact value is pinned by [`frozen_value_pin`], so `_` here loses
/// nothing. A future flag therefore forces a decision in this test rather than silently
/// escaping into the product baseline.
#[test]
fn diagnostic_and_research_levers_are_off() {
    let cfg = ruleset_v1();
    let SettlementConfig {
        // OFF — an excluded overlay or observation gate:
        barter,
        m3,
        bank,
        cycle,
        tender_bench,
        tax,
        closed_circulation,
        // SHIPPED v1 geometry, roster, culture, and overlays (values pinned by AC2):
        width: _,
        height: _,
        exchange: _,
        exchange_cap: _,
        nodes: _,
        gatherers: _,
        consumers: _,
        carry_cap: _,
        move_speed: _,
        starting_gold_gatherer: _,
        starting_gold_consumer: _,
        gatherer_food_buffer: _,
        gatherer_wood_buffer: _,
        consumer_food_buffer: _,
        consumer_wood_endowment: _,
        gatherer_time_preference_base_bps: _,
        consumer_time_preference_base_bps: _,
        leisure_weight_base_bps: _,
        forecast_bias_base_bps: _,
        forecast_bias_jitter_bps: _,
        dynamics: _,
        resident_traders: _,
        chain: _,
        demography: _,
        // The identity tag itself, asserted by `frozen_value_pin`.
        ruleset_version: _,
    } = &cfg;

    // `barter = None` is register item 2 (release blocker): money is DESIGNATED, not
    // emergent. The finance overlays are excluded outright — v1 is a spatial colony.
    assert!(barter.is_none(), "v1 is a designated-money settlement");
    assert!(!m3, "the M3 ledger is not part of v1");
    assert!(
        bank.is_none() && cycle.is_none(),
        "no finance overlay in v1"
    );
    assert!(
        tender_bench.is_none() && tax.is_none(),
        "no bench/tax in v1"
    );
    assert!(
        !closed_circulation,
        "DH.a closed circulation is an observation instrument"
    );

    let ChainConfig {
        // OFF — excluded research levers and diagnostic-only observation gates:
        own_labor_subsistence,
        forage_commons,
        own_use_cultivation,
        cultivation_sells_surplus,
        multigood_money,
        household_barter_cultivation,
        endogenous_cultivation_entry,
        cultivation_skill,
        profit_driven_retention,
        durable_cultivation_tool,
        cultivation_tool_non_durable,
        endowed_cultivation_capital,
        endowed_tool_count,
        voluntary_cultivation_commitment,
        commitment_fiat_pin,
        commitment_norm_spread,
        abandonable_norm,
        group_payoff_imitation,
        fixed_commitment_norm_prevalence,
        no_imitation,
        random_imitation,
        salt_in_score,
        private_land_tenure,
        reclaim_reserved_for_prior_owner,
        secure_land_tenure,
        land_market,
        mortal_landowner_demography,
        rival_subsistence_commons,
        rival_subsistence_commons_phi_bps,
        wage_labor,
        share_tenancy,
        share_forward_provisioning,
        share_contract_succession,
        in_kind_wage,
        mortal_chain_producers,
        mortal_producer_inheritance,
        earned_provisioning,
        producer_stock_provisioning_control,
        birth_stock_saving,
        saving_allocation_obs,
        birth_gate_obs,
        retire_food_mints,
        acquisition_ledger,
        capital_advance,
        subsistence_advance,
        input_advance,
        per_agent_capital,
        entrepreneurial_forecasts,
        seeded_surplus_bread,
        gatherer_food_cushion,
        emergency_hunger_threshold,
        birth_stock_ignition_at,
        producer_house_starting_staple,
        producer_support_until_tick,
        satiated_surplus_ask_at,
        // ON — the shipped v1 mechanisms. The L2 delta and known liabilities are
        // registered; the remaining mechanisms are inherited from the provenance base.
        // Their being on is part of the frozen baseline, not a claim that each has its own
        // register entry.
        stale_input_price_fix,
        recurring_motive,
        project_input_bids,
        subsistence_on_grain,
        productive_reentry,
        tool_acquisition_eligibility,
        producible_capital,
        bread_is_staple,
        // SHIPPED v1 magnitudes and inert knobs of off levers (values pinned by AC2):
        content: _,
        millers: _,
        bakers: _,
        latent_millers: _,
        latent_bakers: _,
        operating_cost: _,
        forage_yield: _,
        forage_hunger_in: _,
        forage_hunger_out: _,
        cultivate_hunger_in: _,
        cultivate_hunger_out: _,
        cultivate_consume: _,
        cultivate_patience: _,
        return_window: _,
        retention_margin_bps: _,
        retention_material_floor: _,
        skill_gain: _,
        skill_decay: _,
        skill_cap: _,
        skill_haul_ceiling: _,
        tool_build_patience: _,
        cultivation_tool_haul_ceiling: _,
        cultivation_tool_inheritance: _,
        commitment_term: _,
        commitment_entry_floor: _,
        commitment_seed_share_bps: _,
        imitation_period: _,
        imitation_window: _,
        imitation_margin_bps: _,
        imitation_radius: _,
        imitation_max_models: _,
        food_window_target: _,
        land_idle_limit: _,
        harvest_gate: _,
        forfeit_on_idle: _,
        land_good_plots: _,
        land_marginal_plots: _,
        land_marginal_regen: _,
        inheritance_regime: _,
        wage_labor_mode: _,
        share_tenancy_mode: _,
        mortal_producer_tool_inheritance: _,
        producer_house_cap: _,
        birth_stock_saving_mode: _,
        share_bps: _,
        share_term: _,
        land_carrying_cost: _,
        land_price_cap_factor: _,
        perishable_decay_bps: _,
        producer_subsistence: _,
        reentry_hunger_in: _,
        reentry_hunger_out: _,
        capital_payback_cycles: _,
        tool_build_wood: _,
        tool_build_labor: _,
        capital_build_hunger_max: _,
        throughput: _,
        miller_grain_buffer: _,
        baker_flour_buffer: _,
        latent_flour_seed: _,
        bread_buffer: _,
        consumer_staple_buffer: _,
        wood_buffer: _,
        consumer_wood_buffer: _,
        producer_gold: _,
        scholars: _,
        confectioners: _,
        tier2_threshold: _,
        scholar_grain_buffer: _,
        confectioner_flour_buffer: _,
        cycle_a_producers: _,
        cycle_b_producers: _,
        cycle_c_producers: _,
        cycle_a_input_buffer: _,
        cycle_b_input_buffer: _,
        cycle_c_input_buffer: _,
        satiated_surplus_ask_scope: _,
    } = cfg.chain.as_ref().expect("v1 carries a chain");

    for (name, off) in [
        ("own_labor_subsistence", *own_labor_subsistence),
        ("own_use_cultivation", *own_use_cultivation),
        ("cultivation_sells_surplus", *cultivation_sells_surplus),
        ("multigood_money", *multigood_money),
        (
            "household_barter_cultivation",
            *household_barter_cultivation,
        ),
        (
            "endogenous_cultivation_entry",
            *endogenous_cultivation_entry,
        ),
        ("cultivation_skill", *cultivation_skill),
        ("profit_driven_retention", *profit_driven_retention),
        ("durable_cultivation_tool", *durable_cultivation_tool),
        (
            "cultivation_tool_non_durable",
            *cultivation_tool_non_durable,
        ),
        ("endowed_cultivation_capital", *endowed_cultivation_capital),
        (
            "voluntary_cultivation_commitment",
            *voluntary_cultivation_commitment,
        ),
        ("commitment_norm_spread", *commitment_norm_spread),
        ("abandonable_norm", *abandonable_norm),
        ("group_payoff_imitation", *group_payoff_imitation),
        ("no_imitation", *no_imitation),
        ("random_imitation", *random_imitation),
        ("salt_in_score", *salt_in_score),
        ("private_land_tenure", *private_land_tenure),
        (
            "reclaim_reserved_for_prior_owner",
            *reclaim_reserved_for_prior_owner,
        ),
        ("secure_land_tenure", *secure_land_tenure),
        ("land_market", *land_market),
        ("mortal_landowner_demography", *mortal_landowner_demography),
        ("rival_subsistence_commons", *rival_subsistence_commons),
        ("wage_labor", *wage_labor),
        ("share_tenancy", *share_tenancy),
        ("share_forward_provisioning", *share_forward_provisioning),
        ("share_contract_succession", *share_contract_succession),
        ("in_kind_wage", *in_kind_wage),
        ("mortal_chain_producers", *mortal_chain_producers),
        ("mortal_producer_inheritance", *mortal_producer_inheritance),
        ("earned_provisioning", *earned_provisioning),
        (
            "producer_stock_provisioning_control",
            *producer_stock_provisioning_control,
        ),
        ("birth_stock_saving", *birth_stock_saving),
        ("saving_allocation_obs", *saving_allocation_obs),
        ("birth_gate_obs", *birth_gate_obs),
        ("retire_food_mints", *retire_food_mints),
        ("acquisition_ledger", *acquisition_ledger),
        ("capital_advance", *capital_advance),
        ("subsistence_advance", *subsistence_advance),
        ("input_advance", *input_advance),
        ("per_agent_capital", *per_agent_capital),
        ("entrepreneurial_forecasts", *entrepreneurial_forecasts),
    ] {
        assert!(
            !off,
            "{name} is a diagnostic/research lever and must be off in RulesetV1"
        );
    }

    assert!(
        forage_commons.is_none()
            && fixed_commitment_norm_prevalence.is_none()
            && birth_stock_ignition_at.is_none()
            && producer_support_until_tick.is_none()
            && satiated_surplus_ask_at.is_none(),
        "every optional research lever must be unset in RulesetV1"
    );
    assert_eq!(
        (
            *endowed_tool_count,
            *commitment_fiat_pin,
            *rival_subsistence_commons_phi_bps,
            *seeded_surplus_bread,
            *gatherer_food_cushion,
            *emergency_hunger_threshold,
            *producer_house_starting_staple,
        ),
        (0, 0, 0, 0, 0, 0, 0),
        "every research-lever magnitude must be zero in RulesetV1"
    );

    // The shipped mechanisms, asserted positively so a silent flip is caught here too.
    assert!(
        *stale_input_price_fix,
        "the L2 fix is THE delta v1 exists to adopt"
    );
    assert!(
        *recurring_motive
            && *project_input_bids
            && *subsistence_on_grain
            && *productive_reentry
            && *tool_acquisition_eligibility
            && *producible_capital
            && *bread_is_staple,
        "v1's shipped chain mechanisms must stay on"
    );
}

// ---------------------------------------------------------------------------
// 2. THE §6 CHAIN-INTEGRATION VIABILITY GATE
//
// CONSTANTS FROZEN IN THE SPEC. Do not change them to make the gate pass; a gate
// failure is a stop-and-report that BLOCKS v1, and its failure must never be
// converted into the expected golden.
// ---------------------------------------------------------------------------

const SEEDS: [u64; 5] = [3, 7, 11, 19, 23];
const HORIZON: u64 = 2_400;
const FINAL_WINDOW: u64 = 160;
const PRODUCE_FLOOR: u64 = 300;

/// What one arm/seed measured. Every field is a §6 predicate input; nothing here is a
/// derived verdict, so the printed table is auditable independently of `passes`.
struct GateRun {
    conserves: bool,
    money_conserves: bool,
    window_min_millers: usize,
    window_min_bakers: usize,
    window_flour_produced: u64,
    window_bread_produced: u64,
    window_min_baker_gold: u64,
    tools_built: u64,
    acquired_tool_actors: usize,
    nonlineage_survivors: usize,
    window_flour_gold_spent: u64,
    /// Role-choice appraisals that got past the OUTPUT-price lookup
    /// (`attempts − price_absent`). With `stale_input_price_fix` ON these are exactly the
    /// calls into `fresh_input_ask`, i.e. the corrected branch actually running on THIS
    /// config (`phases.rs:2304-2340`). With the fix OFF the same count exists but that
    /// branch does not, so the CONTROL's number is not an L2 measurement — it is reported
    /// for symmetry, and only the v1 arm's is asserted on.
    output_priced_appraisals: u64,
    digest: u64,
}

/// The measured economy of one arm — see [`GateRun::behaviour`].
type Behaviour = (usize, usize, u64, u64, u64, u64, usize, u64);

impl GateRun {
    fn conservation(&self) -> bool {
        self.conserves && self.money_conserves
    }
    /// Window-based, not point-sampled.
    fn chain_liveness(&self) -> bool {
        self.window_min_millers > 0 && self.window_min_bakers > 0
    }
    /// Mints are booked to `report.endowment`, NOT `produced_of`, so a hearth cannot fake
    /// this floor.
    fn operation(&self) -> bool {
        self.window_flour_produced > 0 && self.window_bread_produced >= PRODUCE_FLOOR
    }
    /// BOUNDED-HORIZON liquidity, not permanent solvency.
    fn liquidity(&self) -> bool {
        self.window_min_baker_gold > 0
    }
    /// Exercised, not merely possible. Both halves are CUMULATIVE by design: `tools_built`
    /// never decreases (tools are durable) and the `acquired_tool` marker is never cleared,
    /// so this records that acquisition *was* exercised over the run, not that a holder is
    /// alive at the horizon. Every other `acquired_tool_of` call site in the workspace reads
    /// it the same unfiltered way (`producible_capital.rs:288`, `money_coemergence.rs:626`).
    fn capital(&self) -> bool {
        self.tools_built > 0 && self.acquired_tool_actors >= 1
    }
    /// WANT-SIDE LIVENESS, not fulfilled market demand. Bread *sales* are explicitly NOT the
    /// predicate: under the L2 fix bread is the eaten staple and the round trip is
    /// cash-negative (`baker_roundtrip_2x2.rs:3-26`), so a zero-sales seed would false-fail.
    ///
    /// **The survivor conjunct is non-binding on v1 today**: starvation is unreachable
    /// colony-wide and only lineage members get lifespans, so all 74 non-lineage colonists
    /// are immortal (register item 1, a release blocker) and this reads 74 on every seed of
    /// both arms. It is the frozen §6 predicate and stays as written — it starts binding the
    /// moment that blocker is removed; until then `window_flour_gold_spent > 0` is what
    /// actually decides this predicate.
    fn demand(&self) -> bool {
        self.nonlineage_survivors > 0 && self.window_flour_gold_spent > 0
    }
    /// The measured economy, identity tags aside — what §6 criterion 3's "the paired runs
    /// diverge" has to mean here. No digest comparison can serve, and not only because of
    /// the version: the v1 arm emits tag 38 where the control unsets the version, *and* the
    /// delta flag is itself canonical identity (tag 36), so even an untagged-v1 third arm
    /// splits from the control before either economy takes a tick. Both halves of that are
    /// proved by [`no_paired_digest_comparison_can_measure_divergence`]. This tuple is
    /// behaviour only, so a behaviourally-inert `stale_input_price_fix` collapses it to
    /// equality and the assertion trips.
    fn behaviour(&self) -> Behaviour {
        (
            self.window_min_millers,
            self.window_min_bakers,
            self.window_flour_produced,
            self.window_bread_produced,
            self.window_min_baker_gold,
            self.tools_built,
            self.acquired_tool_actors,
            self.window_flour_gold_spent,
        )
    }
    fn passes(&self) -> bool {
        self.conservation()
            && self.chain_liveness()
            && self.operation()
            && self.liquidity()
            && self.capital()
            && self.demand()
    }
    fn failures(&self) -> String {
        let mut out = Vec::new();
        for (name, ok) in [
            ("conservation", self.conservation()),
            ("chain_liveness", self.chain_liveness()),
            ("operation", self.operation()),
            ("bounded_horizon_liquidity", self.liquidity()),
            ("capital_exercised", self.capital()),
            ("want_side_liveness", self.demand()),
        ] {
            if !ok {
                out.push(name);
            }
        }
        out.join(",")
    }
}

/// Total gold held by the currently-Baker class — the liquidity signal, sampled every tick
/// of the final window (the predicate is "through the window", not "at the end").
fn baker_class_gold(s: &Settlement) -> u64 {
    (0..s.population())
        .filter(|&i| s.is_alive(i) && s.vocation_of(i) == Some(Vocation::Baker))
        .filter_map(|i| s.colonist_id(i))
        .filter_map(|id| s.society().agents.get(id))
        .fold(0u64, |acc, agent| acc.saturating_add(agent.gold.0))
}

fn run_gate_arm(seed: u64, cfg: &SettlementConfig) -> GateRun {
    let content = &cfg
        .chain
        .as_ref()
        .expect("the gate arms carry a chain")
        .content;
    let (flour, bread) = (content.flour(), content.bread());
    let window_start = HORIZON - FINAL_WINDOW;

    let mut s = Settlement::generate(seed, cfg);
    let mut conserves = true;
    let mut money_conserves = true;
    let mut window_min_millers = usize::MAX;
    let mut window_min_bakers = usize::MAX;
    let mut window_min_baker_gold = u64::MAX;
    let mut window_flour_produced = 0u64;
    let mut window_bread_produced = 0u64;
    let mut window_start_spent = 0u64;

    for tick in 0..HORIZON {
        if tick == window_start {
            window_start_spent = s.baker_round_trip().flour_gold_spent;
        }
        let report = s.econ_tick();
        conserves &= report.conserves();
        money_conserves &= report.money_conserves();
        if tick >= window_start {
            window_flour_produced += report.produced_of(flour);
            window_bread_produced += report.produced_of(bread);
            window_min_millers = window_min_millers.min(s.living_count(Vocation::Miller));
            window_min_bakers = window_min_bakers.min(s.living_count(Vocation::Baker));
            window_min_baker_gold = window_min_baker_gold.min(baker_class_gold(&s));
        }
    }

    let diag = s.role_choice_diag();
    GateRun {
        conserves,
        money_conserves,
        window_min_millers,
        window_min_bakers,
        window_flour_produced,
        window_bread_produced,
        window_min_baker_gold,
        tools_built: s.tools_built(),
        acquired_tool_actors: (0..s.population())
            .filter(|&i| s.acquired_tool_of(i))
            .count(),
        nonlineage_survivors: (0..s.population())
            .filter(|&i| s.is_alive(i) && s.household_of(i).is_none())
            .count(),
        window_flour_gold_spent: s
            .baker_round_trip()
            .flour_gold_spent
            .saturating_sub(window_start_spent),
        output_priced_appraisals: diag.mill.attempts.saturating_sub(diag.mill.price_absent)
            + diag.bake.attempts.saturating_sub(diag.bake.price_absent),
        digest: s.digest(),
    }
}

fn report(seed: u64, arm: &str, r: &GateRun) {
    println!(
        "RulesetV1 gate seed={seed} arm={arm} conserves={} money_conserves={} \
         window_min_millers={} window_min_bakers={} window_flour_produced={} \
         window_bread_produced={} window_min_baker_gold={} tools_built={} \
         acquired_tool_actors={} nonlineage_survivors={} window_flour_gold_spent={} \
         output_priced_appraisals={} digest={:#018x} passes={} failed={}",
        r.conserves,
        r.money_conserves,
        r.window_min_millers,
        r.window_min_bakers,
        r.window_flour_produced,
        r.window_bread_produced,
        r.window_min_baker_gold,
        r.tools_built,
        r.acquired_tool_actors,
        r.nonlineage_survivors,
        r.window_flour_gold_spent,
        r.output_priced_appraisals,
        r.digest,
        r.passes(),
        r.failures(),
    );
}

/// The evidence for the one §6 deviation, made mechanical rather than argued. §6 words
/// criterion 3 as "the paired runs **diverge** (digest inequality at horizon)"; the gate
/// measures divergence on [`GateRun::behaviour`] instead, and this is why: on the §6 pairing
/// **no** digest comparison can carry behavioural weight, so a horizon digest assertion would
/// be a guard that cannot fail.
///
/// The obvious repair — a third, untagged-v1 arm, so the tag-38 version byte is out of both
/// streams — does not work either, and that is the point of testing it rather than asserting
/// it. `stale_input_price_fix` is *itself* canonical identity: `digest.rs:190` pushes tag 36
/// ON-only via `stale_input_price_fix_can_run` (`mod.rs:10557`), keyed on the live candidate
/// roster and not on whether the corrected branch ever changes a decision. So the two arms
/// split before either takes a tick, with the version removed from both.
///
/// If this test ever fails, the flag has stopped being canonical identity on this config and
/// §6's literal digest comparison becomes meaningful — add the third arm then. Until it does,
/// the behaviour tuple is not a narrower substitute chosen for convenience; it is the only
/// falsifiable measure of criterion 3 available here.
#[test]
fn no_paired_digest_comparison_can_measure_divergence() {
    let fix_on = Settlement::generate(SEEDS[0], &untagged_v1());
    let fix_off = Settlement::generate(SEEDS[0], &matched_control());
    let (on, off) = (fix_on.canonical_bytes(), fix_off.canonical_bytes());

    let split = on
        .iter()
        .zip(off.iter())
        .position(|(a, b)| a != b)
        .expect("the flag must reach canonical_bytes");
    assert_eq!(
        on[split], 36,
        "tag 36 is the flag's entire canonical footprint"
    );
    assert_eq!(
        &on[split + 1..],
        &off[split..],
        "and it is purely additive — the arms are otherwise byte-identical at tick 0"
    );
    assert_ne!(
        fix_on.digest(),
        fix_off.digest(),
        "the untagged arms already differ at tick 0, so a horizon digest inequality \
         between them is entailed by the config alone and proves no divergence"
    );
}

/// AC4 — the §6 chain-integration viability gate, on the EXACT frozen v1, versus the
/// matched control. Permanent, not a one-off pre-mint check: §7's immutability policy is
/// unenforceable by construction (any golden *can* be regenerated), so this is the only
/// mechanical teeth behind it.
#[test]
fn chain_integration_viability_gate() {
    let v1 = ruleset_v1();
    let control = matched_control();

    let mut control_failures = 0usize;
    for seed in SEEDS {
        let arm = run_gate_arm(seed, &v1);
        let ctl = run_gate_arm(seed, &control);
        report(seed, "v1", &arm);
        report(seed, "control", &ctl);

        // (1) v1 passes the composite on EVERY seed.
        assert!(
            arm.passes(),
            "seed {seed}: RulesetV1 fails the chain-integration viability gate on \
             [{}] — v1 is BLOCKED. Do not weaken a predicate, do not change a constant, \
             and do not mint a product golden off this run.",
            arm.failures(),
        );
        // (3) the paired runs DIVERGE, with the corrected branch genuinely exercised.
        // Deliberately NOT `arm.digest != ctl.digest`, and NOT an untagged-v1 third arm
        // either: tag 38 (the version) and tag 36 (the delta flag) are both canonical
        // identity, so either digest inequality holds before either economy takes a tick
        // and would be evidence of nothing — see
        // `no_paired_digest_comparison_can_measure_divergence`. The behaviour tuple is
        // falsifiable — an inert flag makes the two arms identical.
        assert_ne!(
            arm.behaviour(),
            ctl.behaviour(),
            "seed {seed}: the paired runs did not diverge in any measured quantity — the \
             delta v1 adopts is behaviourally inert here, so the gate proves nothing"
        );
        assert!(
            arm.output_priced_appraisals > 0,
            "seed {seed}: no role-choice appraisal reached the fresh-input branch — the \
             corrected path is not exercised on this config, so the gate proves nothing"
        );

        if !ctl.passes() {
            control_failures += 1;
        }
    }

    // (2) the control fails on AT LEAST ONE seed — deliberately NOT per-seed fail→pass:
    // seed 3's base arm already functions (`baker_roundtrip_2x2.rs:369-371`), so a per-seed
    // rule would false-fail a sound v1.
    assert!(
        control_failures > 0,
        "the matched fix-off control passed every seed — the delta v1 adopts is not \
         doing any work on this base, so the gate is vacuous"
    );
    println!(
        "RulesetV1 gate result=PASS seeds={} control_failing_seeds={control_failures}",
        SEEDS.len()
    );
}

// ---------------------------------------------------------------------------
// 3. THE PRODUCT GOLDEN
// ---------------------------------------------------------------------------

/// One consolidated fixture: `seed digest` per line, on the §6 gate seed set at the §6 gate
/// horizon (2,400). Anything shorter would let an interpreter change that diverges late
/// escape the byte pin. This is the sole byte pin on the fix-ON code path — every existing
/// golden pins a fix-OFF config.
const PRODUCT_GOLDEN: &str = include_str!("goldens/product/ruleset_v1.txt");

/// **Product goldens are IMMUTABLE under a given version.** A moved product golden is
/// either a bug to revert or a `v2` mint — never a regeneration.
#[test]
fn product_golden_ruleset_v1() {
    let cfg = ruleset_v1();
    let expected: Vec<(u64, u64)> = PRODUCT_GOLDEN
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (seed, digest) = line.split_once(char::is_whitespace).expect("`seed digest`");
            (
                seed.trim().parse().expect("seed"),
                u64::from_str_radix(digest.trim().trim_start_matches("0x"), 16).expect("digest"),
            )
        })
        .collect();
    assert_eq!(
        expected.iter().map(|(seed, _)| *seed).collect::<Vec<_>>(),
        SEEDS.to_vec(),
        "the product fixture must pin exactly the §6 gate seed set"
    );

    for (seed, want) in expected {
        let mut s = Settlement::generate(seed, &cfg);
        s.run(HORIZON);
        assert_eq!(
            s.digest(),
            want,
            "the RulesetV1 product golden moved on seed {seed}. Product goldens are \
             immutable under a version: revert the change, or mint a ruleset_v2(). Do NOT \
             regenerate this fixture."
        );
        assert_eq!(s.ruleset_version(), Some(RulesetVersion::V1));
    }
}
