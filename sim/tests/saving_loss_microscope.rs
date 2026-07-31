//! impl-78 / C3R.m — the bid-outcome diagnostic: what is actually INSIDE `no_bid_posted`?
//!
//! An **instrument** milestone. It answers no economic question and selects no mechanism. C3R.e-obs
//! partitions every unfilled saving opportunity into five families, one of which — `GoldBind`, i.e.
//! `no_bid_posted` — is a single undifferentiated leaf meaning "no live bid this tick". This suite
//! splits that leaf with the engine's OWN bid rule: `Agent::reservation_bid_for_money` is now a thin
//! `Some/None` projection of `Agent::reservation_bid_outcome`, so the diagnostic cannot drift from
//! the price the market actually read (the landed ask-side pattern, `agent.rs`).
//!
//! **This file measures; it does not expect.** Every diagnosis below is a legitimate outcome and
//! NONE is asserted. The assertions are the substrate guards (§3 G-1…G-7), the classifier's own
//! internal consistency (the two G-3 partition equalities, the anomaly-bucket zeros, and the
//! vote/diagnosis inverse pair), and — the one assertion outside those two categories — the
//! **instrument's non-vacuity** (`measured > 0`, the landed `independent > 0` tripwire of
//! `saving_allocation_obs.rs` lifted from one seed to the experiment). That last one asserts the
//! apparatus RAN, never which family won: an all-abstain run would print an `INDETERMINATE`
//! indistinguishable from a live instrument that found no majority, and four designs in this arc
//! were already killed for being dead by construction. It biases no family and expects no
//! diagnosis.
//!
//! **CAVEAT ON ANY `reached_four` READING (spec §2.6, acceptance criterion 7).** On this substrate
//! `producer_subsistence` and `child_food_endowment` are BOTH 4 — [`assert_cell_guards`] pins the
//! coincidence rather than assuming it. So an agent "reaching four" is simultaneously at the
//! saving target and at the subsistence line, and `birth_stock_reached_four_count` cannot on its
//! own distinguish a saver from a producer merely held at subsistence. The exact `<4 → 4` producer
//! top-up crossing that would disambiguate it (C-1) is **future work**, not measured here; nothing
//! in this suite reads `reached_four`.
//!
//! **NOT re-run here:** impl-77's 2×2. Its published `GRID-INVALID` stands untouched, its post-hoc
//! `PARTIAL_LIFT` is adopted nowhere. That suite is **not on master** — a known-invalid experiment is
//! preserved as history, not kept as a regression test; its code is at the annotated tag
//! `archive/c3rl-grid-invalid`.
//! This milestone runs on the fresh seeds fixed in the spec before any run — the next five primes
//! above impl-77's cohort — and measures a decomposition, not a grid.

use std::collections::BTreeSet;

// `SurplusAskScope` and the new `BidOutcomeCounts` are reached through the already-public
// `settlement` module rather than a new crate-root re-export, so the change stays inside the
// milestone's file lock (the C3R.k / impl-77 pattern).
use sim::settlement::{BidOutcomeCounts, SurplusAskScope};
use sim::{BirthStockSavingMode, GoodId, SavingAllocationObs, Settlement, SettlementConfig};

/// §2.3 — frozen before any run, by the rule fixed in the spec (the next five primes above
/// impl-77's `[3, 7, 11, 19, 23]`, which is diagnostic only and is NOT reused).
const SEEDS: [u64; 5] = [29, 31, 37, 41, 43];
const HORIZON: u64 = 1_600;
/// The producer-household block the heritable constructor appends (`MORTAL_PRODUCER_HOUSEHOLDS`);
/// replicated because that constant is private.
const PRODUCER_HOUSEHOLDS: usize = 6;
/// The heritable default (`MORTAL_PRODUCER_HOUSE_CAP_DEFAULT`) — asserted, not set.
const PRODUCER_HOUSE_CAP: u8 = 2;
/// The 4 == 4 coincidence disclosed in the header: the §2.2 subsistence level AND the birth-stock
/// saving target (`child_food_endowment`) are both this number here.
const SUBSISTENCE_AND_SAVING_TARGET: u32 = 4;

// --- §2.2 the substrate + §2.1 the cells ---------------------------------------------------------

