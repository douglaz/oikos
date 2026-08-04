//! C3R.e-obs (impl-66) -- the allocation-contest instrumentation.
//!
//! A PURE-OBSERVATION slice: for every saving quote-opportunity that does not Fill it
//! assigns exactly one §2 outcome and aggregates the outcomes into families. NOTHING here
//! changes behavior — the hard guards below pin that: the digest differs from OFF by exactly
//! the two-byte tag-32 emission, the obs flag is byte-inert with the motive off, the outcome
//! families partition the unfilled opportunities, and the obs-ON headline reproduces the
//! landed C3R.d metrics AND verdict.
//!
//! The C3R.d verdict is NOT a printed label: the oracle runs all four C3R.d cells through the
//! SAME real classifier (`common::classify`, shared with the C3R.d suite) and `assert_eq!`s
//! the computed verdict enum against the landed expectation (impl-66 repair §1). The
//! opportunity denominator is cross-checked by an INDEPENDENT eligible-opportunity recount off
//! the attribution snapshot, not only the family-sum tautology (repair §3).
//!
//! **impl-80 / C3R.n — the loss-renormalized split.** Report §40 retracted the five-family
//! split over the raw `unfilled()` denominator *as a diagnosis*: that denominator counts
//! bidders whose staple want was already provisioned as losers of an allocation contest, so
//! shares taken over it are not loss shares. The retracted reporter is retired below —
//! `print_diagnosis` now prints those counts as reported data and names no winner. The
//! diagnosis this suite reaches is the loss-renormalized one of
//! `docs/impl-80-c3rn-loss-renormalized-split.md` §3: `N` (already-provisioned) is removed
//! from `U` and the eight true-loss families of §3.3 are voted over `L = U − N`. That
//! measurement, its §4 guards, its §5 vote and the corpus bucket live in
//! [`renormalized_loss_split_reaches_the_corpus_bucket`]. **The bucket is computed, never
//! pinned** — it is the milestone's result, so no test here expects a family or a bucket.

mod common;

use common::{classify, trace, trace_with_config, Cell, Verdict};
// `BidOutcomeCounts` is reached through the already-public `settlement` module rather than a
// new crate-root re-export, so this milestone stays test-side only (the C3R.m pattern).
use sim::settlement::BidOutcomeCounts;
use sim::{SavingAllocationObs, Settlement, SettlementConfig};

const SEEDS: [u64; 5] = [3, 7, 11, 19, 23];
const RUN_TICKS: u64 = 1_600;
// The same-seed C3R.c no-motive birth anchor (the identity/reference cell).
const EXPECTED_NO_MOTIVE_BIRTHS: [u64; 5] = [2, 3, 5, 2, 1];

/// The landed C3R.d headline facts pinned as the behavioral oracle: obs ON must reproduce
/// each `(producer_births, attributable_purchases, reached_four)` triple AND the verdict the
/// REAL classifier computes from the four-cell grid.
struct Pinned {
    seed: u64,
    verdict: Verdict,
    births: u64,
    attributable: u64,
    reached_four: usize,
}

const ORACLE: [Pinned; 5] = [
    Pinned {
        seed: 3,
        verdict: Verdict::BirthsResumeStructureStillDies,
        births: 3,
        attributable: 3,
        reached_four: 3,
    },
    Pinned {
        seed: 7,
        verdict: Verdict::BaseUnviable,
        births: 0,
        attributable: 5,
        reached_four: 0,
    },
    Pinned {
        seed: 11,
        verdict: Verdict::BirthStockRaceLost,
        births: 0,
        attributable: 7,
        reached_four: 0,
    },
    Pinned {
        seed: 19,
        verdict: Verdict::StockReachedBirthsStillBlocked,
        births: 1,
        attributable: 6,
        reached_four: 1,
    },
    Pinned {
        seed: 23,
        verdict: Verdict::StockReachedBirthsStillBlocked,
        births: 1,
        attributable: 3,
        reached_four: 1,
    },
];

/// The C3R.d headline cell with the allocation-contest observation ON.
fn headline_obs_on() -> SettlementConfig {
    let mut cfg = SettlementConfig::frontier_mortal_producers_saving();
    cfg.chain.as_mut().expect("chain").saving_allocation_obs = true;
    cfg
}

/// The identical headline cell with the observation OFF (the digest-delta baseline).
fn headline_obs_off() -> SettlementConfig {
    SettlementConfig::frontier_mortal_producers_saving()
}

/// The no-motive earned reference cell — the obs gate is inactive here (no motive), so
/// the instrumentation is inert. Kept only to anchor the C3R.c reference facts.
fn reference_cell() -> SettlementConfig {
    SettlementConfig::frontier_mortal_producers_earned()
}

/// C3R.n §4.1 G-7 — the checkpoints the digest-inertness twin is compared at, ASCENDING: the
/// driver below steps a single pair of settlements forward to each in turn, so the whole set
/// costs one run per seed. Widened by impl-80 from seed 3 at {0, 200} to all five seeds at
/// {0, 200, 800, 1600} because the C3R.n reader is new: the reader reads the obs-ON run, so
/// the claim that obs-ON *is* obs-OFF plus a tag now has to hold everywhere that reader looks,
/// not on one seed's first eighth.
const DIGEST_CHECKPOINTS: [u64; 4] = [0, 200, 800, RUN_TICKS];

