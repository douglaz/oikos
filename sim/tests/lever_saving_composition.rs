//! impl-77 / C3R.l — the composition twin: does the C3R.d birth-stock saving motive win once the
//! C3R.k pricing wall is removed? The pre-registered 2×2 of
//! `docs/impl-lever-saving-composition.md` (v2.2) — `lever {Off, On}` × `saving {Off, On(Motive)}`
//! on the C3R.k regime plus the one engine-required change that makes the saving motive
//! activatable at all (`earned_provisioning`, spec §−0.1).
//!
//! **This file measures; it does not expect.** Every pre-registered bucket is emit-able and none is
//! asserted: the assertions are the six substrate guards (§2.5) and the classifier's own inverse
//! pair ([`assert_seed_determinate`] / [`assert_grid_determinate`]).
//!
//! **Measured result — `GRID-INVALID`:** `NO_OVERLAP` on seeds 3/7/11/19, `INVALID_ASK` on seed
//! 23. Zero valid seeds, so the grid classifies nothing economic (§2.6 rule 1). Two independent
//! causes, both recorded rather than patched:
//!
//! 1. **V-2's leg 2 is unsatisfiable on the Motive arm** — `birth_stock_eligible_opportunities`
//!    belongs to the SufficiencyControl/ignition injection driver (see [`v2_engaged`]) — while the
//!    motive itself plainly DID engage on those cells (post-`W` want deltas of 212–2 544, 4–41
//!    attributable purchases, 18–207 agents reaching the four-loaf target).
//! 2. **Seed 23 fails V-1's gate-target leg economically, not instrumentally.** At its `W = 7` the
//!    flour holders are already OFF the money-satiation wall in the saving arm, so the gate has
//!    nothing left to flip: the same three Miller holders read `flipped = 3, priced_off = 0` with
//!    saving Off and `flipped = 0, priced_off = 3` with saving On. The flour is priced either way,
//!    and V-1 tests the *counterfactual flip* — so it fails, while the gate still posts 467 asks
//!    on that seed later.
//!
//! **Post-hoc diagnostic, NOT a second result** (§7 obliges a diagnosis before any retry): the
//! identical classifier with V-2's leg 2 read from the motive-side opportunity denominator instead
//! of the injection counter reports `PARTIAL_LIFT` — `MATCHED_LIFT` on seed 3, `NO_LIFT` on 7,
//! `ADVERSE` on 11 and 19, seed 23 still `INVALID_ASK`. It is printed beside the real grid, and it
//! classifies nothing.
//!
//! Independent of the bucket: G-2a holds, so the §−0.1 structural defect IS repaired here — the
//! saving motive is gate-active on this substrate, which it cannot be on the base the C3R terminal
//! claim was measured on. The C3R.k lever still delivers (gate ask → cross → fill → same-tick
//! heir-Baker adoption → flour baked) on 5/5 seeds in both lever-On cells. The (Off, Off) control
//! stays inert (`CONTROL_NOT_INERT` never fires), so this substrate does not re-ignite its chain
//! unaided. No cell in any arm sustains: zero living Bakers and zero final-window bread everywhere.
//! Lens 7 contradicts the §−0.7 expectation — the earned transfer is LIVE here, firing in 18 of
//! the 20 grid cells (1–94 per cell; the two zeros are seed 3's saving-Off cells) — not the 0/15
//! C3R.c measured.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use econ::society::{AllocationExecutionStatus, AllocationRecord};
// `SurplusAskScope` is reached through the already-public `settlement` module rather than a new
// crate-root re-export, so the change stays inside the locked file set (the C3R.k pattern).
use sim::settlement::SurplusAskScope;
use sim::{
    AgentId, BirthStockSavingMode, GoodId, SavingAllocationObs, Settlement, SettlementConfig,
    Vocation,
};

const SEEDS: [u64; 5] = [3, 7, 11, 19, 23];
const HORIZON: u64 = 1_600;
const FINAL_WINDOW: u64 = 160;
/// The sustained-chain production floor (`surplus_ask.rs::PRODUCE_FLOOR`).
const PRODUCE_FLOOR: u64 = 300;
/// The producer-household block the heritable constructor appends (`MORTAL_PRODUCER_HOUSEHOLDS`,
/// `mod.rs:141`); replicated because that constant and `is_producer_household` are both private.
const PRODUCER_HOUSEHOLDS: usize = 6;
/// The heritable default (`MORTAL_PRODUCER_HOUSE_CAP_DEFAULT`, `mod.rs:143`) — asserted, not set.
const PRODUCER_HOUSE_CAP: u8 = 2;

// --- §2.1 the substrate + §2.2 the grid ---------------------------------------------------------

/// The §2.1 recipe: `frontier_mortal_producers_earned()` + `producer_subsistence = 4` (RESTORE
/// C3R.k's delivery regime, §−0.6 #1) + `stale_input_price_fix = true` (the L2 appraisal, without
/// which `InputPriceAbsent` — the lever's wall — is unreachable). Nothing else.
fn base_config() -> SettlementConfig {
    let mut cfg = SettlementConfig::frontier_mortal_producers_earned();
    let chain = cfg.chain.as_mut().expect("chain");
    chain.producer_subsistence = 4;
    chain.stale_input_price_fix = true;
    cfg
}

/// One run of the substrate: the lever's activation tick (`None` = Off), the saving arm, and the
/// C3R.e-obs flag. Every GRID cell has `obs == saving` (§2.2); the single run with `obs != saving`
/// is the observation twin, which is not a grid cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    lever: Option<u64>,
    saving: bool,
    obs: bool,
}

/// A grid cell. §2.2 pins `saving_allocation_obs = true` in BOTH saving-On cells (identical within
/// each arm, so it cannot skew the comparison).
fn grid_cell(lever: Option<u64>, saving: bool) -> Cell {
    Cell {
        lever,
        saving,
        obs: saving,
    }
}

/// The observation twin of the joint (On, On) cell.
///
/// The C3R.e-obs observer DRAINS the econ allocation trace inside every `econ_tick`
/// (`mod.rs:9698`, right after the market), so with `saving_allocation_obs` on the C3R.k gate-seq
/// join has nothing to read — and a test-side drain would in turn steal records from the
/// observer's next batch and corrupt lens 5. The two instruments are mutually exclusive on one
/// run. The obs flag is a landed PURE observation (`saving_allocation_obs.rs:93` proves ON is
/// OFF-plus-tag-32 with no behavioural drift, cited by spec §−0.6), so the joint cell's gate
/// telemetry is read off an obs-OFF twin — but the twin is not trusted on that citation alone:
/// [`adopt_twin_telemetry`] proves it agrees with the joint cell on every other field first.
fn twin_cell(w: u64) -> Cell {
    Cell {
        lever: Some(w),
        saving: true,
        obs: false,
    }
}