/// The §2.2 recipe, UNCHANGED from impl-77 §2.1: `frontier_mortal_producers_earned()` +
/// `producer_subsistence = 4` + `stale_input_price_fix = true`. Nothing else.
fn base_config() -> SettlementConfig {
    let mut cfg = SettlementConfig::frontier_mortal_producers_earned();
    let chain = cfg.chain.as_mut().expect("chain");
    chain.producer_subsistence = SUBSISTENCE_AND_SAVING_TARGET;
    chain.stale_input_price_fix = true;
    cfg
}

/// One run: the lever's activation tick (`None` = Off), the saving arm, and the C3R.e-obs flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    lever: Option<u64>,
    saving: bool,
    obs: bool,
}

/// §2.1 (Off, Off) — the control the wall `W` is measured on. Never a measurement cell here.
fn wall_cell() -> Cell {
    Cell {
        lever: None,
        saving: false,
        obs: false,
    }
}

/// §2.1 (On, On) — the microscope cell. The obs flag is what populates the decomposition.
fn microscope_cell(w: u64) -> Cell {
    Cell {
        lever: Some(w),
        saving: true,
        obs: true,
    }
}

/// §2.1 — the microscope cell's obs-OFF inertness twin (the impl-77 twin pattern). Its whole job
/// is G-6: the engine may gain a diagnostic, it may NOT gain a behaviour.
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
            (false, false, _) => "lever=Off,saving=Off (wall control)",
            (true, true, true) => "lever=On,saving=On (microscope)",
            (true, true, false) => "lever=On,saving=On,obs=Off (inertness twin)",
            _ => "unused cell",
        }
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

fn oven_of(cfg: &SettlementConfig) -> GoodId {
    cfg.chain.as_ref().expect("chain").content.oven()
}

// --- §3 config-layer guards: G-2, G-5, substrate identity, and the 4 == 4 disclosure -------------

/// G-2's predicate. Replicates the PRIVATE `chain_config_birth_stock_saving_active`
/// (`sim/src/settlement/mod.rs`, where the whole `chain_config_*` family lives — `gates.rs` holds
/// only the `chain_runtime_*` twins) from the public config fields, including the prerequisite
/// chain it delegates through: `earned_provisioning` → `mortal_producer_inheritance` →
/// `mortal_chain_producers`.
fn saving_gate_active(cfg: &SettlementConfig) -> bool {
    cfg.chain.as_ref().is_some_and(|chain| {
        chain.birth_stock_saving
            && chain.birth_stock_saving_mode == BirthStockSavingMode::Motive
            && chain.earned_provisioning
            && chain.mortal_producer_inheritance
            && chain.mortal_chain_producers
    })
}

/// The config-layer guards for one cell, field-by-field against the §2.2 recipe — never identity to
/// another test crate's private constructor.
fn assert_cell_guards(cell: Cell) {
    let cfg = cell_config(cell);
    let recipe = SettlementConfig::frontier_mortal_producers_earned();
    let recipe_chain = recipe.chain.as_ref().expect("chain");
    let chain = cfg.chain.as_ref().expect("chain");
    let label = cell.label();

    // The two §2.2 restores are REAL deltas on the constructor, not silent no-ops.
    assert_eq!(
        (
            recipe_chain.producer_subsistence,
            recipe_chain.stale_input_price_fix,
            chain.producer_subsistence,
            chain.stale_input_price_fix
        ),
        (0, false, SUBSISTENCE_AND_SAVING_TARGET, true),
        "{label}: the §2.2 restores are not deltas on `..._earned()`"
    );
    // The §2.2 "assert, do not set" list — already true on this base, and NOT treatments.
    assert_eq!(
        (
            chain.earned_provisioning,
            chain.mortal_producer_inheritance,
            chain.mortal_chain_producers,
            chain.mortal_producer_tool_inheritance,
            chain.producer_house_cap
        ),
        (true, true, true, true, PRODUCER_HOUSE_CAP),
        "{label}: the §2.2 assert-do-not-set list moved"
    );
    let demo = cfg.demography.as_ref().expect("demography");
    let producer_start = demo
        .households
        .len()
        .checked_sub(PRODUCER_HOUSEHOLDS)
        .expect("the heritable constructor appends the producer households");
    assert!(producer_start > 0, "{label}: no lineage surround");

    // The 4 == 4 disclosure, PINNED rather than assumed: the subsistence level and the birth-stock
    // saving target are the same number here, so `reached_four` conflates them (header caveat).
    assert_eq!(
        (chain.producer_subsistence, demo.child_food_endowment),
        (SUBSISTENCE_AND_SAVING_TARGET, SUBSISTENCE_AND_SAVING_TARGET),
        "{label}: the disclosed 4 == 4 coincidence no longer holds — the header caveat is stale"
    );

    // Nothing but the named fields moved anywhere in the config: normalizing exactly those back
    // must reproduce the constructor bit for bit. `SettlementConfig` is `PartialEq`, so this
    // covers demography, dynamics, rosters and geometry too, not just the chain block.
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
        "{label}: the cell config differs from the §2.2 recipe somewhere OTHER than the seven \
         named fields — the substrate moved"
    );

    // G-2: the saving motive is gate-active in exactly the saving-On cells.
    assert_eq!(
        saving_gate_active(&cfg),
        cell.saving,
        "{label}: G-2 — the saving gate must be active in exactly the saving-On cells"
    );
    // G-5: no starvation confound — asserted, not assumed.
    assert_eq!(
        cfg.dynamics.hunger_critical,
        cfg.dynamics.need_max + 1,
        "{label}: G-5 — starvation death must be impossible on this base"
    );
}

