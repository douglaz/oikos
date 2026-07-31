# impl-78 — C3R.m: the bid-outcome diagnostic (what is actually inside `no_bid_posted`?)

Status (spec): **v2.1 — dual review + dual confirm pass folded. BUILD-READY.**

An **instrument milestone**. It answers no economic question and selects no mechanism. It builds the
bid-side mirror of the landed ask-outcome diagnostic, and reports what the undifferentiated
`no_bid_posted` bucket actually contains.

---

## −0. Dual-review fold (AUTHORITATIVE — supersedes v1 where they conflict)

Both reviews returned **NEEDS-REVISION**. v1 contained **two** defects of the config-time-determined
class, and its central premise — that the output would select the next mechanism — was rejected by
both reviewers as an unlicensed interpretive leap. The corrections below are authoritative.

### −0.1 `ClampZero` is a pre-run zero — v1's state 2 was dead at config time

Both reviewers proved it independently, by the same chain:

`available_agent` sets `gold = source.gold − reserved_gold_all(id)` (`society.rs:3698-3728`), so the
reservation is evaluated on a **reserve-stripped** clone. Any returned reservation satisfies
`price ≤ that gold` (`agent.rs:440-444`), and `shade_bid = min(expected + step, reservation)` with
`step ≥ 1` at every construction site — so the shaded limit is ≥ 1 whenever a reservation exists. The
two clamps at `society.rs:3326-3327` are then arithmetic no-ops: `agent.gold` *is* the available gold,
and the non-m3 branch of `free_spot_tender_after_all_reserves_for_quote` (`society.rs:7027-7031`)
computes the same quantity. `m3_enabled` requires `ScenarioKind::MarketM3` (`society.rs:631`); this
lab runs the emergent `step_v2` path. The project override targets recipe inputs, never the staple.

**Therefore `NoQuoteReason::ClampZero` cannot fire for a staple saving bid.**

**And the damaging half:** real portfolio conflict — a producer whose gold is committed to its own
recipe-input bid — surfaces as `ReservationNone` via `self.gold == Gold::ZERO` on the *stripped*
clone (`agent.rs:429`). v1's state 1a would have read it as **destitution** and selected an income
channel. A producer that cannot bid *because it is buying flour* is not poor.

### −0.2 C-2 was a tautology, and did not license its conclusion anyway

Transfer eligibility requires `has_unprovided_now_bread_want(member, bread) == true`
(`phases.rs:2993-2999`); the saving snapshot requires **the same function** `== false`
(`mod.rs:9633-9649`). v1's "count members simultaneously in both sets" is a predicate intersected
with its own negation — **empty by Boolean identity**, on any code matching the spec, independent of
seed, config, or economics. v1 wrote the expectation as "identically 0, *by construction*" without
noticing that "by construction" is exactly what makes it unfalsifiable.

The conclusion was unlicensed regardless: **gold persists across ticks.** A member funded at tick `t`
carries earned gold into later ticks where it *is* a snapshot member, and the code explicitly records
funded recipients who do not fill immediately (`mod.rs:10063-10098`). Same-tick disjointness cannot
establish "structurally incapable of funding."

**C-2 is demoted to a static, already-proven same-tick fact** (§2.5). It is not measured at runtime.
The terminal question concerns a *conserved fund across re-entry* (`docs/c3r-keystone.md:208-218`) and any
test of it must be **longitudinal** — named here as future work, not run here.

### −0.3 Sim-side Tier 2 was unbuildable *correctly*, and the fix has an exact precedent

v1's advisory Tier 2 would have re-evaluated the sub-causes from a sim-side pre-market snapshot. But
sim can only sample before `society.step()` (`mod.rs:7482-7508`), and econ then **consumes current
wants** inside its per-agent loop (`society.rs:983-1001`, the consume at `:995`) *before* constructing
the reserve-stripped clone and taking the reservation. Pre-step stock can therefore label
"target already provided" for a member whose target consumption makes it unprovided before the bid.
The exact helpers are private (`agent.rs:472-482`, `agent.rs:1083-1097`). That is not an advisory
approximation; it is a systematically wrong tag.