impl Cell {
    fn label(&self) -> &'static str {
        match (self.lever.is_some(), self.saving, self.obs) {
            (false, false, _) => "lever=Off,saving=Off",
            (false, true, _) => "lever=Off,saving=On",
            (true, false, _) => "lever=On,saving=Off",
            (true, true, true) => "lever=On,saving=On",
            (true, true, false) => "lever=On,saving=On,obs=Off (observation twin)",
        }
    }

    /// Whether THIS run owns the econ allocation trace. With the obs flag on, the engine owns it.
    fn reads_trace(&self) -> bool {
        self.lever.is_some() && !self.obs
    }
}

fn cell_config(cell: Cell) -> SettlementConfig {
    let mut cfg = base_config();
    let chain = cfg.chain.as_mut().expect("chain");
    if cell.saving {
        chain.birth_stock_saving = true;
        chain.birth_stock_saving_mode = BirthStockSavingMode::Motive;
    }
    chain.saving_allocation_obs = cell.obs;
    if let Some(at) = cell.lever {
        chain.satiated_surplus_ask_at = Some(at);
        chain.satiated_surplus_ask_scope = SurplusAskScope::Flour;
    }
    cfg
}

fn flour_of(cfg: &SettlementConfig) -> GoodId {
    cfg.chain.as_ref().expect("chain").content.flour()
}
fn bread_of(cfg: &SettlementConfig) -> GoodId {
    cfg.chain.as_ref().expect("chain").content.bread()
}
fn oven_of(cfg: &SettlementConfig) -> GoodId {
    cfg.chain.as_ref().expect("chain").content.oven()
}

// --- §2.5 config-layer guards: G-2a, G-3, G-4, G-5 ----------------------------------------------

/// G-2a. Replicates the PRIVATE `chain_config_birth_stock_saving_active` (`mod.rs:14787-14791`)
/// from the public config fields, including the prerequisite chain it delegates through:
/// `earned_provisioning` → `mortal_producer_inheritance` → `mortal_chain_producers`
/// (`gates.rs:68-81`). The §−0.1 tripwire: on the C3R.k heritable base this is FALSE however the
/// two saving fields are set, so the saving arm would be inert by construction.
fn saving_gate_active(cfg: &SettlementConfig) -> bool {
    cfg.chain.as_ref().is_some_and(|chain| {
        chain.birth_stock_saving
            && chain.birth_stock_saving_mode == BirthStockSavingMode::Motive
            && chain.earned_provisioning
            && chain.mortal_producer_inheritance
            && chain.mortal_chain_producers
    })
}

/// G-3 (substrate identity) + G-2a + G-4 + G-5 for one cell. Field-by-field against the §2.1
/// recipe — never identity to another test crate's private constructor (§−0.5 #10).
fn assert_cell_guards(cell: Cell) {
    let cfg = cell_config(cell);
    let recipe = SettlementConfig::frontier_mortal_producers_earned();
    let recipe_chain = recipe.chain.as_ref().expect("chain");
    let chain = cfg.chain.as_ref().expect("chain");
    let label = cell.label();

    // G-3a: the two §2.1 restores are REAL deltas on the constructor, not silent no-ops (it retires
    // the staple mint by QUANTITY at `scenarios.rs:441` and leaves the L2 fresh-input appraisal
    // off). If the constructor ever adopts them, the substrate note becomes wrong.
    assert_eq!(
        (
            recipe_chain.producer_subsistence,
            recipe_chain.stale_input_price_fix,
            chain.producer_subsistence,
            chain.stale_input_price_fix
        ),
        (0, false, 4, true),
        "{label}: the §2.1 restores are not deltas on `..._earned()`"
    );

    // G-3b: the §2.1 "assert, do not set" list — already true on this base, and NOT treatments.
    // The prerequisite chain (`gates.rs:68-81`), the tool inheritance the heritable constructor
    // already sets (`scenarios.rs:413`, §−0.6 #2), and the house cap that is identical on both
    // bases (`mod.rs:143`, §−0.5 #1).
    assert_eq!(
        (
            chain.earned_provisioning,
            chain.mortal_producer_inheritance,
            chain.mortal_chain_producers,
            chain.mortal_producer_tool_inheritance,
            chain.producer_house_cap
        ),
        (true, true, true, true, PRODUCER_HOUSE_CAP),
        "{label}: the §2.1 assert-do-not-set list moved"
    );
    let houses = &cfg.demography.as_ref().expect("demography").households;
    let producer_start = houses
        .len()
        .checked_sub(PRODUCER_HOUSEHOLDS)
        .expect("the heritable constructor appends the producer households");
    assert!(producer_start > 0, "{label}: no lineage surround");
    assert!(
        houses[producer_start..]
            .iter()
            .all(|house| house.food_provision == 0),
        "{label}: producer-household food_provision (scenarios.rs:444-452)"
    );

    // G-3c: the treatment fields hold this cell's values, and NOTHING ELSE moved anywhere in the
    // config — normalizing exactly the named fields back must reproduce the constructor bit for
    // bit. `SettlementConfig` is `PartialEq`, so this covers demography, dynamics, rosters and
    // geometry too, not just the chain block.
    assert_eq!(
        (
            chain.birth_stock_saving,
            chain.birth_stock_saving_mode,
            chain.saving_allocation_obs,
            chain.satiated_surplus_ask_at,
            cell.lever.map(|_| chain.satiated_surplus_ask_scope)
        ),
        (
            cell.saving,
            if cell.saving {
                BirthStockSavingMode::Motive
            } else {
                BirthStockSavingMode::Off
            },
            cell.obs,
            cell.lever,
            cell.lever.map(|_| SurplusAskScope::Flour)
        ),
        "{label}: the cell's treatment fields"
    );
    let mut normalized = cfg.clone();
    {
        let c = normalized.chain.as_mut().expect("chain");
        c.producer_subsistence = recipe_chain.producer_subsistence;
        c.stale_input_price_fix = recipe_chain.stale_input_price_fix;
        c.birth_stock_saving = recipe_chain.birth_stock_saving;
        c.birth_stock_saving_mode = recipe_chain.birth_stock_saving_mode;
        c.saving_allocation_obs = recipe_chain.saving_allocation_obs;
        c.satiated_surplus_ask_at = recipe_chain.satiated_surplus_ask_at;
        c.satiated_surplus_ask_scope = recipe_chain.satiated_surplus_ask_scope;
    }
    assert_eq!(
        normalized, recipe,
        "{label}: the cell config differs from the §2.1 recipe somewhere OTHER than the seven \
         named fields — the substrate moved"
    );

    // G-2a: the §−0.1 tripwire.
    assert_eq!(
        saving_gate_active(&cfg),
        cell.saving,
        "{label}: the saving gate must be active in exactly the saving-On cells"
    );
    // G-4: two-field discipline — the On arm sets BOTH fields, so `SufficiencyControl` (which
    // `gates.rs:82-86` reaches only via `!birth_stock_saving && mode == SufficiencyControl`) is
    // unreachable in every cell.
    assert_ne!(
        chain.birth_stock_saving_mode,
        BirthStockSavingMode::SufficiencyControl,
        "{label}: G-4 — the sufficiency control is not in this grid"
    );
    // G-5: no starvation confound — the over-read #14 tripwire, asserted not assumed.
    assert_eq!(
        cfg.dynamics.hunger_critical,
        cfg.dynamics.need_max + 1,
        "{label}: starvation death must be impossible on this base"
    );
}