/// Hard guard (C3R.n G-7): the ENTIRE digest footprint of the observation is the ON-only
/// two-byte `[32, 1]` tag emission. ON is exactly two bytes longer than OFF, and removing that
/// emission yields the OFF stream byte-for-byte — proving pure observation (no wants, no
/// transfers, no behavior) both at generation and after stepping.
#[test]
fn obs_digest_is_off_plus_the_single_tag32_emission() {
    for seed in SEEDS {
        let mut on = Settlement::generate(seed, &headline_obs_on());
        let mut off = Settlement::generate(seed, &headline_obs_off());
        let mut ticks = 0u64;
        for checkpoint in DIGEST_CHECKPOINTS {
            while ticks < checkpoint {
                on.econ_tick();
                off.econ_tick();
                ticks += 1;
            }
            let on_bytes = on.canonical_bytes();
            let off_bytes = off.canonical_bytes();
            assert_eq!(
                on_bytes.len(),
                off_bytes.len() + 2,
                "seed {seed}: ON canonical bytes must be exactly two longer than OFF \
                 ({checkpoint} ticks)"
            );
            let split = on_bytes
                .iter()
                .zip(&off_bytes)
                .position(|(a, b)| a != b)
                .expect("ON and OFF must differ at the tag-32 emission");
            assert_eq!(
                &on_bytes[split..split + 2],
                &[32u8, 1u8],
                "seed {seed}: the sole digest delta must be the [32, 1] tag-32 emission \
                 ({checkpoint} ticks)"
            );
            assert_eq!(
                &on_bytes[split + 2..],
                &off_bytes[split..],
                "seed {seed}: removing the [32, 1] emission must yield the OFF bytes \
                 byte-for-byte ({checkpoint} ticks)"
            );
        }
    }
}

/// Hard guard: the obs flag is gated behind the motive (mode 1). With the motive OFF the
/// gate is inactive, so setting the flag emits no tag and is byte-identical to the base —
/// no prior base can shift under a flag-off (canonicalized ON-only).
#[test]
fn obs_flag_is_byte_inert_when_the_motive_is_off() {
    let seed = SEEDS[0];
    let base = Settlement::generate(seed, &reference_cell());
    let mut flagged = reference_cell();
    flagged.chain.as_mut().expect("chain").saving_allocation_obs = true;
    let flagged = Settlement::generate(seed, &flagged);
    assert_eq!(
        base.canonical_bytes(),
        flagged.canonical_bytes(),
        "the obs flag with the motive off must be byte-identical (the gate is inactive)"
    );
}

/// The pinned five-seed oracle + the totality invariant + the printed diagnosis. The oracle
/// runs the FOUR C3R.d cells (Headline obs-ON, SufficiencyControl, NoMotiveReference,
/// MintOnReference) through the SAME real classifier the C3R.d suite uses, and `assert_eq!`s
/// the COMPUTED verdict against the landed expectation — no display-only label. The obs-ON
/// headline reproduces the landed C3R.d `(births, attributable, reached_four)` metrics with
/// zero behavioral drift.
#[test]
fn obs_reproduces_the_landed_c3rd_headline_verdict_and_prints_the_diagnosis() {
    println!(
        "C3R.e-obs allocation-contest diagnosis (obs ON) — seeds={SEEDS:?}, ticks={RUN_TICKS}"
    );
    for (index, pinned) in ORACLE.iter().enumerate() {
        // The four C3R.d cells, exactly as the C3R.d suite forms them — except the Headline
        // runs with the allocation-obs flag ON (behaviorally inert, so the metrics/verdict
        // are unchanged). `trace_with_config` also hands back the driven settlement so we can
        // read its runtime-only obs report.
        let reference = trace(pinned.seed, Cell::NoMotiveReference);
        let mint_on = trace(pinned.seed, Cell::MintOnReference);
        let control = trace(pinned.seed, Cell::SufficiencyControl);
        let (headline, headline_settlement) =
            trace_with_config(pinned.seed, Cell::Headline, headline_obs_on());

        // ORACLE (repair §1): the verdict is COMPUTED by the real classifier and asserted,
        // never a printed constant. If obs ON perturbed any classification input the verdict
        // would drift and this fails.
        let verdict = classify(&headline, &control, &reference, &mint_on);
        assert_eq!(
            verdict, pinned.verdict,
            "seed {}: the real classifier's verdict drifted from the landed C3R.d cell",
            pinned.seed
        );

        // The exact landed metric pins are KEPT — they are the classifier's own inputs, so
        // pinning them and the verdict together closes the underdetermination the display-only
        // label left open.
        assert_eq!(
            headline.producer_births, pinned.births,
            "seed {}: obs ON changed producer_births",
            pinned.seed
        );
        assert_eq!(
            headline.attributable_purchases, pinned.attributable,
            "seed {}: obs ON changed attributable purchases",
            pinned.seed
        );
        assert_eq!(
            headline.reached_four, pinned.reached_four,
            "seed {}: obs ON changed reached_four",
            pinned.seed
        );
        assert_eq!(
            reference.producer_births, EXPECTED_NO_MOTIVE_BIRTHS[index],
            "seed {}: the no-motive reference anchor drifted",
            pinned.seed
        );

        let obs = headline_settlement.saving_allocation_obs_report();
        // `filled` counts distinct eligible buyer-tick opportunities, while attributable
        // purchases counts units. A carried unit may fill before the member's quote turn and
        // a newly posted unit may fill later in the same pass, so quantity can exceed the
        // opportunity count even though both use the same eligibility snapshot.
        assert!(
            obs.filled <= headline.attributable_purchases,
            "seed {}: distinct filled opportunities cannot exceed purchased quantity",
            pinned.seed
        );
        assert!(
            obs.filled + obs.unfilled() > 0,
            "seed {}: the allocation oracle must observe a non-empty opportunity domain",
            pinned.seed
        );

        // TOTALITY (a bookkeeping invariant, not a result): every unfilled opportunity got
        // exactly one outcome, so the five families partition `unfilled()` exactly, and the
        // CompetitiveLoss bases partition the competitive-loss total.
        let family_sum = obs.offer_scarcity()
            + obs.allocation_priority()
            + obs.microstructure_loss()
            + obs.gold_bind()
            + obs.residual();
        assert_eq!(
            family_sum,
            obs.unfilled(),
            "seed {}: the five families must partition the unfilled opportunities",
            pinned.seed
        );
        assert_eq!(
            obs.competitive_loss_total(),
            obs.allocation_priority() + obs.microstructure_loss() + obs.post_exit_loss(),
            "seed {}: the CompetitiveLoss bases must partition the competitive-loss total",
            pinned.seed
        );
        let phases = [
            obs.death_phase,
            obs.pre_market_phase,
            obs.market_phase,
            obs.production_own_use_phase,
            obs.birth_phase,
            obs.end_of_tick_phase,
        ];
        for phase in phases {
            assert_eq!(
                phase.physical_delta,
                phase.attributed_delta + phase.within_phase_ambiguous,
                "seed {}: each stock phase must reconcile before ambiguity",
                pinned.seed
            );
        }
        assert_eq!(
            phases.iter().map(|phase| phase.physical_delta).sum::<i64>(),
            obs.phys_net_delta,
            "seed {}: pinned phase seams must partition the measured physical delta",
            pinned.seed
        );
        assert_eq!(
            phases
                .iter()
                .map(|phase| phase.within_phase_ambiguous)
                .sum::<i64>(),
            obs.phys_within_phase_ambiguous,
            "seed {}: only reconciled phase residuals may be reported ambiguous",
            pinned.seed
        );

        // DIAGNOSIS: printed, NEVER asserted.
        print_diagnosis(pinned, verdict, obs);
    }
}

