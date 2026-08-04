# impl-80 / C3R.n — the loss-renormalized saving split on the producer-food-mint-free base

> **Naming note (2026-08-04):** this heading originally read "on the mint-free base", the exact
> shorthand §2 of this document forbids. Corrected to match §2. **No registered content — no
> outcome, condition, constant, guard or procedure — is altered by this edit.**

**Status:** pre-registration. Written before any run. Nothing below may be revised after first
read of the data; every revision is a new spec.

**Type:** observation-only diagnostic. **No engine change. No new flag. No lever.** Test-side only.

---

## 1. The question, and why it is the next thing

Report `§40` (C3R.m) proved the saving-loss instrument had a **validity defect**: it counted agents
whose staple want was already provisioned as *losers of an allocation contest*. It corrected the
family shares as stated and then said, precisely:

> **The loss-renormalized split on C3R.d's own substrate is OPEN** — never measured.

That is the measurement this spec performs. It is the plan's §8 first move
(`docs/plan-realism-scoreboard.md`), and it is cheap because the corrected decomposition is
**already being collected on the correct substrate** — `SavingSupplyTick.bid`
(`sim/src/settlement/mod.rs:4708`) is populated on every money-priced spot tick whenever the obs
gate is active, including on `frontier_mortal_producers_saving()`.

**What is missing is a reader, and what exists is wrong.** `print_diagnosis`
(`sim/tests/saving_allocation_obs.rs:319`) still divides by the raw `unfilled()` denominator and
reports `offer_scarcity` / `allocation_priority` / `microstructure_loss` — the five-family
classification §40 retracted. It never reads `BidOutcomeCounts`. The corrected reader exists only
in `sim/tests/saving_loss_microscope.rs`, bound to a **different substrate**: its `base_config()`
(line 61) restores the mint (`producer_subsistence = 4`) and sets `stale_input_price_fix = true`.
Per `plan-realism-scoreboard.md` §5.1, its output may not be transferred here.

So master currently collects the corrected data on the right substrate and prints the retracted
verdict from it. This spec closes that.

### What this measurement decides

Two mutually exclusive milestone-scale builds are waiting on it:

- a **non-satiating want architecture** (justified if demand terminates), or
- a **buyer-income / circulation lever** (justified if agents are simply broke).

The satiation evidence in the record comes from the mint-restored C3R.m base and the C1 family —
*other substrates*, which §5.1 forbids transferring. On this base producers hold zero subsistence
and zero hearth provision, and §40 states destitution here is **unmeasured, not disproven**. A
days-cheap discriminator in front of two milestone builds is the correct order.

**This spec selects no mechanism.** It reports which family dominates and which build that
authorizes. Selecting one is a separate pre-registered spec.

---

## 2. Substrate, cells, and run identity

**Substrate.** `SettlementConfig::frontier_mortal_producers_saving()`
(`sim/src/settlement/scenarios.rs:508`), obs flag ON. Accurately named
**producer-food-mint-free**: `producer_subsistence` and producer-household `food_provision` are
both zero, and the surrounding population is unchanged. It is *not* globally mint-free and must
not be described as such.

> **⚠ ATTRIBUTION CORRECTED 2026-08-04.** This paragraph originally said the substrate zeroes
> those two fields *over* `frontier_mortal_producers_earned()`, implying `earned()` still carries
> the producer food mint. It does not: the zeroing is inside `earned()` itself
> (`scenarios.rs:441` and `:450`), and `frontier_mortal_producers_saving()` (`:508`) adds only
> `birth_stock_saving` + `Motive` on top. The resulting config — the registered substrate — is
> unchanged; only the attribution is corrected.

**Cells.** Exactly the landed C3R.d identity — seeds `{3, 7, 11, 19, 23}`, `RUN_TICKS = 1_600`,
the existing four-cell classifier. Headline additionally run obs-OFF for the inertness twin.

**Explicitly NOT applied:** `stale_input_price_fix`, `producer_subsistence = 4`,
`satiated_surplus_ask`, any added seed, any horizon change. Each is a different, undeclared
contrast.