/// Every cell that runs, guarded. Standalone so a substrate drift fails in one second rather than
/// after twenty-five 1 600-tick runs.
fn assert_grid_cell_guards() {
    for lever in [None, Some(50u64)] {
        for saving in [false, true] {
            assert_cell_guards(grid_cell(lever, saving));
        }
    }
    // The observation twin runs on the same substrate and must clear the same guards.
    assert_cell_guards(twin_cell(50));
}

// --- §2.3 the wall finder (Option-returning, §−0.5 #4) ------------------------------------------

/// The (Off, Off) control's first post-founder-Baker-death Bake `InputPriceAbsent` wall tick `W`.
/// Unlike the landed `find_wall` (`surplus_ask.rs:124-127`) this RETURNS rather than panicking:
/// `None` classifies the seed `LEVER_NOT_APPLICABLE` and is reported. A substrate that never
/// de-staffs is arc-relevant evidence, not a suite failure.
fn find_wall(seed: u64) -> Option<u64> {
    let cfg = cell_config(grid_cell(None, false));
    let oven = oven_of(&cfg);
    let mut s = Settlement::generate(seed, &cfg);
    let founders: Vec<_> = (0..s.population())
        .filter(|&i| s.stock_of(i, oven) > 0)
        .collect();
    assert!(
        !founders.is_empty(),
        "seed {seed}: no founder Baker — the substrate is not the chain base"
    );
    let mut death_seen = false;
    while s.econ_tick_count() < HORIZON {
        s.debug_arm_flour_census();
        let before: Vec<_> = founders
            .iter()
            .copied()
            .filter(|&i| s.is_alive(i))
            .collect();
        s.econ_tick();
        death_seen |= before.iter().any(|&i| !s.is_alive(i));
        if death_seen {
            if let Some(row) = s.debug_take_flour_census() {
                return Some(row.decline_tick);
            }
        }
    }
    None
}

// --- §2.4 the seven measurement lenses ----------------------------------------------------------

/// Declares one cumulative-counter record plus its field-wise post-`W` delta. Lenses 4 and 5 both
/// accumulate (`mod.rs:8352-8355`, `mod.rs:4691`), so §−0.2 and §−0.6 #6 require deltas: a stale
/// pre-`W` count would let a composition that never happened pass V-2 and classify `WALL_HOLDS`.
macro_rules! delta_record {
    ($(#[$outer:meta])* $name:ident { $($(#[$inner:meta])* $field:ident: $ty:ty),+ $(,)? }) => {
        $(#[$outer])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        struct $name { $($(#[$inner])* $field: $ty),+ }
        impl $name {
            fn since(self, base: Self) -> Self {
                Self { $($field: self.$field.saturating_sub(base.$field)),+ }
            }
        }
    };
}

/// Total gold held by the currently-`vocation` colonist class (`surplus_ask.rs::class_gold`).
fn class_gold(s: &Settlement, vocation: Vocation) -> u64 {
    let mut gold = 0u64;
    for idx in 0..s.population() {
        if s.is_alive(idx) && s.vocation_of(idx) == Some(vocation) {
            if let Some(agent) = s.colonist_id(idx).and_then(|id| s.society().agents.get(id)) {
                gold = gold.saturating_add(agent.gold.0);
            }
        }
    }
    gold
}

fn living_bakers(s: &Settlement) -> BTreeSet<AgentId> {
    (0..s.population())
        .filter(|&i| s.is_alive(i) && s.vocation_of(i) == Some(Vocation::Baker))
        .filter_map(|i| s.colonist_id(i))
        .collect()
}

/// Living members of the six appended producer households — V-2's co-existence leg. The engine's
/// `is_producer_household` is private, so the block is located exactly as the landed suites do it
/// (`mortal_producer_inheritance.rs:154-165`): the tail of the household list.
fn producer_house_members_alive(s: &Settlement) -> usize {
    let Some(start) = s.household_count().checked_sub(PRODUCER_HOUSEHOLDS) else {
        return 0;
    };
    (0..s.population())
        .filter(|&idx| s.is_alive(idx) && s.household_of(idx).is_some_and(|house| house >= start))
        .count()
}

/// The flour-holder census at `W` — a pure counterfactual read off the live society that steers
/// nothing (`surplus_ask.rs:263-290`), split so a V-1 failure names its own reason instead of
/// collapsing to "no target".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct HolderCensus {
    /// Living colonists holding ≥1 flour.
    holders: u64,
    /// …of which already price flour with the flag OFF (NOT on the money-satiation wall, so the
    /// gate has nothing to flip — a holder the lever cannot help because it is not needed there).
    priced_off: u64,
    /// …of which the lever flips from decline (`None`, off) to `Price(1)` (on) — the satiated
    /// costless surplus the gate actually targets. V-1's first leg is `> 0`.
    flipped: u64,
}

fn holder_census(s: &Settlement, flour: GoodId) -> HolderCensus {
    let Some(money) = s.society().current_money_good() else {
        return HolderCensus::default();
    };
    let mut census = HolderCensus::default();
    for agent in (0..s.population())
        .filter(|&idx| s.is_alive(idx))
        .filter_map(|idx| s.colonist_id(idx))
        .filter_map(|id| s.society().agents.get(id))
        .filter(|agent| agent.stock.get(flour) > 0)
    {
        census.holders += 1;
        let off = agent.reservation_ask_for_money(flour, 1, money, false);
        let on = agent.reservation_ask_for_money(flour, 1, money, true);
        if off.is_some() {
            census.priced_off += 1;
        } else if on == Some(econ::good::Gold(1)) {
            census.flipped += 1;
        }
    }
    census
}

delta_record! {
    /// Lens 4 — saving engagement (`mod.rs:13678-13698`). `held_max` is a running MAXIMUM rather
    /// than an accumulator, so its "delta" is only how far the high-water mark rose after `W`; the
    /// raw at-`W` and horizon values are printed beside it.
    SavingCounters {
        wants_emitted: u64,
        eligible_opportunities: u64,
        attributable_purchases: u64,
        reached_four: usize,
        held_max: u32,
    }
}

fn saving_counters(s: &Settlement) -> SavingCounters {
    SavingCounters {
        wants_emitted: s.birth_stock_wants_emitted(),
        eligible_opportunities: s.birth_stock_eligible_opportunities(),
        attributable_purchases: s.birth_stock_attributable_purchases(),
        reached_four: s.birth_stock_reached_four_count(),
        held_max: s.birth_stock_held_max(),
    }
}

delta_record! {
    /// Lens 5 — the `SavingLossOutcome` decomposition into its five §2 families
    /// (`mod.rs:4622-4639`, accessor `mod.rs:9977`, gate `gates.rs:87-89`).
    LossSplit {
        filled: u64,
        unfilled: u64,
        offer_scarcity: u64,
        gold_bind: u64,
        allocation_priority: u64,
        microstructure: u64,
        residual: u64,
    }
}

fn loss_split(obs: &SavingAllocationObs) -> LossSplit {
    LossSplit {
        filled: obs.filled,
        unfilled: obs.unfilled(),
        offer_scarcity: obs.offer_scarcity(),
        gold_bind: obs.gold_bind(),
        allocation_priority: obs.allocation_priority(),
        microstructure: obs.microstructure_loss(),
        residual: obs.residual(),
    }
}

/// Lens 2's trace-derived half plus lens 6's identity leg — everything a cell can only learn by
/// owning the econ allocation trace, grouped so [`CellResult::blank_trace_fields`] is one total
/// reset and cannot silently miss a field added later.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct GateTrace {
    asks_posted: u64,
    crosses: u64,
    fills: u64,
    /// Gate fills that landed on the buyer's actual transition tick to Baker.
    adoptions: u64,
    /// …of those buyers, the ones that are recorded oven inheritors.
    heir_adoptions: u64,
    /// Of the gate-fired HEIR adopters: dead at the horizon, versus alive but no longer a Baker.
    heir_adopters_dead: u64,
    heir_adopters_de_adopted: u64,
}