/// Repair §3: the INDEPENDENT eligible-opportunity count, driven per tick over one 1,600-tick
/// headline obs-ON run. After each tick, this reads the public accessor for the C3R.d
/// attribution snapshot captured at the actual pre-market seam. It adds that set's size only
/// when the observation report gained a supply row for the same tick, proving the tick opened
/// a money-priced spot pass (`PassStart`). Neither the snapshot accessor nor this accumulator
/// reads the observation outcome counters whose denominator it checks.
#[test]
fn independent_eligible_opportunity_count_via_attribution_snapshot() {
    let seed = ORACLE[0].seed;
    let mut s = Settlement::generate(seed, &headline_obs_on());
    let mut independent = 0u64;
    let mut spot_pass_ticks = 0u64;

    for _ in 0..RUN_TICKS {
        let tick = s.econ_tick_count();
        let supply_rows_before = s.saving_allocation_obs_report().supply_series.len();
        s.econ_tick();

        let obs = s.saving_allocation_obs_report();
        let opened_spot_pass = obs.supply_series.len() == supply_rows_before + 1
            && obs.supply_series.last().is_some_and(|row| row.tick == tick);
        if opened_spot_pass {
            independent += s.birth_stock_attribution_members().len() as u64;
            spot_pass_ticks += 1;
        }
    }

    let obs = s.saving_allocation_obs_report();
    let opportunities = obs.filled + obs.unfilled();
    assert!(independent > 0, "the accessor recount must be non-vacuous");
    assert_eq!(
        independent, opportunities,
        "seed {seed}: the independent pre-market eligible-opportunity recount must equal \
         filled + unfilled"
    );
    println!(
        "seed {seed:>2}: opportunities={opportunities} \
         independent(pre-market accessor)={independent} spot_pass_ticks={spot_pass_ticks}"
    );
}

/// The obs-ON headline's REPORTED DATA. impl-80 §8 retires the reporter that used to live
/// here: report §40 retracted the five-family split over the raw `unfilled()` denominator *as a
/// diagnosis*, because that denominator counts bidders whose staple want was already
/// provisioned as losers of an allocation contest. The five raw counts are kept — they are the
/// measured record and the C3R.n renormalization is computed from the same accumulators — but
/// nothing below names a dominant family, forms a share over `unfilled()`, or reaches a
/// verdict. The diagnosis this suite reaches is the loss-renormalized one printed by
/// [`renormalized_loss_split_reaches_the_corpus_bucket`].
fn print_diagnosis(pinned: &Pinned, verdict: Verdict, obs: &SavingAllocationObs) {
    println!(
        "seed {:>2} [{:?}]: filled={} unfilled={} no_spot_pass_ticks={} drops={}",
        pinned.seed,
        verdict,
        obs.filled,
        obs.unfilled(),
        obs.no_spot_pass_ticks,
        obs.drops
    );
    println!(
        "    raw five-family counts (RETRACTED as a diagnosis per §40 — reported data, no \
         winner named): OfferScarcity={} AllocationPriority={} Microstructure={} GoldBind={} \
         Residual={}",
        obs.offer_scarcity(),
        obs.allocation_priority(),
        obs.microstructure_loss(),
        obs.gold_bind(),
        obs.residual(),
    );
    println!(
        "    atoms: no_bid={} self_ask={} no_ask={} priced_out={} comp_loss={} exec_residual={}",
        obs.no_bid_posted,
        obs.self_ask_only,
        obs.no_executable_ask_in_window,
        obs.all_asks_above_limit,
        obs.competitive_loss_total(),
        obs.execution_residual
    );
    println!(
        "    competitive-loss (basis × winner_intent): {:?}",
        obs.competitive_loss_matrix()
    );
    println!(
        "    phys staple: produced={} consumed={} net_delta={} within_phase_ambiguous={}",
        obs.phys_produced, obs.phys_consumed, obs.phys_net_delta, obs.phys_within_phase_ambiguous
    );
    println!(
        "    phases (physical,reserved,attributed,ambiguous): death={:?} pre_market={:?} \
         market={:?} production/own_use={:?} birth={:?} end={:?}",
        obs.death_phase,
        obs.pre_market_phase,
        obs.market_phase,
        obs.production_own_use_phase,
        obs.birth_phase,
        obs.end_of_tick_phase,
    );
    // §5 supply-side series: the offerable staple supply vs the asks actually posted, so a
    // reader can tell genuine offer scarcity (offerable ~ 0) from quote-generation failure
    // (offerable held, no ask posted) when reading the OfferScarcity family. Printed only.
    let supply = obs.supply_totals();
    println!(
        "    supply: spot_ticks={} offerable_sellers(member={},other={}) posted_asks={} \
         offerable_but_no_ask_ticks={}",
        supply.spot_ticks,
        supply.offerable_sellers_member,
        supply.offerable_sellers_other,
        supply.posted_asks,
        supply.offerable_but_no_ask_ticks,
    );
}

// =================================================================================================
// impl-80 / C3R.n — the loss-renormalized saving split.
//
// Observation-only. No engine change, no flag, no lever; everything below reads accumulators the
// obs gate already populates on this substrate. It measures which family dominates the TRUE-loss
// mass and reports the bucket that measurement lands in. It selects no mechanism, and NOTHING here
// expects a family or a bucket — pinning either would be a check whose outcome was fixed before
// the run, which is exactly the defect this milestone exists to stop repeating.
// =================================================================================================