fn assert_all_cell_guards() {
    for cell in [wall_cell(), microscope_cell(50), twin_cell(50)] {
        assert_cell_guards(cell);
    }
}

// --- §2.2 the wall finder (unchanged rule; Option-returning) --------------------------------------

/// The (Off, Off) control's first post-founder-Baker-death Bake `InputPriceAbsent` wall tick `W`.
/// `None` means the substrate never de-staffs on that seed: reported, never a suite failure.
fn find_wall(seed: u64) -> Option<u64> {
    let cfg = cell_config(wall_cell());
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

// --- G-6: the obs-OFF inertness twin -------------------------------------------------------------

/// G-6. The obs flag's ENTIRE digest footprint is the ON-only two-byte `[32, 1]` tag emission, so a
/// behaviourally inert observation leaves the ON stream exactly two bytes longer than the OFF one
/// and identical everywhere else. The C3R.m side record and the sim counters add NO config field
/// and NO serialization, so that identity must still hold byte for byte — if the diagnostic ever
/// perturbed a decision, the realized state would diverge and this fires.
fn assert_obs_is_off_plus_tag32(on: &Settlement, off: &Settlement, context: &str) {
    let on_bytes = on.canonical_bytes();
    let off_bytes = off.canonical_bytes();
    assert_eq!(
        on_bytes.len(),
        off_bytes.len() + 2,
        "{context}: G-6 — the obs-ON stream must be exactly two bytes longer than its twin"
    );
    // No difference over the zipped prefix means the tag is the STREAM SUFFIX — an inert twin,
    // not a violation, so it must not read as one. The three assertions below still hold there:
    // the last two bytes are the tag and the (empty) remainder matches.
    let split = on_bytes
        .iter()
        .zip(&off_bytes)
        .position(|(a, b)| a != b)
        .unwrap_or(off_bytes.len());
    assert_eq!(
        &on_bytes[split..split + 2],
        &[32u8, 1u8],
        "{context}: G-6 — the sole digest delta must be the [32, 1] tag-32 emission"
    );
    assert_eq!(
        &on_bytes[split + 2..],
        &off_bytes[split..],
        "{context}: G-6 — removing the [32, 1] emission must yield the twin's bytes exactly; the \
         C3R.m diagnostic is NOT behaviourally inert here"
    );
}

// --- the run ------------------------------------------------------------------------------------

/// Everything one seed measures. `Debug` IS the per-seed table row, so a printed row cannot
/// silently omit a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SeedRow {
    seed: u64,
    w: u64,
    /// Post-`W` `no_bid_posted` — the §2.4 voting `mass`.
    mass: u64,
    /// The whole-run `no_bid_posted`, for the totals-level G-3 check.
    mass_whole_run: u64,
    /// Post-`W` decomposition of `mass`.
    bid: BidOutcomeCounts,
    /// Whole-run decomposition.
    bid_whole_run: BidOutcomeCounts,
    /// The amended V-2 denominator (§1.4): post-`W` `filled + unfilled`.
    denominator: u64,
    /// G-4's independent per-tick recount of the same denominator.
    independent: u64,
    /// Post-`W` money-priced spot ticks with a non-empty snapshot.
    spot_ticks: u64,
    filled: u64,
    unfilled: u64,
}