/// Everything one cell measures over one seed. `Debug` IS the per-seed table row: every lens is a
/// field, so a printed row cannot silently omit one.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CellResult {
    cell: Cell,
    /// Lens 1 — the C3R.k sustain lens, complete (§−0.5 #3 restored the `miller_gold` leg).
    bakers_end: usize,
    window_bread: u64,
    baker_gold: u64,
    miller_gold: u64,
    /// Lens 2 — the C3R.k causal delivery join.
    holders_at_w: HolderCensus,
    gate: GateTrace,
    flour_baked_post_w: u64,
    /// Lens 3 — reproduction.
    producer_house_births: u64,
    producer_house_births_post_w: u64,
    producer_house_deaths: u64,
    injections_completed: u64,
    source_shortfalls: u64,
    /// Lens 4 — saving engagement, at `W` and at the horizon.
    saving_at_w: SavingCounters,
    saving_end: SavingCounters,
    /// Lens 5 — the loss decomposition, at `W` and at the horizon.
    loss_at_w: LossSplit,
    loss_end: LossSplit,
    /// Lens 6 — the exit attribution that pairs with `gate.heir_adopters_*`.
    starvation_deaths: u64,
    old_age_deaths: u64,
    /// Lens 7 — the earned-transfer activity that says whether the one real delta versus the
    /// C3R.k anchor is LIVE or inert (§−0.7: C3R.c measured zero firings in 15/15 runs).
    provisioning_transfers: u64,
    provisioning_gold: u64,
    /// V-2's co-existence leg.
    members_at_w: usize,
}

impl CellResult {
    fn saving_delta(&self) -> SavingCounters {
        self.saving_end.since(self.saving_at_w)
    }
    fn loss_delta(&self) -> LossSplit {
        self.loss_end.since(self.loss_at_w)
    }

    /// Zero every field that comes from the allocation trace. A cell that does not read the trace
    /// leaves exactly these at zero, which is what makes the twin comparison total.
    fn blank_trace_fields(&mut self) {
        self.gate = GateTrace::default();
    }
}

// --- the paired arm runner (G-1 conservation + G-6 prefix identity live here) -------------------

/// One runner's accumulators and `W` snapshots.
#[derive(Default)]
struct Accum {
    gate_asks: BTreeMap<u64, AgentId>,
    gate: GateTrace,
    gate_fills: Vec<(u64, AgentId)>,
    baker_ids: BTreeSet<AgentId>,
    baker_transitions: BTreeMap<AgentId, (u64, bool)>,
    flour_baked_post_w: u64,
    window_bread: u64,
    holders_at_w: HolderCensus,
    members_at_w: usize,
    saving_at_w: SavingCounters,
    loss_at_w: LossSplit,
    births_at_w: u64,
}

/// One cell's live run. The cells of a saving arm are driven in LOCKSTEP so the G-6 prefix
/// comparison is exact and costs no extra run.
struct CellRunner {
    cell: Cell,
    s: Settlement,
    flour: GoodId,
    bread: GoodId,
    a: Accum,
}

impl CellRunner {
    fn new(seed: u64, cell: Cell) -> Self {
        let cfg = cell_config(cell);
        Self {
            cell,
            s: Settlement::generate(seed, &cfg),
            flour: flour_of(&cfg),
            bread: bread_of(&cfg),
            a: Accum::default(),
        }
    }

    /// Snapshot every cumulative lens at `W` and open the causal trace. Called after exactly `W`
    /// ticks have run, before the activation tick itself.
    fn arm(&mut self) {
        self.a.holders_at_w = holder_census(&self.s, self.flour);
        self.a.members_at_w = producer_house_members_alive(&self.s);
        self.a.saving_at_w = saving_counters(&self.s);
        self.a.loss_at_w = loss_split(self.s.saving_allocation_obs_report());
        self.a.births_at_w = self.s.producer_house_births();
        self.a.baker_ids = living_bakers(&self.s);
        if self.cell.reads_trace() {
            // The CDA allocation trace the C3R.k harness joins on: `SatiatedSurplusAsk` marks
            // gate-only ask seqs, `Execution` gives buyer/seller/crossing/outcome. NEVER touched
            // when the obs flag is on — the engine's observer owns the batch there.
            self.s.society_mut().enable_allocation_trace();
        }
    }

    fn step(&mut self, seed: u64, tick: u64, past_w: bool) {
        let report = self.s.econ_tick();
        // G-1: conservation every econ tick, every cell.
        assert!(
            report.conserves(),
            "seed {seed} [{}]: whole-system conservation broke at tick {tick}",
            self.cell.label()
        );
        if past_w {
            self.a.flour_baked_post_w += report.consumed_as_input_of(self.flour);
            if self.cell.reads_trace() {
                self.join_trace(seed);
                self.track_transitions(report.econ_tick);
            }
        }
        if tick >= HORIZON - FINAL_WINDOW {
            self.a.window_bread += report.produced_of(self.bread);
        }
    }