/// §2 — bumped by any change to the §3.3 classification or the §3.2 renormalization arithmetic
/// below. The *commit* half of the identity is supplied by the landing commit, never fabricated
/// here.
const DETECTOR_VERSION: u32 = 1;

/// §5.1, pinned before any read: a seed votes only if its true-loss mass `L` reaches this.
const MASS_FLOOR: u64 = 20;

/// §5.2 — the number of per-seed votes a family needs to take the corpus, and (§5.3) the number
/// of below-floor seeds that make the corpus `MASS_TOO_THIN`.
const VOTES_TO_WIN: usize = 3;

/// The §3.2 fold window. The C3R.d cells run from tick 0 and this substrate has no wall to date
/// from, so the window is the whole run; it stays explicit because the fold below is ported from
/// C3R.m, where the window opened at the wall tick `W`.
const WINDOW_FROM_TICK: u64 = 0;

/// §2 — the run manifest: the deliberately LIGHT identity slice (constructor + explicit
/// flag-delta + seeds + horizon + detector version), not a sealed substrate id with a canonical
/// config hash. One stable single-line record, emitted once per run — this is the only call
/// site, and it is the first statement of the only test that reaches a verdict.
///
/// The published `horizon` is asserted equal to the constant `trace_with_config` actually drives
/// the run with. Without that, changing the shared constant would leave the manifest publishing
/// `horizon=1600` for a differently sized corpus — an identity claim silently going false, which
/// is the one thing a manifest exists to prevent.
fn print_manifest() {
    assert_eq!(
        RUN_TICKS,
        common::RUN_TICKS,
        "manifest horizon drift: this suite publishes horizon={RUN_TICKS} but the run is driven \
         for {} ticks",
        common::RUN_TICKS
    );
    let seeds = SEEDS.map(|seed| seed.to_string()).join(",");
    println!(
        "C3RN-MANIFEST detector={DETECTOR_VERSION} substrate=frontier_mortal_producers_saving \
         flag_delta=[saving_allocation_obs=true] seeds=[{seeds}] horizon={RUN_TICKS} \
         gate=chain_runtime_saving_allocation_obs_active"
    );
}

/// The manifest's `flag_delta` claim, CHECKED rather than asserted in prose — a published
/// identity that is false is the one failure §2 exists to prevent. `SettlementConfig` is
/// `PartialEq`, so normalizing the single named field back must reproduce the constructor across
/// demography, dynamics, rosters and geometry too. This fails if `frontier_mortal_producers_saving`
/// ever absorbs the obs flag (the delta stops being a delta) or if `headline_obs_on` starts moving
/// anything besides it.
fn assert_manifest_flag_delta() {
    let recipe = SettlementConfig::frontier_mortal_producers_saving();
    let recipe_flag = recipe.chain.as_ref().expect("chain").saving_allocation_obs;
    let mut normalized = headline_obs_on();
    let chain = normalized.chain.as_mut().expect("chain");
    assert_eq!(
        (recipe_flag, chain.saving_allocation_obs),
        (false, true),
        "the manifest's flag_delta is not a real delta on frontier_mortal_producers_saving()"
    );
    chain.saving_allocation_obs = recipe_flag;
    assert_eq!(
        normalized, recipe,
        "the obs-ON headline cell differs from frontier_mortal_producers_saving() somewhere \
         OTHER than saving_allocation_obs — the manifest's substrate line is false"
    );
}

/// §3.1/§3.2's windowed fold, ported from `saving_loss_microscope.rs` (`bid_since`): sum the
/// per-tick [`BidOutcomeCounts`] carried on `supply_series` over the rows at or after `from_tick`,
/// using the engine's OWN `merged()` rather than a re-derivation. Rows carry their own tick, so a
/// window is an exact sum and never a cumulative subtraction.
fn bid_since(obs: &SavingAllocationObs, from_tick: u64) -> BidOutcomeCounts {
    obs.supply_series
        .iter()
        .filter(|row| row.tick >= from_tick)
        .fold(BidOutcomeCounts::default(), |acc, row| acc.merged(row.bid))
}

/// §3.3 — the eight TRUE-LOSS families over `L`. Each is a distinct wall with a distinct
/// successor, which is why none of them is merged into a neighbour for tidiness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    /// `cashless_at_attempt` — the bidder held no money at all at the attempt.
    Destitution,
    /// `reservation_conflict` — money at the source, none on the reserve-stripped clone: the
    /// whole balance was already committed to live reservations.
    ReservationConflict,
    /// `money_exhausts` — wants ranked above the saving target absorbed the balance. Classified
    /// BUYER-side per §40's caution: it is not evidence for the seller-side proposal.
    ProtectedBalance,
    /// `self_ask_only` — kept SEPARATE from [`Family::OfferScarcity`], because
    /// `SavingAllocationObs::offer_scarcity()` deliberately excludes it and merging the two would
    /// silently widen a family.
    SelfAskOnly,
    /// `offer_scarcity()` — no executable ask in the window, or every ask above the limit.
    OfferScarcity,
    /// `allocation_priority()` — consumed while live by a strictly higher-limit winner.
    AllocationPriority,
    /// `microstructure_loss()` — arrival order or pre-entry order decided it.
    Microstructure,
    /// `execution_residual + post_exit_loss()`, plus (§4.1 G-5) any mass in the structural
    /// `clamp_zero` / `available_agent_failure` / `post_failure` leaves, which route here rather
    /// than being dropped.
    Residual,
}

/// Deterministic family order: the vote, the tally and every print iterate this array, never a
/// hash map.
const FAMILIES: [Family; 8] = [
    Family::Destitution,
    Family::ReservationConflict,
    Family::ProtectedBalance,
    Family::SelfAskOnly,
    Family::OfferScarcity,
    Family::AllocationPriority,
    Family::Microstructure,
    Family::Residual,
];