**v1's 1c predicate was also simply wrong:** protected money causes `None` only when it *exhausts*
available gold — not merely when some money is allocated before the target (`agent.rs:439-443`).

**The fix, and it is well-precedented in the same file.** The ask side already solved exactly this in
C3R.j: `reservation_ask_for_money` is *"a thin projection of `reservation_ask_outcome`"*, whose own
doc states the design rationale — *"Keeping the rule in ONE body means the diagnostic can never drift
from the price the market actually reads"* (`agent.rs:489-505`). That refactor was behaviour-identical
and **moved no golden**. This milestone builds the **bid-side mirror**.

### −0.4 The deliverable is re-scoped: a diagnosis, not a mechanism selection

Both reviewers rejected v1's state→mechanism table as unlicensed:

- 1a proves **cashlessness at an attempt**, not a missing income source — and available-zero may mean
  reservations rather than poverty (§−0.1).
- 1b licenses **record correction**, but not "restate on a mint-free substrate": removing the mint was
  already rejected as a config-determined null because it changes the wall itself
  (`impl-lever-saving-composition.md:103-110`).
- 1c does **not** indicate E1. Protecting more money *reduces* buyer spending capacity, whereas the
  landed E1-shaped correction acts on the **seller** side (`agent.rs:553-577`) — and the prior
  milestone already measured buyers as willing (`report…:2185-2192`).
- `AvailableAgentFailure` / `PostFailure` must not be relabelled "microstructure" — that term already
  means arrival-order competitive loss (`mod.rs:4824-4835`).

**No row of this milestone's output authorises a mechanism milestone.** The output is a diagnosis
name; choosing a successor from it is a separate, argued decision.

### −0.5 Other folded corrections

| # | Correction |
|---|---|
| 1 | **Dominance rule was neither exclusive nor total.** `≥50%` admits a 50/50 tie (two winners, contradicting "exactly one"); `mass == 0` makes percentages undefined and naive cross-multiplication passes every empty bucket. Replaced by strict `>50%` with positive-mass voting and abstentions (§2.4). |
| 2 | **The global `SPLIT-AMBIGUOUS` veto was both unfireable and misplaced.** Tier 2 subdivided exactly the Tier-1 `ReservationNone` set, so the totals agreed by construction — a load-bearing tripwire that could never trip. With the authoritative diagnostic there is no tier disagreement to detect; ambiguity now invalidates only the affected seed's vote, never an authoritative result. |
| 3 | **G-4 was the wrong validity test.** A zero denominator does not prove the leg is mis-aimed — it may mean there were no post-`W` saving opportunities. Replaced by per-seed equality with the independent recount (`saving_allocation_obs.rs:278-312`); zero-denominator seeds **abstain**. The "do not shop for a third leg" rule is retained. |
| 4 | **C-1 was half-dead and mis-cited.** The mint applies only to producer/latent subjects **below** target (not "at or below", `phases.rs:974-1053`), and `reached_four` already scans only producer households (`mod.rs:10014-10038`) — so v1's non-producer bucket is identically zero. The child target is at `mod.rs:3622-3651`; v1's `scenarios.rs:852` citation is from an unrelated scenario. Replaced by the exact same-tick `<4 → 4` producer top-up crossing, intersected with target-provided observations. |
| 5 | **Size budget was not credible.** impl-77's wall finder, runner, and arm functions are private inside a 1,270-line integration test and cannot be shared across test binaries. Budget raised and the cell set scoped (§6). |

### −0.6 Confirm-pass fold (v2.1 — AUTHORITATIVE)

Both confirm passes returned **NEEDS-REVISION** and agreed the **econ escalation is not the blocker**:
the bid path is *simpler* than the ask it mirrors (pure `&self`, owned locals, one stock clone, no
lever threading, no field decomposition), every caller consumes only the `Option`, and no borrow or
lifetime obstacle exists. The M-series byte-identity bar is credible and the milestone stays whole.
The blockers were in representation, classification, and voting.