    /// The C3R.k gate-seq join: gather this tick's gate markers first (they are appended after the
    /// ordinary quote/execution records), then join executions by seq.
    fn join_trace(&mut self, seed: u64) {
        let trace = self.s.society_mut().take_allocation_trace();
        for record in &trace {
            if let AllocationRecord::SatiatedSurplusAsk {
                seller, good, seq, ..
            } = *record
            {
                if good == self.flour {
                    self.a.gate.asks_posted += 1;
                    self.a.gate_asks.insert(seq, seller);
                }
            }
        }
        for record in trace {
            let AllocationRecord::Execution {
                tick,
                incoming_seq,
                resting_seq,
                good,
                buyer,
                seller,
                status,
                ..
            } = record
            else {
                continue;
            };
            if good != self.flour {
                continue;
            }
            let gate = self
                .a
                .gate_asks
                .get(&incoming_seq)
                .or_else(|| self.a.gate_asks.get(&resting_seq));
            let Some(&gate_seller) = gate else {
                continue;
            };
            assert_eq!(
                seller,
                gate_seller,
                "seed {seed} [{}]: gate ask seq joined to the wrong seller",
                self.cell.label()
            );
            self.a.gate.crosses += 1;
            if status == AllocationExecutionStatus::Succeeded {
                self.a.gate.fills += 1;
                self.a.gate_fills.push((tick, buyer));
            }
        }
    }

    /// Lens 6's identity leg: every fresh Baker, tagged with whether it is a recorded oven
    /// inheritor (`candidate_recorded_inheritor`, the census-row join C3R.k itself uses).
    fn track_transitions(&mut self, tick: u64) {
        let current = living_bakers(&self.s);
        for &adopter in current.difference(&self.a.baker_ids) {
            let inherited = self
                .s
                .debug_flour_census_row_now(adopter)
                .is_some_and(|row| row.candidate_recorded_inheritor);
            self.a
                .baker_transitions
                .entry(adopter)
                .or_insert((tick, inherited));
        }
        self.a.baker_ids = current;
    }

    fn finish(self) -> CellResult {
        // A gate fill counts as an ADOPTION only when it landed on the buyer's actual transition
        // tick to Baker — the C3R.k join, never an arm-level production difference — and as an
        // HEIR adoption only when that buyer is a recorded oven inheritor.
        let transition = |buyer: &AgentId| self.a.baker_transitions.get(buyer).copied();
        let adopting: BTreeSet<AgentId> = self
            .a
            .gate_fills
            .iter()
            .filter(|&&(fill, buyer)| transition(&buyer).is_some_and(|(at, _)| at == fill))
            .map(|&(_, buyer)| buyer)
            .collect();
        let heirs: BTreeSet<AgentId> = adopting
            .iter()
            .copied()
            .filter(|buyer| transition(buyer).is_some_and(|(_, inherited)| inherited))
            .collect();
        let id_to_index: BTreeMap<AgentId, usize> = (0..self.s.population())
            .filter_map(|i| self.s.colonist_id(i).map(|id| (id, i)))
            .collect();
        let mut gate = self.a.gate;
        gate.adoptions = adopting.len() as u64;
        gate.heir_adoptions = heirs.len() as u64;
        for buyer in &heirs {
            match id_to_index.get(buyer).copied() {
                Some(idx) if !self.s.is_alive(idx) => gate.heir_adopters_dead += 1,
                Some(idx) if self.s.vocation_of(idx) != Some(Vocation::Baker) => {
                    gate.heir_adopters_de_adopted += 1
                }
                _ => {} // still a living Baker at the horizon
            }
        }
        let stats = self.s.earned_provisioning_stats();
        let births = self.s.producer_house_births();
        CellResult {
            cell: self.cell,
            bakers_end: self.s.living_count(Vocation::Baker),
            window_bread: self.a.window_bread,
            baker_gold: class_gold(&self.s, Vocation::Baker),
            miller_gold: class_gold(&self.s, Vocation::Miller),
            holders_at_w: self.a.holders_at_w,
            gate,
            flour_baked_post_w: self.a.flour_baked_post_w,
            producer_house_births: births,
            producer_house_births_post_w: births.saturating_sub(self.a.births_at_w),
            producer_house_deaths: self.s.producer_house_deaths(),
            injections_completed: self.s.birth_stock_injections_completed(),
            source_shortfalls: self.s.birth_stock_source_shortfalls(),
            saving_at_w: self.a.saving_at_w,
            saving_end: saving_counters(&self.s),
            loss_at_w: self.a.loss_at_w,
            loss_end: loss_split(self.s.saving_allocation_obs_report()),
            starvation_deaths: self.s.starvation_deaths_total(),
            old_age_deaths: self.s.old_age_deaths_total(),
            provisioning_transfers: stats.provisioning_transfers,
            provisioning_gold: stats.provisioning_gold.0,
            members_at_w: self.a.members_at_w,
        }
    }
}

/// One saving arm's cells, plus the observation twin when the arm needs one.
struct ArmResult {
    lever_off: CellResult,
    lever_on: Option<CellResult>,
    twin: Option<CellResult>,
}

/// Run one saving arm's cells in lockstep to the horizon.
///
/// G-6 (prefix identity) is checked inline: within the arm, the realized state before `W` must be
/// identical between the lever-Off and lever-On cells with only the configured future-policy
/// record omitted. Full canonical bytes are EXPECTED to differ (`surplus_ask.rs:804-826`).
///
/// With no wall (`w == None`) the lever-On cell does not exist — the lever has no activation tick
/// — so only the control runs and every cumulative lens is snapshotted at tick 0, i.e. read
/// whole-run (the §−0.7 minor item).
fn run_arm(seed: u64, w: Option<u64>, saving: bool) -> ArmResult {
    let snapshot_at = w.unwrap_or(0);
    let mut off = CellRunner::new(seed, grid_cell(None, saving));
    let mut on = w.map(|at| CellRunner::new(seed, grid_cell(Some(at), saving)));
    // The joint cell is the only one whose gate telemetry the engine's own observer hides.
    let mut twin = w
        .filter(|_| saving)
        .map(|at| CellRunner::new(seed, twin_cell(at)));
    for tick in 0..HORIZON {
        if tick == snapshot_at {
            off.arm();
            for runner in on.iter_mut().chain(twin.iter_mut()) {
                runner.arm();
            }
        }
        let past_w = tick >= snapshot_at;
        off.step(seed, tick, past_w);
        if let Some(twin) = twin.as_mut() {
            twin.step(seed, tick, past_w);
        }
        if let Some(on) = on.as_mut() {
            on.step(seed, tick, past_w);
            if tick < snapshot_at {
                assert_eq!(
                    off.s.canonical_bytes_without_satiated_surplus_config(),
                    on.s.canonical_bytes_without_satiated_surplus_config(),
                    "seed {seed} saving={saving}: the lever-On [0, W) state prefix diverged from \
                     its lever-Off twin before the wall"
                );
            }
        }
    }
    ArmResult {
        lever_off: off.finish(),
        lever_on: on.map(CellRunner::finish),
        twin: twin.map(CellRunner::finish),
    }
}