impl Family {
    /// The §5.3 bucket name this family carries when it takes the corpus.
    fn bucket_label(self) -> &'static str {
        match self {
            Family::Destitution => "DESTITUTION_DOMINANT",
            Family::ReservationConflict => "RESERVATION_CONFLICT_DOMINANT",
            Family::ProtectedBalance => "PROTECTED_BALANCE_DOMINANT",
            Family::SelfAskOnly => "SELF_ASK_ONLY_DOMINANT",
            Family::OfferScarcity => "OFFER_SCARCITY_DOMINANT",
            Family::AllocationPriority => "ALLOCATION_PRIORITY_DOMINANT",
            Family::Microstructure => "MICROSTRUCTURE_DOMINANT",
            Family::Residual => "RESIDUAL_DOMINANT",
        }
    }

    /// The §5.3 "what it authorizes" column, reproduced so the printed bucket carries its own
    /// pre-registered reading and cannot be re-interpreted after the fact.
    fn authorizes(self) -> &'static str {
        match self {
            Family::Destitution => {
                "the wall is INCOME: the buyer-income / circulation lever is the next mechanism, \
                 and the want architecture is NOT rung 4/5b's next build"
            }
            Family::ReservationConflict => {
                "own-portfolio commitment is the wall: a reservation-lifetime study, not a demand \
                 mechanism"
            }
            Family::ProtectedBalance => {
                "higher-ranked wants absorb the balance — the closest thing to a want-structure \
                 result, but BUYER-side and still not the seller-side proposal"
            }
            Family::SelfAskOnly | Family::OfferScarcity => {
                "the seller side: buyer-side wants are the WRONG next mechanism"
            }
            Family::AllocationPriority => {
                "the allocation contest is real after renormalization — the one bucket that \
                 partially rehabilitates the retracted reading"
            }
            Family::Microstructure => {
                "repair or study market mechanics before making any economic claim"
            }
            Family::Residual => "instrument suspicion, not a finding: no mechanism authorized",
        }
    }
}

/// Everything one seed measures. Every guard message below prints the whole row through
/// `Debug`, so no field a guard depends on can hide from its failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SeedRow {
    seed: u64,
    /// §3.1 `U` — `unfilled()`, the raw six-way partition denominator.
    u: u64,
    /// §3.2 `N` — Σ `bid.no_unprovided_target`. NOT a loss: the want was already provisioned.
    n: u64,
    /// §3.2 `L = U − N` — the true-loss denominator §40 left open.
    l: u64,
    filled: u64,
    /// The §3.2 windowed fold: the source of the three bid-side families and of G-1..G-3, G-5
    /// and the §4.2 tripwires.
    bid: BidOutcomeCounts,
    /// The top-level atoms the other five families come from.
    self_ask_only: u64,
    offer_scarcity: u64,
    allocation_priority: u64,
    microstructure: u64,
    post_exit: u64,
    execution_residual: u64,
}

impl SeedRow {
    /// Build the row from one obs-ON run. Call ONLY after [`assert_leaf_guards`] has passed on
    /// this same fold: G-1 (`outer_total() == no_bid_posted`) and G-2 (`sub_leaf_total() ==
    /// reservation_none`) are what force `N ≤ reservation_none ≤ no_bid_posted ≤ U`, and hence
    /// that the `u - n` below does not underflow.
    fn measure(seed: u64, obs: &SavingAllocationObs, bid: BidOutcomeCounts) -> Self {
        let u = obs.unfilled();
        let n = bid.no_unprovided_target;
        Self {
            seed,
            u,
            n,
            l: u - n,
            filled: obs.filled,
            bid,
            self_ask_only: obs.self_ask_only,
            offer_scarcity: obs.offer_scarcity(),
            allocation_priority: obs.allocation_priority(),
            microstructure: obs.microstructure_loss(),
            post_exit: obs.post_exit_loss(),
            execution_residual: obs.execution_residual,
        }
    }

    /// §3.3, with G-5's routing folded into [`Family::Residual`].
    fn family_count(&self, family: Family) -> u64 {
        match family {
            Family::Destitution => self.bid.cashless_at_attempt,
            Family::ReservationConflict => self.bid.reservation_conflict,
            Family::ProtectedBalance => self.bid.money_exhausts,
            Family::SelfAskOnly => self.self_ask_only,
            Family::OfferScarcity => self.offer_scarcity,
            Family::AllocationPriority => self.allocation_priority,
            Family::Microstructure => self.microstructure,
            Family::Residual => {
                self.execution_residual + self.post_exit + self.structural_leaf_mass()
            }
        }
    }

    /// §4.1 G-5's three structural leaves. Unlike the §4.2 three they carry no documented
    /// unreachability argument on this substrate, so G-5 classifies them as DATA: they are
    /// reported (see [`print_seed_row`]), never asserted zero, and their mass routes into
    /// [`Family::Residual`] above rather than being dropped — which is what keeps G-4's equality
    /// exact if one ever fires.
    fn structural_leaf_mass(&self) -> u64 {
        self.bid.clamp_zero + self.bid.available_agent_failure + self.bid.post_failure
    }

    /// §5.2's correction rate `N / U`, PRINTED only — no comparison anywhere in this suite reads
    /// a float. Reported alongside the bucket, never merged into it.
    fn correction_rate(&self) -> f64 {
        if self.u == 0 {
            0.0
        } else {
            self.n as f64 / self.u as f64
        }
    }
}

/// G-0 (review finding, 2026-08-04): the observer ACTUALLY RAN on this seed.
///
/// Without this the result-producing test passes vacuously. If the obs gate ever stops activating
/// on this substrate — a changed flag, gate, or constructor — every count is zero, G-1..G-4 hold
/// trivially (`0 == 0`), all five seeds abstain below the floor, and the suite prints
/// `MASS_TOO_THIN` as a *result*. The inertness guards would catch it, but a targeted run of just
/// the verdict test — the natural way to collect this measurement — would not execute them. G-6 is
/// therefore asserted inline below as well; G-7 (digest inertness) remains in its own test.
/// Registered post-read in `docs/impl-81-nogold-masks-provisioned.md` §5c.
///
/// This is a REAL guard, not a §4.2 tripwire: it passes on today's substrate and fails the moment
/// the observation stops happening. It can never change a verdict computed from real data; it can
/// only refuse to report one computed from no data.
fn assert_observation_is_live(seed: u64, obs: &SavingAllocationObs) {
    assert!(
        !obs.supply_series.is_empty(),
        "seed {seed}: G-0 — no money-priced spot tick was ever observed; the obs gate did not \
         activate and any verdict below would be computed from an empty domain"
    );
    assert!(
        obs.filled + obs.unfilled() > 0,
        "seed {seed}: G-0 — the opportunity domain is empty (filled=0, unfilled=0); the \
         attribution snapshot never admitted a member, so there is nothing to decompose"
    );
}