| # | Correction |
|---|---|
| 1 | **The enum was not exhaustive.** The first guard has **three** disjuncts — `good == money_good \|\| qty == 0 \|\| self.gold == Gold::ZERO` (`agent.rs:429`) — collapsing to one exit. Folding the two structural disjuncts into `NoGold` would corrupt the destitution signal this milestone exists to measure. Both `checked_sub(...)?` exits (`agent.rs:439`, `:444`) are additional defensive `None`s with no arm. Enum is now `Price` / `MoneyGoodOrZeroQty` / `NoGold` / `NoUnprovidedTarget` / `MoneyExhausts` / `TargetNotProvisioned` / `DefensiveExit`, mirroring `AskOutcome`'s own `MoneyGoodOrNonHolder` + `DefensiveExit` (`agent.rs:131-132`, `:159-163`). |
| 2 | **`PreservationFailed` was misnamed and is config-zero here.** The final `else` (`agent.rs:447-453`) has two conjuncts; the preservation half is invariant-defensive (added stock is monotone, `protected_money` reconstructs the pre-target allocation), so the only reachable cause is `after.provided[target] == false` — the bid qty not covering the target shortfall. Renamed **`TargetNotProvisioned`**. And it is **identically zero on this substrate**: `ensure_bid` requests one unit (`society.rs:3312`) and both generated and injected saving wants are **unit** wants (`life/src/scale.rs:375-380`, `mod.rs:16137-16141`), so a qty-1 bid always covers a shortfall of 1. It therefore gets a **zero guard, not a voting bucket** — which also removes v2's hazard of the vote electing a bucket §2.5 could not name. |
| 3 | **The trace carrier contradicted the file lock.** Widening `QuoteOutcome::NoQuote` breaks fixtures in `sim/src/settlement/tests.rs:45/514/856`, and any new `SavingAllocationObs` field breaks the exhaustive destructure in `sim/src/settlement/digest.rs:2361-2387` — both outside the permitted list. Replaced by a **side record on `Society`**, the exact `allocation_intent: BTreeMap<u64, TracedWant>` precedent (`society.rs:568`, populated `:3551`, pub accessor `:5083`), keyed per (tick, agent, good) under the existing recording guard. This also handles the case v2 got wrong: `AvailableAgentFailure` fires **before** a bid outcome exists (`society.rs:3281-3288`), so a payload inside the enum would have to be optional — a side map is naturally absent there. **Zero enum-shape change, zero locked-file edits.** Sim counters live in a **new standalone struct** in `mod.rs`, never a `SavingAllocationObs` field. |
| 4 | **`ensure_bid` must call `reservation_bid_outcome` once and match on it** — calling both the outcome fn and the projection would duplicate the provisioning computation and the stock clone (`agent.rs:433-445`) on the hot path. |
| 5 | **G-3 compared two different partition levels.** Only `ReservationNone` is subdivided by `BidOutcome`; `ClampZero` / `AvailableAgentFailure` / `PostFailure` are peer *outer* leaves, so the `BidOutcome` buckets cannot sum to all of `no_bid_posted`. Replaced by two equalities (§3). Attempt cardinality is sound: one `ensure_bid` per agent/good per pass with deduplicated market goods (`society.rs:1070-1077`, `:7902-7913`). |
| 6 | **Voting was not total** — the categories were undefined. `AvailableAgentFailure` and `PostFailure` are separate leaves but one diagnosis, so a 30/30 split either is or is not a 60% majority depending on when aggregation happens. Categories are now aggregated into §2.5 **diagnosis families before voting**, and "informative" is defined. |
| 7 | **C-1 moved to future work.** Its exact `<4 → 4` crossing needs new same-tick observation beyond the existing reach tracker (`mod.rs:10014-10048`) and contributes nothing to the bid diagnosis. Cut to keep the milestone one question wide. |
| 8 | Citation fix: §−0.3's consume-before-quote ordering cites `society.rs:995`, which is the `step_m1` loop. The lab runs `step_v2`, where the same ordering holds via `run_direct_pass_for_money` (`society.rs:1066`). The conclusion stands. |

Both passes independently confirmed the §1.2 discriminator is **valid**: `reserved_gold ≤ source.gold`
(`society.rs:3698-3715`), so positive source gold with zero available gold proves the holding was
fully reserved, and a raw-destitute agent (`source_gold == 0`) can never match. Note it identifies
reservation exhaustion *generally* — the reserve total spans spot, loan, labor, and project
commitments (`society.rs:6942-6948`) — so the broad name `RESERVATION-CONFLICT` is the correct one.