/// Adopt the observation twin's trace-derived numbers into the joint cell — but only after proving
/// the twin IS the joint cell's own run. The comparison is TOTAL over `CellResult` (a field added
/// later is covered automatically): only the cell identity and the loss decomposition are exempt,
/// the latter because an obs-OFF run records none. The joint cell never reads the trace, so its
/// trace fields are still zero — blanking the twin's makes the two directly comparable, and a
/// non-zero joint trace field would fail here rather than be silently overwritten.
fn adopt_twin_telemetry(seed: u64, joint: &mut CellResult, twin: &CellResult) {
    let mut adopted = twin.clone();
    adopted.cell = joint.cell;
    adopted.loss_at_w = joint.loss_at_w;
    adopted.loss_end = joint.loss_end;
    let mut blanked = adopted.clone();
    blanked.blank_trace_fields();
    assert_eq!(
        blanked, *joint,
        "seed {seed}: the obs-OFF observation twin diverged from the joint cell — the obs flag is \
         not behaviourally inert here, so its gate telemetry may NOT be adopted"
    );
    *joint = adopted;
}

// --- §2.6 classification ------------------------------------------------------------------------

/// Lens 1, complete: final-window bread ≥ floor, ≥1 living Baker, `baker_gold > 0`, AND
/// `miller_gold > 0` — gold pools in the Millers under a working chain, and baker-gold-alone is a
/// named over-read trap (`surplus_ask.rs:195-202`, §−0.5 #3).
fn sustained(c: &CellResult) -> bool {
    c.bakers_end > 0 && c.window_bread >= PRODUCE_FLOOR && c.baker_gold > 0 && c.miller_gold > 0
}

/// Lens 2, the landed causal join: a gate-fired FLOUR ask posted, crossed, and filled the SAME
/// recorded oven heir on the tick that heir actually transitioned to Baker, and flour flowed into
/// baking (`surplus_ask.rs:204-214`).
fn delivered(c: &CellResult) -> bool {
    c.gate.asks_posted > 0
        && c.gate.crosses > 0
        && c.gate.fills > 0
        && c.gate.adoptions > 0
        && c.gate.heir_adoptions > 0
        && c.flour_baked_post_w > 0
}

/// V-1: a gate target is present at `W` and the ask actually posts.
fn v1_engaged(c: &CellResult) -> bool {
    c.holders_at_w.flipped > 0 && c.gate.asks_posted > 0
}

/// V-2's three legs, reported separately so a failure is attributable to a LEG rather than
/// silently to "the composition never happened".
#[derive(Clone, Copy, Debug)]
struct V2Legs {
    /// Leg 1: post-`W` `birth_stock_wants_emitted` delta.
    wants: u64,
    /// Leg 2: post-`W` `birth_stock_eligible_opportunities` delta.
    eligible_opportunities: u64,
    /// Leg 3: living producer-house members at `W`.
    members_at_w: usize,
    /// NOT a leg. The MOTIVE-side opportunity count — the C3R.e-obs §2 denominator
    /// (`filled + unfilled`), post-`W`. Reported BESIDE leg 2, never substituted for it.
    obs_opportunities: u64,
}

fn v2_legs(c: &CellResult) -> V2Legs {
    let delta = c.saving_delta();
    let loss = c.loss_delta();
    V2Legs {
        wants: delta.wants_emitted,
        eligible_opportunities: delta.eligible_opportunities,
        members_at_w: c.members_at_w,
        obs_opportunities: loss.filled + loss.unfilled,
    }
}

/// V-2 AS PRE-REGISTERED (§2.5): the saving motive engaged IN TIME — post-`W` deltas (never the
/// stale cumulative counts, §−0.2) of both named saving counters are positive AND ≥1 living
/// producer-house member exists at `W`. Failing it means the two levers never co-existed on any
/// agent, and the seed classifies `NO_OVERLAP` — never `WALL_HOLDS`.
///
/// MEASURED CAVEAT, recorded rather than patched: `birth_stock_eligible_opportunities` is
/// incremented at exactly one site (`demography.rs:1360`, inside `inject_birth_stock`), whose only
/// callers are the SufficiencyControl driver (`phases.rs:3084`, gated on
/// `birth_stock_control_active` = `!birth_stock_saving && mode == SufficiencyControl`) and the
/// C3R.e A1 one-shot ignition (`phases.rs:3103`, gated on `birth_stock_ignition_at`). Neither is
/// active in this grid, so on the **Motive** arm the counter is identically zero and leg 2 can
/// never be satisfied. The predicate stays EXACTLY as pre-registered — a validity check is not
/// weakened to reach a bucket — and [`v2_engaged_obs`] reports the motive-side counterfactual as
/// an explicitly post-hoc diagnostic instead.
fn v2_engaged(c: &CellResult) -> bool {
    let legs = v2_legs(c);
    legs.wants > 0 && legs.eligible_opportunities > 0 && legs.members_at_w > 0
}

/// POST-HOC ONLY (never the pre-registered classifier): V-2 with leg 2 read from the motive-side
/// C3R.e-obs opportunity denominator instead of the control-arm injection counter. Used solely to
/// print what the grid would have said had the pre-registered accessor been arm-appropriate.
///
/// That denominator is a genuine eligible-opportunity count on the motive arm, not a proxy chosen
/// for convenience: a landed test recounts it independently from the pre-market attribution
/// snapshot and asserts equality with `filled + unfilled` (`saving_allocation_obs.rs:285-312`).
fn v2_engaged_obs(c: &CellResult) -> bool {
    let legs = v2_legs(c);
    legs.wants > 0 && legs.obs_opportunities > 0 && legs.members_at_w > 0
}