/// §4.1 G-1..G-3 and the §4.2 tripwires, on the windowed fold. Any failure here is
/// `INSTRUMENT_INVALID` (§5.3): a run that fails one of these has no economic reading at all, so
/// the suite stops rather than reporting a bucket.
fn assert_leaf_guards(seed: u64, bid: BidOutcomeCounts, no_bid_posted: u64) {
    // G-1, outer partition. Fails if the per-tick fold and the run aggregate disagree — a
    // `NoBidPosted` opportunity recorded on a tick that opened no `supply_series` row would sit
    // in `no_bid_posted` with no leaf, and an `unattributed` one is deliberately held OUT of
    // `outer_total()` so it breaks this equality instead of being absorbed by it.
    assert_eq!(
        bid.outer_total(),
        no_bid_posted,
        "seed {seed}: G-1 — the outer no-quote leaves must sum to no_bid_posted ({bid:?})"
    );
    // G-2, sub-leaf partition. Reservation-conflict REPLACES the ordinary cashless leaf here; it
    // never overlaps it, so a double-count would break this.
    assert_eq!(
        bid.sub_leaf_total(),
        bid.reservation_none,
        "seed {seed}: G-2 — the ReservationNone sub-leaves must sum to ReservationNone ({bid:?})"
    );
    // G-3, the classifier's own residuals: an opportunity the join could not attribute to a leaf,
    // or a leaf the two engine records disagree about.
    assert_eq!(
        (bid.unattributed, bid.unresolved),
        (0, 0),
        "seed {seed}: G-3 — the bid classifier left an unattributed opportunity ({bid:?})"
    );
    // §4.2 TRIPWIRES — NOT a result, and NOT reported as one. These three leaves are structurally
    // unreachable on this substrate per their own documentation (`sim/src/settlement/mod.rs`,
    // `BidOutcomeCounts`): unit wants make a qty-1 bid always cover a shortfall of one, the staple
    // is never the money good on this config, and the defensive exit is arithmetically unreachable
    // and debug-asserted. They are asserted zero ONLY as tripwires against a future substrate
    // change; their passing establishes nothing and appears in no verdict. If one fires, the run
    // is INSTRUMENT_INVALID and the paragraph above is what broke.
    assert_eq!(
        (
            bid.target_not_provisioned,
            bid.money_good_or_zero_qty,
            bid.defensive_exit
        ),
        (0, 0, 0),
        "seed {seed}: §4.2 — a structurally-unreachable leaf fired; the substrate assumption \
         behind this tripwire is what broke ({bid:?})"
    );
}

/// §4.1 G-4 — the eight renormalized families partition `L` exactly. `L` is computed from
/// `unfilled()`'s six top-level counters while the families are drawn from three different
/// accumulators (the per-tick bid fold, the competitive-loss map, and the top-level atoms), so
/// this is checked, not defined. It fails if the `PriorityBasis` bases stop partitioning
/// `competitive_loss_total()` — a new basis variant that none of `allocation_priority()`,
/// `microstructure_loss()` or `post_exit_loss()` claims would leave mass in `L` with no family —
/// or if a leaf ever left the fold without a home.
fn assert_renormalized_partition(row: &SeedRow) {
    let family_sum: u64 = FAMILIES
        .iter()
        .map(|&family| row.family_count(family))
        .sum();
    assert_eq!(
        family_sum, row.l,
        "seed {}: G-4 — the renormalized families must partition L exactly ({row:?})",
        row.seed
    );
}

/// §5.1 — one seed's ballot. Abstentions carry their reason so the printed table stays legible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vote {
    Cast(Family),
    /// `L < MASS_FLOOR`: too little true loss on this seed to ask the question of.
    MassBelowFloor,
    /// Mass adequate, but no family holds a strict majority of `L`.
    NoStrictMajority,
}

/// §5.1. All decision arithmetic is integer: `family * 2 > L` is the strict majority, so an exact
/// 50/50 split elects nobody and at most one family can ever clear it (two would sum to more than
/// `L`, which G-4 forbids).
fn seed_vote(row: &SeedRow) -> Vote {
    if row.l < MASS_FLOOR {
        return Vote::MassBelowFloor;
    }
    match FAMILIES
        .iter()
        .copied()
        .find(|&family| row.family_count(family) * 2 > row.l)
    {
        Some(family) => Vote::Cast(family),
        None => Vote::NoStrictMajority,
    }
}

/// The inverse of [`seed_vote`]: the reported ballot's own condition must hold, and an abstention
/// must be the FIRST abstention condition that applies. Deliberately separate code from the vote,
/// so reordering or mistyping a branch there fires this.
fn assert_vote_determinate(row: &SeedRow, vote: Vote) {
    let seed = row.seed;
    let majorities = FAMILIES
        .iter()
        .copied()
        .filter(|&family| row.family_count(family) * 2 > row.l)
        .count();
    match vote {
        Vote::Cast(family) => assert!(
            row.l >= MASS_FLOOR && row.family_count(family) * 2 > row.l,
            "seed {seed}: {family:?} was reported but its own condition is false ({row:?})"
        ),
        Vote::MassBelowFloor => assert!(
            row.l < MASS_FLOOR,
            "seed {seed}: MassBelowFloor reported with L at or above the floor ({row:?})"
        ),
        Vote::NoStrictMajority => assert!(
            row.l >= MASS_FLOOR && majorities == 0,
            "seed {seed}: NoStrictMajority reported although an earlier condition applies or a \
             family holds one ({row:?})"
        ),
    }
}