fn loss_totals(obs: &SavingAllocationObs) -> (u64, u64, u64) {
    (obs.filled, obs.unfilled(), obs.no_bid_posted)
}

/// Sum the per-tick bid decomposition over the rows at or after `from_tick`. `supply_series` rows
/// carry their own tick, so the post-`W` window is an exact sum — never a cumulative subtraction.
fn bid_since(obs: &SavingAllocationObs, from_tick: u64) -> BidOutcomeCounts {
    obs.supply_series
        .iter()
        .filter(|row| row.tick >= from_tick)
        .fold(BidOutcomeCounts::default(), |acc, row| acc.merged(row.bid))
}

/// Run the microscope cell and its obs-OFF twin in LOCKSTEP to the horizon, snapshotting the
/// cumulative loss counters at `W`. G-1 (conservation) and G-6 (twin inertness) are checked inline,
/// every tick, in both cells.
fn run_seed(seed: u64, w: u64) -> SeedRow {
    let mut micro = Settlement::generate(seed, &cell_config(microscope_cell(w)));
    let mut twin = Settlement::generate(seed, &cell_config(twin_cell(w)));
    assert_obs_is_off_plus_tag32(&micro, &twin, &format!("seed {seed} at generation"));

    let mut at_w = (0u64, 0u64, 0u64);
    // G-4's INDEPENDENT recount: after each post-`W` tick that opened a money-priced spot pass,
    // add the size of the C3R.d attribution snapshot captured at that tick's real pre-market seam.
    // It never reads the outcome counters whose denominator it checks.
    let mut independent = 0u64;
    let mut spot_ticks = 0u64;

    for tick in 0..HORIZON {
        if tick == w {
            at_w = loss_totals(micro.saving_allocation_obs_report());
        }
        let rows_before = micro.saving_allocation_obs_report().supply_series.len();

        let micro_report = micro.econ_tick();
        let twin_report = twin.econ_tick();
        // G-1: whole-system conservation every econ tick, in both cells.
        assert!(
            micro_report.conserves(),
            "seed {seed} [{}]: conservation broke at tick {tick}",
            microscope_cell(w).label()
        );
        assert!(
            twin_report.conserves(),
            "seed {seed} [{}]: conservation broke at tick {tick}",
            twin_cell(w).label()
        );
        assert_obs_is_off_plus_tag32(&micro, &twin, &format!("seed {seed} after tick {tick}"));

        if tick >= w {
            let obs = micro.saving_allocation_obs_report();
            let opened_spot_pass = obs.supply_series.len() == rows_before + 1
                && obs.supply_series.last().is_some_and(|row| row.tick == tick);
            if opened_spot_pass {
                independent += micro.birth_stock_attribution_members().len() as u64;
                spot_ticks += 1;
            }
        }
    }

    let obs = micro.saving_allocation_obs_report();
    let (filled, unfilled, no_bid_posted) = loss_totals(obs);
    SeedRow {
        seed,
        w,
        mass: no_bid_posted - at_w.2,
        mass_whole_run: no_bid_posted,
        bid: bid_since(obs, w),
        bid_whole_run: bid_since(obs, 0),
        denominator: (filled - at_w.0) + (unfilled - at_w.1),
        independent,
        spot_ticks,
        filled: filled - at_w.0,
        unfilled: unfilled - at_w.1,
    }
}

// --- §3 the run-level guards (G-3, G-4, G-7) -----------------------------------------------------