**Run manifest (the §5.1 identity slice, minimal form).** The suite emits one stable
single-line record per run, before any verdict:

```
C3RN-MANIFEST detector=1 substrate=frontier_mortal_producers_saving
  flag_delta=[saving_allocation_obs=true] seeds=[3,7,11,19,23] horizon=1600
  gate=chain_runtime_saving_allocation_obs_active
```

`DETECTOR_VERSION` is a const in the suite, bumped by any change to the classification or
renormalization arithmetic below. The **commit** is supplied by the landing commit, not fabricated
by the test. This is deliberately the light identity form — constructor + explicit flag-delta +
seeds + horizon + detector version — **not** a sealed substrate id with a canonical config hash.
Minting those is a real build the plan under-scopes; this record carries the same information in a
form the board can adopt as its first row, and is the cheapest thing that stops this becoming
another unidentified legacy result.

---

## 3. What is measured

### 3.1 The exact denominator

`SavingAllocationObs::unfilled()` (`mod.rs:5129`) is a six-way partition:

```
U = unfilled() = no_bid_posted
               + self_ask_only
               + no_executable_ask_in_window
               + all_asks_above_limit
               + competitive_loss_total()
               + execution_residual
```

`no_bid_posted` is decomposed per tick by `BidOutcomeCounts` (`mod.rs:4721`), folded over
`supply_series` with the existing `merged()` (`mod.rs:4768`).

### 3.2 The renormalization

```
N = Σ_ticks bid.no_unprovided_target      // NOT a loss: the want was already provisioned
L = U − N                                  // the true-loss denominator §40 left open
```

### 3.3 The true-loss families over `L`

| Family | Source |
|---|---|
| `Destitution` | `Σ bid.cashless_at_attempt` |
| `ReservationConflict` | `Σ bid.reservation_conflict` |
| `ProtectedBalance` | `Σ bid.money_exhausts` |
| `SelfAskOnly` | `self_ask_only` |
| `OfferScarcity` | `no_executable_ask_in_window + all_asks_above_limit` (= `offer_scarcity()`) |
| `AllocationPriority` | `allocation_priority()` |
| `Microstructure` | `microstructure_loss()` |
| `Residual` | `execution_residual + post_exit_loss()` |

`SelfAskOnly` is kept **separate** from `OfferScarcity`: `offer_scarcity()` (`mod.rs:5173`)
deliberately excludes it, and merging them would silently widen a family.

`ProtectedBalance` is classified **buyer-side**, per §40's caution that `money_exhausts` is not
evidence for the seller-side proposal.

---

## 4. Guards — and which of them can actually fail

This section is written this way on purpose. Several plausible-looking guards on this substrate
have outcomes fixed before any run, and stating one as if it were evidence has been this project's
most repeated error.

### 4.1 Real guards (can fail; failure ⇒ `INSTRUMENT_INVALID`)

- **G-1, outer partition.** `Σ bid.outer_total() == no_bid_posted`.
- **G-2, sub-leaf partition.** `Σ bid.sub_leaf_total() == Σ bid.reservation_none`.
- **G-3, classifier residuals are empty.** `Σ bid.unattributed == 0` and `Σ bid.unresolved == 0`.
  Both are deliberately excluded from the `*_total()` sums so they break G-1/G-2 rather than being
  absorbed — reachable, and a real inconsistency detector.
- **G-4, the renormalized families partition `L` exactly.** With the anomaly leaves at zero the
  eight families above must sum to `L` — an independent equality, not a definition, because `L`
  is computed from `unfilled()` while the families come from three different accumulators.
- **G-5, structural leaves.** `Σ bid.clamp_zero`, `Σ bid.available_agent_failure`,
  `Σ bid.post_failure` are **reported**, and non-zero mass routes to `Residual` rather than being
  dropped. These are reachable; they are data, not tripwires.