/// §5.3 — the corpus verdict. `INSTRUMENT_INVALID` is deliberately NOT a variant here: it is
/// signalled by a §4.1 guard or §4.2 tripwire failing the suite outright, because a run that
/// fails one of those must not produce a bucket at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bucket {
    Dominant(Family),
    MixedNoMajority,
    MassTooThin,
}

impl Bucket {
    fn label(self) -> &'static str {
        match self {
            Bucket::Dominant(family) => family.bucket_label(),
            Bucket::MixedNoMajority => "MIXED_NO_MAJORITY",
            Bucket::MassTooThin => "MASS_TOO_THIN",
        }
    }

    /// §5.3's "what it authorizes" column, carried on the bucket so the printed result arrives
    /// with its pre-registered reading attached and cannot be re-read after the fact.
    fn authorizes(self) -> &'static str {
        match self {
            Bucket::Dominant(family) => family.authorizes(),
            Bucket::MixedNoMajority => "triggers plan §8 part 2 (the source split)",
            Bucket::MassTooThin => {
                "a BOUNDED verdict — this base does not pose the question at measurable volume. \
                 Also triggers plan §8 part 2. Explicitly NOT a licence to re-window or add seeds"
            }
        }
    }
}

fn votes_for(votes: &[Vote], family: Family) -> usize {
    votes.iter().filter(|v| **v == Vote::Cast(family)).count()
}

fn below_floor(votes: &[Vote]) -> usize {
    votes.iter().filter(|v| **v == Vote::MassBelowFloor).count()
}

/// §5.3. `MASS_TOO_THIN` is tested first: it cannot co-occur with a `*_DOMINANT` bucket (with
/// three of five seeds below the floor at most two can vote, so no family can reach
/// `VOTES_TO_WIN`), but `MIXED_NO_MAJORITY` is defined as "mass adequate", so the thin case has
/// to be separated from it before the mixed fallthrough.
fn corpus_bucket(votes: &[Vote]) -> Bucket {
    if below_floor(votes) >= VOTES_TO_WIN {
        return Bucket::MassTooThin;
    }
    match FAMILIES
        .iter()
        .copied()
        .find(|&family| votes_for(votes, family) >= VOTES_TO_WIN)
    {
        Some(family) => Bucket::Dominant(family),
        None => Bucket::MixedNoMajority,
    }
}

/// The inverse of [`corpus_bucket`], again as separate code: a reported family must be the unique
/// one clearing the threshold, `MIXED_NO_MAJORITY` must mean nobody cleared it with adequate mass,
/// and `MASS_TOO_THIN` must mean the floor claimed at least `VOTES_TO_WIN` seeds.
fn assert_bucket_determinate(bucket: Bucket, votes: &[Vote]) {
    let cleared = FAMILIES
        .iter()
        .copied()
        .filter(|&family| votes_for(votes, family) >= VOTES_TO_WIN)
        .count();
    match bucket {
        Bucket::Dominant(family) => assert!(
            below_floor(votes) < VOTES_TO_WIN
                && votes_for(votes, family) >= VOTES_TO_WIN
                && cleared == 1,
            "{family:?} is not the unique family with ≥{VOTES_TO_WIN} votes ({votes:?})"
        ),
        Bucket::MixedNoMajority => assert!(
            below_floor(votes) < VOTES_TO_WIN && cleared == 0,
            "MIXED_NO_MAJORITY was reported although the mass is thin or a family cleared the \
             threshold ({votes:?})"
        ),
        Bucket::MassTooThin => assert!(
            below_floor(votes) >= VOTES_TO_WIN,
            "MASS_TOO_THIN was reported although fewer than {VOTES_TO_WIN} seeds fell below the \
             floor ({votes:?})"
        ),
    }
}

/// §5.4 — reported INDEPENDENTLY of §5.3, and never merged into it. A dominant `N` establishes
/// only that the target was already provisioned at the quote attempt: it does not establish that
/// finite wants caused reproductive failure and it authorizes no want architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Correction {
    /// `N * 2 > U` on ≥3 seeds — §40's correction reproduces on this substrate.
    Reproduces,
    /// `N * 2 <= U` on ≥3 seeds — the already-provisioned mass is not a majority of `unfilled()`.
    ///
    /// **This does NOT test §40's generality, despite impl-80 §5.4's gloss saying so.** §40's
    /// 65-100% is `NoUnprovidedTarget / no_bid_posted` (`saving_loss_microscope.rs:422`), and
    /// `unfilled()` is strictly larger — it also carries ask scarcity and competitive losses. On
    /// §40's own denominator this corpus gives 85.7-100%, so the dominance REPRODUCES here.
    ///
    /// Removing already-provisioned bidders remains mandatory on this base — it is exactly what `N`
    /// does. Never read this variant as licence to stop applying it.
    Absent,
}

impl Correction {
    /// The §5.4 token as the spec registers it, so a log search for the pre-registered name finds
    /// the run that produced it. Every §5.3 bucket already prints under its registered label.
    fn label(self) -> &'static str {
        match self {
            Self::Reproduces => "CORRECTION_REPRODUCES",
            Self::Absent => "CORRECTION_ABSENT",
        }
    }
}

/// With five seeds the two §5.4 conditions are exact complements — `absent = 5 − reproduces`, and
/// one side always reaches three — so this is a total classification of the corpus, not a default
/// branch standing in for an unhandled case.
fn correction_report(rows: &[SeedRow]) -> Correction {
    if rows.iter().filter(|row| row.n * 2 > row.u).count() >= VOTES_TO_WIN {
        Correction::Reproduces
    } else {
        Correction::Absent
    }
}

fn print_seed_row(row: &SeedRow, vote: Vote) {
    let families: Vec<(Family, u64)> = FAMILIES
        .iter()
        .copied()
        .map(|family| (family, row.family_count(family)))
        .collect();
    println!(
        "C3R.n seed={:>2} U={} N={} L={} filled={} correction_rate(N/U)={:.3} vote={vote:?}",
        row.seed,
        row.u,
        row.n,
        row.l,
        row.filled,
        row.correction_rate(),
    );
    println!("C3R.n seed={:>2} families={families:?}", row.seed);
    println!(
        "C3R.n seed={:>2} G-5 structural leaves (reported; routed to Residual): clamp_zero={} \
         available_agent_failure={} post_failure={}",
        row.seed, row.bid.clamp_zero, row.bid.available_agent_failure, row.bid.post_failure
    );
    println!("C3R.n seed={:>2} RAW bid fold={:?}", row.seed, row.bid);
}