/// G-3, at BOTH partition levels, plus G-7's four anomaly zeros and the classifier's own residual
/// buckets. Checked on the post-`W` window AND on the whole run, so a residual cannot hide outside
/// the voting window.
fn assert_partition_guards(row: &SeedRow) {
    let seed = row.seed;
    for (window, counts, mass) in [
        ("post-W", row.bid, row.mass),
        ("whole-run", row.bid_whole_run, row.mass_whole_run),
    ] {
        // G-3 equality 1: the outer no-quote leaves sum exactly to `no_bid_posted`.
        assert_eq!(
            counts.outer_total(),
            mass,
            "seed {seed} [{window}]: G-3 (1) — the outer no-quote leaves must sum to \
             no_bid_posted; residual never absorbed ({counts:?})"
        );
        // G-3 equality 2: the `ReservationNone` sub-leaves sum exactly to `ReservationNone`, with
        // reservation-conflict REPLACING — not overlapping — the ordinary cashless leaf.
        assert_eq!(
            counts.sub_leaf_total(),
            counts.reservation_none,
            "seed {seed} [{window}]: G-3 (2) — the ReservationNone sub-leaves must sum to \
             ReservationNone ({counts:?})"
        );
        // G-7: the four anomaly buckets are identically zero on this substrate. A non-zero count
        // means the substrate is not the one this analysis pinned — a SUITE FAILURE, never a
        // reclassification.
        assert_eq!(
            (
                counts.clamp_zero,
                counts.target_not_provisioned,
                counts.money_good_or_zero_qty,
                counts.defensive_exit
            ),
            (0, 0, 0, 0),
            "seed {seed} [{window}]: G-7 — an anomaly bucket fired ({counts:?})"
        );
        // The classifier's own residuals: an opportunity the join could not attribute to a leaf,
        // or a leaf the two engine records disagree about. Reported, never diagnosed.
        assert_eq!(
            (counts.unattributed, counts.unresolved),
            (0, 0),
            "seed {seed} [{window}]: the bid classifier left an unattributed opportunity \
             ({counts:?})"
        );
        // §2.4's own precondition: with the anomaly buckets and residuals at zero, the five
        // DIAGNOSIS FAMILIES partition `mass` exactly — so a share of `mass` is a share of
        // something the families actually cover, and the vote below is over a real partition.
        assert_eq!(
            FAMILIES
                .iter()
                .map(|&family| family_count(counts, family))
                .sum::<u64>(),
            mass,
            "seed {seed} [{window}]: the diagnosis families must partition no_bid_posted \
             ({counts:?})"
        );
    }
    // G-4: the amended V-2 denominator (§1.4) equals the independent per-tick recount. A zero
    // denominator abstains (below) but must still agree with the recount.
    assert_eq!(
        row.denominator, row.independent,
        "seed {seed}: G-4 — the post-W opportunity denominator must equal the independent \
         pre-market recount"
    );
}

// --- §2.4 the diagnosis families and the voting rule ---------------------------------------------

/// §2.5 — the reported diagnosis names. NONE of them authorises a mechanism milestone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    /// `NoUnprovidedTarget` — the opportunity was already provisioned when the bid was attempted.
    RecordCorrection,
    /// `NoGold` without reservation conflict — the bidder held nothing at all.
    CashlessAtAttempt,
    /// `NoGold` WITH reservation conflict (§1.2) — the whole balance was already committed.
    ReservationConflict,
    /// `MoneyExhausts` — money allocated to higher-ranked wants left a zero price.
    ProtectedBalance,
    /// `AvailableAgentFailure` + `PostFailure` — ONE family, two leaves (§−0.6 #6). Deliberately
    /// NOT called "microstructure": that term already means arrival-order competitive loss.
    PostingPathFailure,
}

const FAMILIES: [Family; 5] = [
    Family::RecordCorrection,
    Family::CashlessAtAttempt,
    Family::ReservationConflict,
    Family::ProtectedBalance,
    Family::PostingPathFailure,
];

/// Counts are aggregated into FAMILIES first, then voted — never voted per raw leaf.
fn family_count(counts: BidOutcomeCounts, family: Family) -> u64 {
    match family {
        Family::RecordCorrection => counts.no_unprovided_target,
        Family::CashlessAtAttempt => counts.cashless_at_attempt,
        Family::ReservationConflict => counts.reservation_conflict,
        Family::ProtectedBalance => counts.money_exhausts,
        Family::PostingPathFailure => counts.available_agent_failure + counts.post_failure,
    }
}

/// One seed's ballot. Abstentions carry their reason so the table stays legible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vote {
    Cast(Family),
    NoWall,
    ZeroDenominator,
    ZeroMass,
    NoStrictMajority,
}