- **G-6, behavioral inertness.** The obs-ON run reproduces every landed C3R.d
  `(verdict, births, attributable, reached_four)` triple in `ORACLE`
  (`saving_allocation_obs.rs:36`). This is the anchor that the reader changed nothing.
- **G-7, digest inertness, widened.** Obs-ON differs from obs-OFF by exactly the two-byte `[32,1]`
  tag emission, checked across **all five seeds at ticks {0, 200, 800, 1600}**. The existing check
  (`saving_allocation_obs.rs:97`) covers seed 3 at ticks {0, 200} only; widening it is part of this
  spec because the reader is new.

### 4.2 Tripwires (CANNOT fail on this substrate — not evidence of anything)

`bid.target_not_provisioned`, `bid.money_good_or_zero_qty`, and `bid.defensive_exit` are
**structurally unreachable here**, per their own documentation at `mod.rs:4749-4757` (which labels them "G-7 anomaly bucket" —
that is the **archived microscope spec's** numbering, `docs/archive/impl-saving-loss-microscope.md`
§G-7, and collides with *this* spec's G-7, the digest-inertness guard. Same token, two guards, in
two documents this section routes between; the leaves are unnumbered tripwires here, and
`clamp_zero` is deliberately G-5 data rather than a fourth tripwire): unit wants
make a qty-1 bid always cover a shortfall of one; the staple is never the money good on this
config; the defensive exit is arithmetically unreachable and debug-asserted.

They are asserted zero **as tripwires against a future substrate change**. Their passing is not a
result, must not be reported as one, and must not appear in the verdict. If any becomes non-zero,
the run is `INSTRUMENT_INVALID` and the assumption in this paragraph is what broke.

---

## 5. Verdict arithmetic and pre-registered outcomes

### 5.1 Per seed

A seed **votes** only if `L >= MASS_FLOOR`, with `MASS_FLOOR = 20` pinned here, before any read.
A voting seed selects a family iff `family * 2 > L` (strict majority). Otherwise it abstains, with
its reason recorded.

### 5.2 Corpus verdict

Requires **≥ 3 of 5** seeds voting for the same family. Reported alongside, never merged into it:
the **correction rate** `N / U` per seed.

### 5.3 The buckets — every one declared now

| Bucket | Condition | What it authorizes |
|---|---|---|
| `DESTITUTION_DOMINANT` | `Destitution` wins ≥3 | The wall is **income**. Next mechanism is the buyer-income / circulation lever. **The want architecture is not rung 4/5b's next build.** |
| `RESERVATION_CONFLICT_DOMINANT` | wins ≥3 | Own-portfolio commitment is the wall — a reservation-lifetime study, not a demand mechanism. |
| `PROTECTED_BALANCE_DOMINANT` | wins ≥3 | Higher-ranked wants absorb the balance — the closest thing to a *want-structure* result, but buyer-side and still not the seller-side proposal. |
| `OFFER_SCARCITY_DOMINANT` / `SELF_ASK_ONLY_DOMINANT` | wins ≥3 | Seller side. Buyer-side wants are the **wrong** next mechanism. |
| `ALLOCATION_PRIORITY_DOMINANT` | wins ≥3 | The allocation contest is real after renormalization — the one bucket that partially rehabilitates the retracted reading. |
| `MICROSTRUCTURE_DOMINANT` | wins ≥3 | Repair or study market mechanics before making any economic claim. |
| `RESIDUAL_DOMINANT` | wins ≥3 | Instrument suspicion, not a finding. No mechanism authorized. |
| `MIXED_NO_MAJORITY` | mass adequate, no family ≥3 | **Triggers plan §8 part 2** (the source split). |
| `MASS_TOO_THIN` | ≥3 seeds below `MASS_FLOOR` | Bounded verdict: this base does not pose the question at measurable volume. **Also triggers part 2.** Explicitly **not** a licence to re-window or add seeds. |
| `INSTRUMENT_INVALID` | any §4.1 guard or §4.2 tripwire fails | No economic reading whatsoever. |

### 5.4 Separately pre-registered: does §40's correction reproduce here?