/// The whole 2×2 for one seed.
struct SeedRecord {
    seed: u64,
    w: Option<u64>,
    off_off: CellResult,
    off_on: CellResult,
    on_off: Option<CellResult>,
    on_on: Option<CellResult>,
    state: SeedState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SeedState {
    LeverNotApplicable,
    InvalidAsk,
    InvalidDelivery,
    NoOverlap,
    ControlNotInert,
    SavingAloneCrosses,
    AskAloneCrosses,
    JointCrosses,
    MatchedLift,
    Adverse,
    NoLift,
}

/// The eleven §2.6 predicates, evaluated once. They OVERLAP by construction — the first-match
/// ORDER is the definition of the classifier, not an implementation detail.
#[derive(Clone, Copy, Debug)]
struct Predicates {
    no_wall: bool,
    v1_fails: bool,
    delivery_fails: bool,
    v2_fails: bool,
    control_not_inert: bool,
    saving_alone: bool,
    ask_alone: bool,
    joint: bool,
    lift: bool,
    adverse: bool,
}

/// `v2` selects the V-2 source: [`v2_engaged`] for the pre-registered classification,
/// [`v2_engaged_obs`] for the post-hoc diagnostic. Nothing else differs between the two passes.
fn predicates(r: &SeedRecord, v2: fn(&CellResult) -> bool) -> Predicates {
    // Without a wall the lever-On cells do not exist; every predicate that reads one is `false` and
    // the ordering routes the seed to `LEVER_NOT_APPLICABLE` regardless.
    let on = r.on_off.as_ref().zip(r.on_on.as_ref());
    // Lift/adverse are STRICT numeric comparisons against BOTH single-lever cells on EITHER lens 3
    // (producer-house births) or lens 6 (living Bakers at the horizon) — never a zero→nonzero
    // special case, which would exclude lifts from an already-nonzero baseline.
    const LENSES: [fn(&CellResult) -> u64; 2] =
        [|c| c.producer_house_births, |c| c.bakers_end as u64];
    let joint_beats = |ord: Ordering| {
        on.is_some_and(|(on_off, on_on)| {
            LENSES.iter().any(|lens| {
                lens(on_on).cmp(&lens(&r.off_on)) == ord && lens(on_on).cmp(&lens(on_off)) == ord
            })
        })
    };
    Predicates {
        no_wall: r.w.is_none(),
        v1_fails: on.is_some_and(|(on_off, on_on)| !v1_engaged(on_off) || !v1_engaged(on_on)),
        delivery_fails: on.is_some_and(|(on_off, _)| !delivered(on_off)),
        v2_fails: on.is_some_and(|(_, on_on)| !v2(on_on)),
        // §−0.7: the control's inertness is a MEASUREMENT of this never-run substrate, not an
        // invariant of it. Ordered ahead of `SAVING_ALONE_CROSSES` so a substrate that re-ignites
        // its own chain unaided routes to `GRID-INVALID` instead of crediting the saving motive.
        control_not_inert: r.off_off.flour_baked_post_w > 0,
        saving_alone: sustained(&r.off_on),
        ask_alone: r.on_off.as_ref().is_some_and(sustained),
        joint: r.on_on.as_ref().is_some_and(sustained),
        lift: joint_beats(Ordering::Greater),
        adverse: joint_beats(Ordering::Less),
    }
}

/// FIRST MATCH IN LISTED ORDER (§2.6). The order IS the classifier.
fn classify(p: &Predicates) -> SeedState {
    if p.no_wall {
        SeedState::LeverNotApplicable
    } else if p.v1_fails {
        SeedState::InvalidAsk
    } else if p.delivery_fails {
        SeedState::InvalidDelivery
    } else if p.v2_fails {
        SeedState::NoOverlap
    } else if p.control_not_inert {
        SeedState::ControlNotInert
    } else if p.saving_alone {
        SeedState::SavingAloneCrosses
    } else if p.ask_alone {
        SeedState::AskAloneCrosses
    } else if p.joint {
        SeedState::JointCrosses
    } else if p.lift {
        SeedState::MatchedLift
    } else if p.adverse {
        SeedState::Adverse
    } else {
        SeedState::NoLift
    }
}

/// The §2.6 table's ORDER, spelled out once as data. [`classify`] must consume the predicates in
/// exactly this sequence; [`assert_seed_determinate`] re-derives that independently from here.
const STATE_ORDER: [SeedState; 11] = [
    SeedState::LeverNotApplicable,
    SeedState::InvalidAsk,
    SeedState::InvalidDelivery,
    SeedState::NoOverlap,
    SeedState::ControlNotInert,
    SeedState::SavingAloneCrosses,
    SeedState::AskAloneCrosses,
    SeedState::JointCrosses,
    SeedState::MatchedLift,
    SeedState::Adverse,
    SeedState::NoLift,
];

/// Each state's OWN predicate, independent of the order. `NO_LIFT` is the table's `otherwise`, so
/// its own predicate is vacuously true and the ordering alone licenses it.
fn state_predicate(p: &Predicates, state: SeedState) -> bool {
    match state {
        SeedState::LeverNotApplicable => p.no_wall,
        SeedState::InvalidAsk => p.v1_fails,
        SeedState::InvalidDelivery => p.delivery_fails,
        SeedState::NoOverlap => p.v2_fails,
        SeedState::ControlNotInert => p.control_not_inert,
        SeedState::SavingAloneCrosses => p.saving_alone,
        SeedState::AskAloneCrosses => p.ask_alone,
        SeedState::JointCrosses => p.joint,
        SeedState::MatchedLift => p.lift,
        SeedState::Adverse => p.adverse,
        SeedState::NoLift => true,
    }
}

/// Exactly one per-seed state survives precedence — the INVERSE of [`classify`]: the reported
/// state's own predicate must hold AND every predicate ordered before it must fail. Built from
/// [`STATE_ORDER`] + [`state_predicate`], which are separate code from [`classify`]'s if/else
/// chain: reorder the chain, or point one of its branches at a different predicate, and this fires
/// (the `assert_determinate` pattern of `flour_holder_ask_census.rs:156-173`).
fn assert_seed_determinate(seed: u64, state: SeedState, p: &Predicates) {
    let index = STATE_ORDER
        .iter()
        .position(|listed| *listed == state)
        .expect("every state is in the §2.6 table");
    assert!(
        state_predicate(p, state),
        "seed {seed}: {state:?} was reported but its own predicate is false in {p:?}"
    );
    for earlier in &STATE_ORDER[..index] {
        assert!(
            !state_predicate(p, *earlier),
            "seed {seed}: {state:?} was reported although {earlier:?} matches first in {p:?}"
        );
    }
}

/// §2.6: states 1–5 are INVALID for aggregation, states 6–11 are valid. (`CONTROL_NOT_INERT` is
/// state 5 and therefore invalid — §−0.7 added it precisely so a self-recovering control cannot
/// mint an economic conclusion.)
fn state_valid(state: SeedState) -> bool {
    STATE_ORDER
        .iter()
        .position(|listed| *listed == state)
        .is_some_and(|index| index >= 5)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bucket {
    GridInvalid,
    SavingSuffices,
    WallCrossedUnattributed,
    PartialLift,
    WallHolds,
    Heterogeneous,
}

/// The counts the exhaustive §2.6 aggregation reads.
#[derive(Clone, Copy, Debug)]
struct GridCounts {
    seeds: usize,
    valid: usize,
    saving_alone: usize,
    joint: usize,
    lift: usize,
    no_lift: usize,
}

fn grid_counts(states: &[SeedState]) -> GridCounts {
    let count = |f: &dyn Fn(SeedState) -> bool| states.iter().filter(|s| f(**s)).count();
    GridCounts {
        seeds: states.len(),
        valid: count(&state_valid),
        saving_alone: count(&|s| s == SeedState::SavingAloneCrosses),
        joint: count(&|s| s == SeedState::JointCrosses),
        lift: count(&|s| matches!(s, SeedState::JointCrosses | SeedState::MatchedLift)),
        no_lift: count(&|s| s == SeedState::NoLift),
    }
}

/// Exhaustive over all five-seed combinations; ties broken by the listed order (§2.6).
fn aggregate(c: &GridCounts) -> Bucket {
    if c.valid < 4 {
        Bucket::GridInvalid
    } else if c.saving_alone > 0 {
        Bucket::SavingSuffices
    } else if c.joint >= 3 {
        Bucket::WallCrossedUnattributed
    } else if c.lift >= 1 {
        Bucket::PartialLift
    } else if c.no_lift == c.seeds {
        // 5/5 for an unqualified null (§−0.5 #11): four valid NO_LIFT seeds plus one invalid seed
        // is HETEROGENEOUS, never `WALL_HOLDS`.
        Bucket::WallHolds
    } else {
        Bucket::Heterogeneous
    }
}

/// The grid half of the inverse pair: each bucket re-asserts its own condition AND the failure of
/// every bucket ordered before it.
fn assert_grid_determinate(grid: Bucket, c: &GridCounts) {
    let (valid, saving, joint, lift) =
        (c.valid >= 4, c.saving_alone == 0, c.joint < 3, c.lift == 0);
    let licensed = match grid {
        Bucket::GridInvalid => c.valid < 4,
        Bucket::SavingSuffices => valid && c.saving_alone > 0,
        Bucket::WallCrossedUnattributed => valid && saving && c.joint >= 3,
        Bucket::PartialLift => valid && saving && joint && c.lift >= 1,
        Bucket::WallHolds => valid && saving && joint && lift && c.no_lift == c.seeds,
        Bucket::Heterogeneous => valid && saving && joint && lift && c.no_lift != c.seeds,
    };
    assert!(
        licensed,
        "{grid:?} is not the first-match aggregation of {c:?}"
    );
}

// --- reporting ----------------------------------------------------------------------------------

/// One per-seed table row: the two derived lenses, the two post-`W` deltas (lens 4 and lens 5 —
/// whole-run on a no-wall seed, where the snapshot is taken at tick 0), then EVERY raw field via
/// `Debug`, so a row cannot silently omit a lens.
fn print_seed(r: &SeedRecord, p: &Predicates) {
    for c in [
        Some(&r.off_off),
        Some(&r.off_on),
        r.on_off.as_ref(),
        r.on_on.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        println!(
            "C3R.l seed={} W={:?} [{}] sustained={} delivered={} lens4_post_W={:?} \
             lens5_post_W={:?} | {c:?}",
            r.seed,
            r.w,
            c.cell.label(),
            sustained(c),
            delivered(c),
            c.saving_delta(),
            c.loss_delta(),
        );
    }
    // V-1 and V-2 are reported leg by leg (acceptance criterion 2), so an invalid state is always
    // attributable to a named leg rather than to "the composition".
    let v1 = |c: Option<&CellResult>| c.map(|c| (c.holders_at_w, c.gate.asks_posted));
    println!(
        "C3R.l VALIDITY seed={} W={:?} | V-1 (holder census at W, gate asks posted) \
         (On,Off)={:?} (On,On)={:?} | \
         V-2 (On,On)={:?} | STATE={:?} valid={} predicates={p:?}",
        r.seed,
        r.w,
        v1(r.on_off.as_ref()),
        v1(r.on_on.as_ref()),
        r.on_on.as_ref().map(v2_legs),
        r.state,
        state_valid(r.state),
    );
}

// --- the experiment -----------------------------------------------------------------------------

/// §2.5's config-layer guards alone, so a substrate drift fails fast.
#[test]
fn substrate_guards_hold() {
    assert_grid_cell_guards();
}

/// The pre-registered 2×2. Reports; asserts only the guards and the classifier's own inverse pair.
#[test]
fn lever_saving_composition_grid() {
    assert_grid_cell_guards();

    let mut states = Vec::new();
    let mut posthoc_states = Vec::new();
    for seed in SEEDS {
        // §2.2: ONE per-seed `W`, measured on the (Off, Off) control and used by BOTH lever-On
        // cells — a fixed treatment, so this is a true factorial (§−0.5 #7).
        let w = find_wall(seed);
        let control = run_arm(seed, w, false);
        let saving = run_arm(seed, w, true);
        let mut on_on = saving.lever_on;
        match (on_on.as_mut(), saving.twin.as_ref()) {
            (Some(joint), Some(twin)) => adopt_twin_telemetry(seed, joint, twin),
            (None, None) => {}
            _ => panic!("seed {seed}: the joint cell and its observation twin must pair up"),
        }
        let mut record = SeedRecord {
            seed,
            w,
            off_off: control.lever_off,
            off_on: saving.lever_off,
            on_off: control.lever_on,
            on_on,
            state: SeedState::NoLift,
        };
        let p = predicates(&record, v2_engaged);
        record.state = classify(&p);
        assert_seed_determinate(seed, record.state, &p);
        // The post-hoc pass: identical in every respect except V-2's leg-2 source (see
        // `v2_engaged_obs`). Determinate-checked like the real one so the diagnostic cannot itself
        // be inconsistent, but it classifies NOTHING — the pre-registered `state` governs.
        let p_posthoc = predicates(&record, v2_engaged_obs);
        let state_posthoc = classify(&p_posthoc);
        assert_seed_determinate(seed, state_posthoc, &p_posthoc);
        print_seed(&record, &p);
        println!(
            "C3R.l POSTHOC-DIAGNOSTIC (NOT the pre-registered result) seed={seed} \
             state_if_v2_leg2_were_motive_side={state_posthoc:?}"
        );
        states.push(record.state);
        posthoc_states.push(state_posthoc);
    }

    let labelled = |states: &[SeedState]| -> Vec<(u64, SeedState)> {
        SEEDS.iter().copied().zip(states.iter().copied()).collect()
    };
    let counts = grid_counts(&states);
    let grid = aggregate(&counts);
    assert_grid_determinate(grid, &counts);
    println!(
        "C3R.l GRID outcome={grid:?} counts={counts:?} states={:?}",
        labelled(&states)
    );
    let posthoc_counts = grid_counts(&posthoc_states);
    let posthoc_grid = aggregate(&posthoc_counts);
    assert_grid_determinate(posthoc_grid, &posthoc_counts);
    println!(
        "C3R.l POSTHOC-DIAGNOSTIC GRID (NOT the pre-registered result) outcome={posthoc_grid:?} \
         counts={posthoc_counts:?} states={:?}",
        labelled(&posthoc_states)
    );
}