/// **The impl-80 measurement.** Runs the pre-registered corpus — the landed C3R.d headline cell
/// with the obs flag ON, seeds `{3, 7, 11, 19, 23}`, 1 600 ticks — folds `SavingSupplyTick.bid`
/// over `supply_series`, renormalizes `L = U − N`, checks §4's guards, votes each seed over the
/// eight §3.3 true-loss families and computes the §5.3 corpus bucket.
///
/// **No bucket, family or count is expected here and none is asserted.** The assertions are §4.1's
/// G-1..G-4 (G-5's leaves are reported and routed, not asserted; G-6 is the oracle test's landed
/// anchor and G-7 the digest test above), §4.2's tripwires, and the vote/bucket inverse pairs —
/// which check that the reported ballot and the reported bucket satisfy their own pre-registered
/// conditions. The bucket is the milestone's RESULT; pinning it would be a check that could not
/// fail.
#[test]
fn renormalized_loss_split_reaches_the_corpus_bucket() {
    assert_manifest_flag_delta();
    print_manifest();

    let mut rows = Vec::new();
    let mut votes = Vec::new();
    for (idx, seed) in SEEDS.into_iter().enumerate() {
        let (headline, settlement) = trace_with_config(seed, Cell::Headline, headline_obs_on());
        let obs = settlement.saving_allocation_obs_report();
        // G-0 runs FIRST: every guard below it is satisfiable by an all-zero observation.
        assert_observation_is_live(seed, obs);
        // G-6 INLINE. The full oracle lives in its own test, but this is the test that EMITS the
        // verdict, and running it by name (which the G-0 note anticipates) executes neither the
        // oracle nor the digest test. An observer regression that still produced non-empty,
        // internally consistent counts would clear G-0..G-4 and print an authoritative bucket from
        // a behaviourally changed run. The landed C3R.d triple is therefore re-asserted here,
        // before any count is read.
        let pinned = &ORACLE[idx];
        assert_eq!(pinned.seed, seed, "ORACLE order must match SEEDS");
        // The FULL four-cell classifier, not just the three headline metrics: the landed verdict
        // depends on the control/reference/mint cells too, and a change in those can preserve all
        // three metrics while changing the verdict. Checking only the metrics would leave the
        // targeted run claiming a G-6 it has not satisfied.
        let reference = trace(seed, Cell::NoMotiveReference);
        let mint_on = trace(seed, Cell::MintOnReference);
        let control = trace(seed, Cell::SufficiencyControl);
        assert_eq!(
            classify(&headline, &control, &reference, &mint_on),
            pinned.verdict,
            "seed {seed}: G-6 — the real classifier's verdict drifted from the landed C3R.d cell; \
             no verdict may be read from this run"
        );
        assert_eq!(
            headline.producer_births, pinned.births,
            "seed {seed}: G-6 — obs ON changed producer_births; the run is not behaviourally inert \
             and no verdict may be read from it"
        );
        assert_eq!(
            headline.attributable_purchases, pinned.attributable,
            "seed {seed}: G-6 — obs ON changed attributable purchases; the run is not \
             behaviourally inert and no verdict may be read from it"
        );
        assert_eq!(
            headline.reached_four, pinned.reached_four,
            "seed {seed}: G-6 — obs ON changed reached_four; the run is not behaviourally inert \
             and no verdict may be read from it"
        );
        let bid = bid_since(obs, WINDOW_FROM_TICK);
        // The leaf guards run BEFORE the row exists: they are what make `L = U − N` well-formed.
        assert_leaf_guards(seed, bid, obs.no_bid_posted);
        let row = SeedRow::measure(seed, obs, bid);
        assert_renormalized_partition(&row);
        let vote = seed_vote(&row);
        assert_vote_determinate(&row, vote);
        print_seed_row(&row, vote);
        rows.push(row);
        votes.push(vote);
    }

    let bucket = corpus_bucket(&votes);
    assert_bucket_determinate(bucket, &votes);
    let correction = correction_report(&rows);
    let tally: Vec<(Family, usize)> = FAMILIES
        .iter()
        .copied()
        .map(|family| (family, votes_for(&votes, family)))
        .collect();
    let ballots: Vec<(u64, Vote)> = SEEDS.iter().copied().zip(votes.iter().copied()).collect();
    println!(
        "C3R.n BUCKET={} (≥{VOTES_TO_WIN} of {} seeds, MASS_FLOOR={MASS_FLOOR}) — {}",
        bucket.label(),
        SEEDS.len(),
        bucket.authorizes()
    );
    println!(
        "C3R.n tally={tally:?} ballots={ballots:?} below_floor={}",
        below_floor(&votes)
    );
    // The bucket's registered authorization above is PRE-REGISTERED text and is not edited here.
    // A later finding qualifies it, and the canonical output must say so or a reader of the run
    // log gets the opposite instruction from `docs/plan-realism-scoreboard.md` §8.
    println!(
        "C3R.n HOLD: the authorization printed above is the PRE-REGISTERED consequence and stands \
         as registered, but it is QUALIFIED by impl-81 \
         (docs/impl-81-nogold-masks-provisioned.md): `econ/src/agent.rs:488` returns NoGold before \
         the already-provisioned check at :493, so N here is a LOWER bound and the destitution \
         leaves are contaminated. Part 2 is authorized ONLY if impl-81 §5a returns \
         C3RN_BUCKET_CONFIRMED — the hold is conditional, not merely temporal."
    );
    println!(
        "C3R.n §5.4 {} — reported INDEPENDENTLY of the bucket. The caveat stands \
         either way: a dominant N would establish only 'target already provisioned at the quote \
         attempt'. It would NOT establish that finite wants caused reproductive failure, and it \
         authorizes no want architecture.",
        correction.label()
    );
    println!(
        "C3R.n NOTE: this measurement selects no mechanism. §7's stop rule applies — one \
         pre-registered corpus run, then stop at the named bucket."
    );
}