- `CORRECTION_REPRODUCES` — `N * 2 > U` on ≥3 seeds.
- `CORRECTION_ABSENT` — `N * 2 <= U` on ≥3 seeds. The already-provisioned mass is not a majority
  of `unfilled()`.

  > **⚠ GLOSS CORRECTED 2026-08-04 — this bullet is not a test of §40's generality, though it was
  > registered as one.** It originally read "**Hypothesis-killing for §40's generality**: the
  > already-provisioned mass that dominated the mint-restored base does not dominate here," and
  > ended "and §40's correction is substrate-bound."
  >
  > **Both halves are wrong, and the second error was found only when the first was corrected.**
  >
  > 1. §40's correction is **substrate-independent** — the validity defect does not depend on the
  >    base — and removing already-provisioned bidders remains **mandatory** here. It is exactly
  >    what `N` computes.
  > 2. This condition **cannot test §40's dominance claim at all**, because the denominators
  >    differ. §40's 65–100% is `NoUnprovidedTarget / no_bid_posted`
  >    (`sim/tests/saving_loss_microscope.rs:422`, `mass = no_bid_posted`), while this condition
  >    divides by `unfilled()`, which is strictly larger — it also carries ask scarcity and
  >    competitive losses. On §40's own denominator this corpus gives **85.7–100%**, so the
  >    dominance **reproduces** here.
  >
  > **The registered CONDITION is untouched** — still `N * 2 <= U` on ≥3 seeds, and it evaluated to
  > `CORRECTION_ABSENT` as measured. Only what it *means* is corrected: it is a fact about
  > `N/unfilled`, not a verdict on §40. Choosing a denominator that does not answer the question the
  > gloss named is a design flaw in this pre-registration; it is recorded, not repaired, because the
  > condition is registered. See report §41 and impl-81 §5b.

This is reported *independently* of §5.3. A dominant `N` establishes only **target already
provisioned at the quote attempt**. It does **not** establish that finite wants caused reproductive
failure, and it does **not** authorize open-tailed wants — §40 says exactly this. Elevating it
requires a separate matched intervention with birth and continuity outcomes.

---

## 6. What must not change

- No engine file. No decision path, no integer state, no flag, no scenario constructor.
- No golden. No canonical digest bytes; obs-ON keeps exactly its existing `[32,1]` tag
  (`digest.rs:649`); runtime counters stay outside canonical bytes (`digest.rs:2373`).
- `BTreeMap`/`Vec` deterministic ordering.
- Seeds, horizon, substrate parameters, and the existing four-cell classifier.
- The `ORACLE` behavioral anchor stays as-is and keeps asserting.

## 7. Stop rule

**One pre-registered corpus run, then stop at the named bucket — including `MIXED_NO_MAJORITY`.**

No added seeds, no horizon extension, no re-windowing, no denominator revision after first read.
One guard-only repair and an identical re-run is permitted after an `INSTRUMENT_INVALID`; a second
failure ends the milestone as `INSTRUMENT_INVALID` and the reader is the finding. Every follow-up
question is a new spec.

## 8. Scope

**Changed:** `sim/tests/saving_allocation_obs.rs` — add the manifest emitter, the windowed
`BidOutcomeCounts` fold, the renormalization, the guards of §4, the vote of §5, and the bucket
verdict. **Retire the retracted reporter**: `print_diagnosis` must stop presenting the five-family
shares over the raw `unfilled()` denominator as a diagnosis. Keep the raw counts as reported data;
the diagnosis is the renormalized one.

Port, do not re-derive, the window-fold and partition-guard shapes from
`sim/tests/saving_loss_microscope.rs:357-654`.

**Not changed:** everything else. If this milestone needs an engine edit to proceed, that is a
finding — stop and report it rather than making the edit.

## 9. Non-goals

Selecting a mechanism. Building the board or the assumption ledger. Enabling the acquisition
ledger. Open-tailed wants. Sealed substrate ids or canonical config hashing. Any claim about
reproductive continuity from a quote-level observation.