/// §2.4. A seed votes only if `mass > 0` AND exactly one family holds STRICTLY more than 50% of
/// `mass`. Zero-mass seeds, ties, and zero-denominator seeds abstain. `> 50%` is exclusive by
/// construction, so a 50/50 tie elects nobody.
fn seed_vote(row: &SeedRow) -> Vote {
    if row.denominator == 0 {
        return Vote::ZeroDenominator;
    }
    if row.mass == 0 {
        return Vote::ZeroMass;
    }
    let mut winners = FAMILIES
        .iter()
        .copied()
        .filter(|&family| family_count(row.bid, family) * 2 > row.mass);
    match (winners.next(), winners.next()) {
        (Some(family), None) => Vote::Cast(family),
        _ => Vote::NoStrictMajority,
    }
}

/// The inverse of [`seed_vote`]: the reported ballot's own condition must hold, and every
/// abstention must be the FIRST abstention condition that applies. Separate code from the vote
/// itself, so reordering the vote's branches fires this.
fn assert_vote_determinate(row: &SeedRow, vote: Vote) {
    let seed = row.seed;
    let majority = |family: Family| family_count(row.bid, family) * 2 > row.mass;
    let majorities = FAMILIES.iter().copied().filter(|&f| majority(f)).count();
    // Strict `>50%` admits at most one winner — the property the `≥50%` rule lacked.
    assert!(
        majorities <= 1,
        "seed {seed}: two families cannot both hold a strict majority of {} ({:?})",
        row.mass,
        row.bid
    );
    match vote {
        Vote::Cast(family) => {
            assert!(
                row.denominator > 0 && row.mass > 0 && majority(family),
                "seed {seed}: {family:?} was reported but its own condition is false ({row:?})"
            );
        }
        Vote::ZeroDenominator => assert_eq!(
            row.denominator, 0,
            "seed {seed}: ZeroDenominator reported with a positive denominator"
        ),
        Vote::ZeroMass => assert!(
            row.denominator > 0 && row.mass == 0,
            "seed {seed}: ZeroMass reported although an earlier abstention applies ({row:?})"
        ),
        Vote::NoStrictMajority => assert!(
            row.denominator > 0 && row.mass > 0 && majorities == 0,
            "seed {seed}: NoStrictMajority reported although a family holds one ({row:?})"
        ),
        Vote::NoWall => panic!("seed {seed}: NoWall is decided before a row exists"),
    }
}

/// §2.4 — a family wins with ≥ 3 votes; otherwise `INDETERMINATE`. There is no global ambiguity
/// veto: an ambiguous seed invalidates only its own vote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Diagnosis {
    Reported(Family),
    Indeterminate,
}

const VOTES_TO_WIN: usize = 3;

fn votes_for(votes: &[Vote], family: Family) -> usize {
    votes.iter().filter(|v| **v == Vote::Cast(family)).count()
}

fn diagnose(votes: &[Vote]) -> Diagnosis {
    match FAMILIES
        .iter()
        .copied()
        .find(|&family| votes_for(votes, family) >= VOTES_TO_WIN)
    {
        Some(family) => Diagnosis::Reported(family),
        None => Diagnosis::Indeterminate,
    }
}

/// The grid half of the inverse pair: a reported family must clear the threshold and be the unique
/// family that does; `INDETERMINATE` must mean no family cleared it.
fn assert_diagnosis_determinate(diagnosis: Diagnosis, votes: &[Vote]) {
    let cleared = FAMILIES
        .iter()
        .copied()
        .filter(|&f| votes_for(votes, f) >= VOTES_TO_WIN)
        .count();
    match diagnosis {
        Diagnosis::Reported(family) => {
            assert!(
                votes_for(votes, family) >= VOTES_TO_WIN && cleared == 1,
                "{family:?} is not the unique family with ≥{VOTES_TO_WIN} votes ({votes:?})"
            );
        }
        Diagnosis::Indeterminate => assert_eq!(
            cleared, 0,
            "INDETERMINATE was reported although a family cleared the threshold ({votes:?})"
        ),
    }
}

// --- reporting -----------------------------------------------------------------------------------

fn print_seed(row: &SeedRow, vote: Vote) {
    let families: Vec<(Family, u64)> = FAMILIES
        .iter()
        .copied()
        .map(|family| (family, family_count(row.bid, family)))
        .collect();
    println!(
        "C3R.m seed={} W={} mass(post-W no_bid_posted)={} denominator={} independent={} \
         spot_ticks={} filled={} unfilled={} | families={families:?} | vote={vote:?}",
        row.seed,
        row.w,
        row.mass,
        row.denominator,
        row.independent,
        row.spot_ticks,
        row.filled,
        row.unfilled,
    );
    println!("C3R.m seed={} RAW post-W={:?}", row.seed, row.bid);
    println!(
        "C3R.m seed={} RAW whole-run mass={} {:?}",
        row.seed, row.mass_whole_run, row.bid_whole_run
    );
}