---

## 1. What is built

### 1.1 `reservation_bid_outcome` — the bid-side mirror (the core of this milestone)

In `econ/src/agent.rs`, mirroring the landed ask-side pattern exactly:

```rust
pub enum BidOutcome {
    Price(Gold),
    MoneyGoodOrZeroQty,      // good == money_good || qty == 0   — the guard's STRUCTURAL disjuncts
    NoGold,                  // self.gold == Gold::ZERO          — the DESTITUTION disjunct
    NoUnprovidedTarget,      // no unprovided Now/Next want for `good`   (agent.rs:434 / :472)
    MoneyExhausts,           // protected money exhausts gold → price == 0 (agent.rs:439-443)
    TargetNotProvisioned,    // the bid qty does not cover the target shortfall (agent.rs:447-449)
    DefensiveExit,           // the two unreachable `checked_sub`s + preservation-only failure
}
```

The three disjuncts of the `agent.rs:429` guard are **split**, not merged: `NoGold` must carry the
destitution signal alone (§−0.6 #1). `reservation_bid_for_money` becomes a thin `Some/None`
projection over this, exactly as `reservation_ask_for_money` is over `reservation_ask_outcome` — so
**the diagnostic can never drift from the price the market actually reads.**

`ensure_bid` calls `reservation_bid_outcome` **once** and matches on the result; it must not call
both the outcome fn and the projection (§−0.6 #4).

**Delivery is a side record, not an enum change.** `QuoteOutcome`, `NoQuoteReason`, and
`AllocationRecord` keep their exact shapes. The `BidOutcome` and the §1.2 conflict flag are recorded
in a per-(tick, agent, good) map on `Society`, following the landed `allocation_intent` /
`TracedWant` precedent (`society.rs:568`, `:3551`, `:5083`), under the existing
`allocation_trace_recording()` guard. Entries are naturally absent where no bid outcome exists —
notably `AvailableAgentFailure`, which fires before the reservation (§−0.6 #3).

**This is a behaviour-preserving refactor, not a behaviour change.** Its acceptance bar is the ask
precedent's: byte-identical behaviour, **every golden byte-identical including the M-series**.

### 1.2 The reservation-conflict discriminator

`NoGold` on the reserve-stripped clone conflates destitution with portfolio conflict (§−0.1). The
econ diagnostic therefore also records, at the same seam, whether `source_gold > 0 && available_gold
== 0` — the authoritative **`RESERVATION-CONFLICT`** signature. This is available inside econ where
both quantities exist; it is not reconstructible in sim.

### 1.3 The reported buckets

Tier-1 `NoQuoteReason` remains as the outer partition (`ReservationNone` / `ClampZero` /
`AvailableAgentFailure` / `PostFailure`), with `ReservationNone` now split authoritatively by
`BidOutcome` plus the §1.2 discriminator.

**`ClampZero` is demoted to an anomaly bucket** with guard **G-7: `ClampZero ≡ 0`** — a non-zero
count means the substrate is not the one this analysis pinned, and is a suite failure.

### 1.4 The amended validity leg (V-2)

impl-77's V-2 leg 2 read `birth_stock_eligible_opportunities`, incremented only in
`inject_birth_stock` (`demography.rs:1360`) whose gate requires `!birth_stock_saving`
(`gates.rs:82-86`) — identically zero in a Motive cell **at config time**, decidable ex ante with no
measured value. Replaced by the motive-side denominator `filled + unfilled`, validated per seed
against the independent recount (§−0.5 #3).

**Amendment discipline (non-negotiable):** impl-77's `GRID-INVALID` remains its published result; its
post-hoc `PARTIAL_LIFT` is never adopted; `sim/tests/lever_saving_composition.rs` is not modified;
this milestone runs on **fresh seeds** (§2.3).

> **Note (post-landing):** impl-77's suite is **archived off master** at the annotated tag
> `archive/c3rl-grid-invalid` (commit `8553726`) — a known-invalid experiment is not kept as a
> regression suite. Every reference to `sim/tests/lever_saving_composition.rs` in this document is to
> that archived artifact, not to a file in the working tree.

---

## 2. Measurement and reporting

### 2.1 Cells

Per seed: **(Off, Off)** for the wall `W`, **(On, On)** as the microscope cell, plus its **obs-OFF
inertness twin** (the impl-77 twin pattern, `lever_saving_composition.rs:815-828`). The full 2×2 is
*not* re-run — this milestone measures a decomposition, not a grid.

### 2.2 Substrate

Unchanged from impl-77 §2.1: `frontier_mortal_producers_earned()` + `producer_subsistence = 4` +
`stale_input_price_fix = true`. Horizon, floor, and the `W` rule are unchanged.

### 2.3 Seeds — frozen before any run

The existing `[3, 7, 11, 19, 23]` is **diagnostic only**. The fresh cohort, by a rule fixed here
before any run is examined — *the next five primes above 23* — is `[29, 31, 37, 41, 43]`.

### 2.4 The voting rule

Counts are **aggregated into the §2.5 diagnosis families FIRST**, then voted — never voted per raw
leaf (§−0.6 #6). The families partition `no_bid_posted`:

```
RECORD-CORRECTION     = NoUnprovidedTarget
CASHLESS-AT-ATTEMPT   = NoGold  AND NOT reservation-conflict
RESERVATION-CONFLICT  = NoGold  AND     reservation-conflict      (§1.2)
PROTECTED-BALANCE     = MoneyExhausts
POSTING-PATH-FAILURE  = AvailableAgentFailure + PostFailure       (one family, two leaves)
```

Let `mass` = post-`W` `no_bid_posted` in the (On, On) cell.

- A seed **votes** only if `mass > 0` **and** exactly one *family* holds **strictly more than 50%**
  of `mass`. Zero-mass seeds, ties, and seeds whose V-2 denominator is zero **abstain**.
- A seed is **informative** iff it casts a vote.
- A family **wins** with **≥ 3 votes**; otherwise `INDETERMINATE`.
- There is **no global ambiguity veto**; ambiguity invalidates only the affected seed's vote.

`ClampZero`, `TargetNotProvisioned`, `MoneyGoodOrZeroQty`, and `DefensiveExit` are **not voting
families** — they are anomaly buckets guarded at zero (§3). A non-zero count is a suite failure, not
a diagnosis.

### 2.5 Reported diagnoses (names, not mechanisms)

`RECORD-CORRECTION` (`NoUnprovidedTarget` wins) · `CASHLESS-AT-ATTEMPT` (`NoGold` without
reservation conflict) · `RESERVATION-CONFLICT` (§1.2 signature wins) · `PROTECTED-BALANCE`
(`MoneyExhausts` wins) · `POSTING-PATH-FAILURE` (`AvailableAgentFailure`/`PostFailure` wins) ·
`INDETERMINATE`.

**No diagnosis authorises a mechanism milestone** (§−0.4). `RECORD-CORRECTION` obliges only one
thing: a correction note against C3R.d's published "the saving bid loses" headline, since that
result would then be substantially a count of bidders whose **target was already provisioned**. *(This spec's original phrasing, "satisfied savers", is RETRACTED: the 4 == 4 mint/target coincidence means an at-target member may be a saver OR a producer held at the subsistence line. Report §40 permits only "target already provisioned".)*

### 2.6 C-1 and C-2 are both OUT of this milestone

- **C-1 → future work** (§−0.6 #7). The exact `<4 → 4` producer top-up crossing needs new same-tick
  observation beyond the existing reach tracker (`mod.rs:10014-10048`) and contributes nothing to the
  bid diagnosis. The 4 == 4 coincidence is still **disclosed in the output header** as a caveat on
  any `reached_four` reading, but is not measured here.
- **C-2 → a static, already-proven same-tick fact** (§−0.2), recorded in this doc, with no runtime
  counter. The longitudinal version — earned-transfer-originated gold held by snapshot members on
  *later* ticks, via the existing `EarnedGoldLot` provenance — is named as future work and **not run
  here**.

This milestone is one question wide: **what is inside `no_bid_posted`?**

---

## 3. Guards

**G-1** conservation every econ tick · **G-2** `birth_stock_saving_active` true in the (On, On) cell
and false in (Off, Off) · **G-4** per-seed V-2 denominator equals the independent recount · **G-5**
`hunger_critical = need_max + 1` asserted · **G-6** obs-OFF twin byte-identical (impl-77 pattern).

**G-3 — two equalities at their own partition levels** (§−0.6 #5), since only `ReservationNone` is
subdivided:

1. the outer no-quote leaves (`ReservationNone` + `ClampZero` + `AvailableAgentFailure` +
   `PostFailure`) sum exactly to `no_bid_posted`;
2. the `ReservationNone` sub-leaves sum exactly to `ReservationNone`, with **reservation-conflict
   replacing — not overlapping —** the ordinary `NoGold` leaf.

A residual at either level is a suite failure, never silently absorbed.

**G-7 — anomaly buckets are identically zero on this substrate**: `ClampZero` (§−0.1),
`TargetNotProvisioned` (§−0.6 #2), `MoneyGoodOrZeroQty`, and `DefensiveExit`. Non-zero means the
substrate is not the one this analysis pinned → suite failure, **not** a reclassification.

**G-8 (the refactor's own bar)** — every existing golden byte-identical, **including the M-series
conformance goldens**, and the full suite green. **Reach G-8 before adding any measurement**: land
the projection, prove byte-identity, and only then build the side record and the counters.

## 4. Determinism and goldens

The refactor is behaviour-preserving by construction — a total enum plus a `Some/None` projection over
the *same* rule body, exactly as the landed ask-side version. That version moved **no** golden, and
this one must not either. The new telemetry is runtime-only and never serialized.

**If any golden moves, the refactor is not behaviour-preserving: revert and report.** Do not
regenerate a golden.

## 5. File lock (HARD)

**Create:** `sim/tests/saving_loss_microscope.rs`

**May modify — behaviour-preserving diagnostic projection and its trace carry ONLY:**
`econ/src/agent.rs`, `econ/src/society.rs`, `sim/src/settlement/mod.rs`

**Must NOT modify:** anything under `life/`, `world/`; `sim/tests/lever_saving_composition.rs`
(**the published impl-77 record**); anything under `sim/tests/goldens/` or `econ/tests/goldens/`;
`sim/src/settlement/scenarios.rs`; `sim/src/settlement/gates.rs`;
**`sim/src/settlement/tests.rs`** and **`sim/src/settlement/digest.rs`**; any default value.

The last two are load-bearing and are the reason the trace payload is a side record (§−0.6 #3):
`tests.rs:45/514/856` construct `QuoteOutcome::NoQuote` as a one-field tuple variant, and
`digest.rs:2361-2387` destructures `SavingAllocationObs` **exhaustively with no `..` rest pattern**.
Changing either enum shape or adding an obs field breaks a locked file. **If the design seems to
require it, the design is wrong — stop and report.**

**The engine may gain a diagnostic. It may not gain a behaviour.** If a bucket cannot be produced
without changing what the market does, **stop and report** — that is a mechanism milestone, not this
one. No gate weakening, no transfer-rule extension, no mint retuning inside an audit.

## 6. Size budget

`econ/` diagnostic ≤ 250 lines · `sim/` observation ≤ 200 lines · new test ≤ 800 lines. Zero new
config fields, zero behaviour change, zero moved goldens.

## 7. Acceptance criteria

1. `reservation_bid_for_money` is a thin projection of `reservation_bid_outcome`; behaviour
   byte-identical; **every golden byte-identical including the M-series** (G-8), demonstrated
   **before** any measurement is added.
2. Both G-3 equalities hold at their own partition levels; all four anomaly buckets are zero (G-7).
3. The §2.4 voting rule is applied over diagnosis **families** and prints exactly one diagnosis or
   `INDETERMINATE`.
4. No enum shape changed; `tests.rs` and `digest.rs` untouched; the trace payload is a side record.
5. `cargo test` green, `cargo clippy -D warnings` clean, `cargo fmt --check` clean.
6. impl-77's published `GRID-INVALID` untouched; its post-hoc label adopted nowhere.
7. The output header discloses the 4 == 4 coincidence as a caveat on any `reached_four` reading.