// --- the experiment ------------------------------------------------------------------------------

/// The config-layer guards alone, so a substrate drift fails in one second rather than after
/// fifteen 1 600-tick runs.
#[test]
fn substrate_guards_hold() {
    assert_all_cell_guards();
}

/// The pre-registered decomposition. Reports; asserts only the guards and the classifier's own
/// internal consistency. NO diagnosis is expected and none is asserted.
#[test]
fn bid_outcome_microscope() {
    assert_all_cell_guards();
    println!(
        "C3R.m — what is inside `no_bid_posted`? seeds={SEEDS:?} horizon={HORIZON} \
         CAVEAT: producer_subsistence == child_food_endowment == {SUBSISTENCE_AND_SAVING_TARGET} \
         on this substrate, so `reached_four` conflates the saving target with the subsistence \
         line; C-1 (the exact <4 → 4 crossing) is future work and is NOT measured here."
    );

    let mut votes = Vec::new();
    let mut seeds_without_a_wall = BTreeSet::new();
    for seed in SEEDS {
        let Some(w) = find_wall(seed) else {
            // No wall means the (On, On) cell has no activation tick and does not exist. Reported
            // as an abstention, never as a suite failure.
            seeds_without_a_wall.insert(seed);
            votes.push(Vote::NoWall);
            println!("C3R.m seed={seed} W=None — no wall on this seed; the cell does not exist");
            continue;
        };
        let row = run_seed(seed, w);
        assert_partition_guards(&row);
        let vote = seed_vote(&row);
        assert_vote_determinate(&row, vote);
        print_seed(&row, vote);
        votes.push(vote);
    }

    let diagnosis = diagnose(&votes);
    assert_diagnosis_determinate(diagnosis, &votes);
    let ballots: Vec<(u64, Vote)> = SEEDS.iter().copied().zip(votes.iter().copied()).collect();
    let tally: Vec<(Family, usize)> = FAMILIES
        .iter()
        .copied()
        .map(|family| (family, votes_for(&votes, family)))
        .collect();
    // Seeds that actually reached a decomposition — a wall existed, the post-`W` opportunity
    // denominator was positive, AND there was non-zero mass to decompose. Reported in the table
    // below, then asserted non-zero.
    //
    // `ZeroMass` MUST be excluded here. It was not, originally, and that made the non-vacuity
    // assertion below unfalsifiable in the one way that matters: every seed could reach the wall
    // with a positive denominator and still decompose *nothing*, and `measured` would count all
    // five. An instrument that measured an empty split would have reported success.
    let measured = votes
        .iter()
        .filter(|vote| !matches!(vote, Vote::NoWall | Vote::ZeroDenominator | Vote::ZeroMass))
        .count();
    println!(
        "C3R.m DIAGNOSIS={diagnosis:?} (≥{VOTES_TO_WIN} of {} seeds) measured_seeds={measured} \
         tally={tally:?} ballots={ballots:?} seeds_without_a_wall={seeds_without_a_wall:?}",
        SEEDS.len()
    );
    println!(
        "C3R.m NOTE: no diagnosis above authorises a mechanism milestone; choosing a successor \
         from it is a separate, argued decision."
    );
    // The instrument's own non-vacuity guard — the landed `independent > 0` tripwire
    // (`sim/tests/saving_allocation_obs.rs`) lifted from one seed to the experiment. Each
    // per-seed abstention above remains legitimate on its own, but if EVERY seed took one before
    // a decomposition existed, this suite classified nothing, and the `INDETERMINATE` it would
    // print is an artefact of a dead instrument — indistinguishable in the reported result from a
    // live one that found no majority. This asserts the apparatus ran. It asserts nothing
    // whatsoever about which family wins, and no diagnosis above is expected or asserted.
    assert!(
        measured > 0,
        "the instrument is vacuous: every seed abstained before a decomposition existed, so \
         {diagnosis:?} measures nothing ({ballots:?})"
    );
}
