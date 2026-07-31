# impl-77 — C3R.l: the composition twin (does the birth-stock saving motive win once the pricing and satiation walls are removed?)

> ## ⚠ ARCHIVED — the experiment this spec pre-registered returned `GRID-INVALID`
>
> **The pre-registered grid classified nothing economic.** Its validity check V-2 read
> `birth_stock_eligible_opportunities`, incremented only inside `inject_birth_stock`
> (`demography.rs:1285`) whose gate requires `!birth_stock_saving` (`gates.rs:82-86`) — so in a
> Motive cell it is identically zero **at config time** and the check could never pass on the arm it
> was written for. The defect is in this pre-registration, not in the economy.
>
> **The suite is NOT on master.** It is preserved as scientific history at the annotated tag
> **`archive/c3rl-grid-invalid`** (`sim/tests/lever_saving_composition.rs` at commit `8553726`).
>
> **The post-hoc `PARTIAL_LIFT` that suite prints is adopted NOWHERE** and must never be cited as a
> result — it is a diagnostic showing what the identical classifier would have said with an
> arm-appropriate leg, and it classifies nothing.
>
> **What survives, from lenses independent of the broken check:** the saving motive is gate-active on
> this substrate (which it cannot be on the base the C3R terminal claim was measured on — §−0.1); the
> C3R.k lever delivers on 10/10 lever-On cells; no lever-Off cell bakes; no cell in any arm sustains.
>
> This spec is retained **unmodified below** as the pre-registration record. Superseded by
> **impl-78 / C3R.m** (`docs/archive/impl-saving-loss-microscope.md`), which decomposed the bucket this
> milestone's surviving lens reported.

Status (spec): **v2.2 — dual review + two confirm passes folded. BUILD-READY** *(superseded; see the
archive banner above — the build that followed returned `GRID-INVALID`)*.

This milestone does **not extend** the C3R arc. It **audits the arc's terminal claim** — the
falsification twin C3R owes itself before that claim founds a successor programme.

---

## −0. Dual-review fold (AUTHORITATIVE — supersedes v1 where they conflict)

A Codex + Fable dual review of v1 returned **REDIRECT/KILL** and **NEEDS-REVISION** respectively.
They converge: the experiment is legitimate and owed, and **v1's design was guaranteed to return a
meaningless null.** The corrections below are authoritative.

### −0.1 The killing defect: v1's base makes the saving arm inert BY CONSTRUCTION

v1's BF-4 asserted that `frontier_mortal_producers_saving()` was the *wrong* base because it derives
from `..._earned()`, adding `earned_provisioning` as an "unrelated confound," and instructed the
implementer to set the saving flags on the C3R.k heritable config directly.

**That is exactly inverted.** `earned_provisioning` is a hard **activation prerequisite**:

```rust
// sim/src/settlement/gates.rs:77-81
pub(super) fn chain_runtime_birth_stock_saving_active(chain: &ChainRuntime) -> bool {
    chain.birth_stock_saving
        && chain.birth_stock_saving_mode == BirthStockSavingMode::Motive
        && chain_runtime_earned_provisioning_active(chain)   // ← the prerequisite
}
```

with the identical config-side predicate at `mod.rs:14787-14791`, and
`chain_runtime_earned_provisioning_active` in turn requiring `mortal_producer_inheritance_active`
(`gates.rs:74-76`). The C3R.k base derives from `..._heritable()` and never enables
`earned_provisioning` (`surplus_ask.rs:50-66`). Setting the two saving fields there leaves the gate
**false**, so no saving want is ever emitted (`mod.rs:8345-8355`) and the grid returns
`INTERVENTION-INVALID` determined at config time.

**This is itself a finding, and it is recorded independently of any result this milestone produces:**

> The C3R terminal claim was measured on a base where the birth-stock saving motive **cannot be
> enabled**. The two levers the claim rests on are **structurally non-composable** on that base.

### −0.2 Even on a saving-eligible base, engagement must be measured, not assumed

Saving wants emit only for **living producer-house members** (`mod.rs:8345-8350`, gated on
`is_producer_household`). On these bases producer founders die early, and `W` is by definition
*after* the first Baker death. If producer houses are empty at `W`, the two levers never co-exist in
time on any agent — nothing about the *composition* was measured.

v1's invalidity test would have missed this: `birth_stock_wants_emitted` is a **cumulative
`saturating_add` counter** (`mod.rs:8352-8355`), so it stays nonzero forever after any pre-`W`
emission. v1 would have read a stale count, passed the check, classified `WALL_HOLDS`, and reported
a composition that never happened. **That is over-read #16, and v1 had it pre-built into the
classifier.** v2 measures post-`W` *deltas* and living producer-house membership at `W` (§2.5 V-2).

### −0.3 The premise sentence was itself an over-read

v1 claimed C3R.d's saving motive lost "because bread was unwinnable — no flour was purchasable...
bidding into a market that could not deliver." The landed C3R.e-obs record is a **three-way economic
split**, no family a majority (`docs/c3r-keystone.md:74-78`, report §31), and the decision path separates
them (`SavingLossOutcome`, `mod.rs:4622-4639`):

| Loss family | Share | Can the C3R.k lever touch it? |
|---|---|---|
| `NoBidPosted` (reservation `None` / gold clamp / over-reserve / post fail) | ≈⅓ | **No** — agent-side liquidity, not seller-side pricing |
| `CompetitiveLoss` (a purchasable offer existed; a hungrier buyer won it) | ≈⅓ | Indirectly at best — bread *was* winnable, just contested |
| no-offer variants (`SelfAskOnly` / `NoExecutableAskInWindow` / `AllAsksAboveLimit`) | ⅕–⅖ | **Yes** — the only bucket it directly addresses |

C3R.d itself cleared 3–7 purchases per run (`docs/c3r-keystone.md:69`), which "could not deliver"
contradicts. §1 is rewritten as an **interaction hypothesis about the no-offer bucket**, not an
established causal complement, and the loss decomposition becomes required evidence (§2.4 lens 5).

### −0.4 Two of v1's five lenses measure nothing on any non-closed base

Every DH.b burden hook gates through `closure_active() = closed_circulation && !disabled`
(`closure.rs:1072-1074`; the adoption push at `phases.rs:2448`; inheritance at
`demography.rs:429-443`), as does the birth-gate observer (`mod.rs:9358-9374`). A committed test
proves every burden accessor is empty on a non-closed saving base
(`reproductive_burden.rs:186-203`). No accessor can expose events never recorded. v1's lens 3
(provenance) and lens 4 (`burden.rs` succession joins) are struck and replaced with reachable
counters (§2.4).

### −0.5 Other folded corrections

| # | Source | Correction |
|---|---|---|
| 1 | both | **BF-2 factual error.** `producer_house_cap` is 2 on *both* bases (`MORTAL_PRODUCER_HOUSE_CAP_DEFAULT = 2`, `mod.rs:143`, set by the heritable constructor `scenarios.rs:414`). Struck from the difference list. The real unnamed difference: DH.b cells ran with `stale_input_price_fix = false`, so **no DH.b cell had the L2 appraisal that makes `InputPriceAbsent` — and hence the lever's wall — reachable at all.** |
| 2 | both | **Buckets were neither total nor exclusive.** v1 had a flow-lens hole (lift only on flow → no bucket), incoherent seed quantifiers (2/5 sustain → no bucket; 1 lift + 4 null → two buckets), and no attribution when saving alone sustains. Replaced by a total per-seed classifier + exhaustive aggregation (§2.6). |
| 3 | both | **The sustain bar dropped a leg.** v1 called it "the C3R.k lens verbatim" but omitted `miller_gold > 0` (`surplus_ask.rs:195-202`), which the landed lens requires because gold pools in Millers and baker-gold-alone is a named over-read trap. Restored. |
| 4 | both | **`find_wall` panics** rather than returning `Option` (`surplus_ask.rs:124-127`), so v1's "no wall is a reportable finding, not an error" was unimplementable. v2 requires an `Option`-returning wall finder and adds a `LEVER_NOT_APPLICABLE` outcome. |
| 5 | both | **G-2 reproduced only the collapse half** of `DOWNSTREAM_NULL`. `delivered()` is a gate-seq → cross → fill → same-tick-heir-transition join plus `on_flour_baked > 0` (`surplus_ask.rs:204-214`), with `off_flour_baked == 0` making it attributable. A silently dead lever passes v1's guards and the joint null gets misattributed. Delivery is now guarded (§2.5 G-2b). |
| 6 | Codex | **A positive bucket would not have proven what it claimed.** Bread + a living Baker + Baker gold does not establish *internally financed reproduction and re-entry*. Strengthened to require a funded-birth → inheritance → adoption → execution → sustain chain, or an explicitly narrowed conclusion (§2.6). |
| 7 | Codex | **W must be a fixed treatment.** Per-arm `W` makes activation time and exposure duration treatment-dependent, which is not a factorial. v2 uses **one per-seed `W` from the (Off, Off) control** for both lever-On cells, and reports each arm's own first wall as an observation. |
| 8 | both | **Cut 2 (the lifespan sweep) is deleted** and deferred to its own milestone. It requires a producer-house-scoped lifespan override — a **new digested config field** (`impl-producer-lifespan-ratio.md:77-83`) — which this milestone forbids by construction; the colony-wide knobs C3R.f explicitly ruled out also scale the consumer demography and the founder start-age spread (`demography.rs:172-175`), and `FINAL_WINDOW = 160` is shorter than a ×8 lifespan (288 ticks), violating C3R.f's window discipline. |
| 9 | both | **The ≤700-line budget was not achievable.** `surplus_ask.rs` is 1,003 lines for a single arm. Raised to ≤1,000 with Cut 2 gone; "zero mechanism" remains the real gate. |
| 10 | both | **G-3 was unimplementable across test binaries** (`surplus_ask.rs::config()` is private to another integration-test crate and the file lock forbids exporting it). Replaced by explicit constructor-delta assertions against the recipe. |
| 11 | both | **`WALL_HOLDS` over-claimed.** "Strongest available falsification" is false while E1/E3/C4R are unbuilt, and the keystone itself disclaims generalization (`docs/c3r-keystone.md:176-181`). Requires 5/5 for an unqualified null, reports every dissenting seed, and no longer auto-authorizes a successor programme. |
| 12 | Codex | **Determinism wording narrowed** to "no digest implementation and no existing golden changes." Full canonical bytes already differ before `W` when a future policy is configured (`surplus_ask.rs:804-826`); only the realized-state prefix with the policy record omitted is identical. Active arms must have *distinct* canonical identities. |
| 13 | Fable | The DH.b `q=1` birth deltas are **negative** (seed 19: 13→12; seed 23: 11→8) — the motive mildly *suppressed* births in the only cells it moved. Stated in BF-1, since it is the prior this milestone must beat. |

### −0.6 Confirm-pass fold (v2.1 — supersedes v2 where they conflict)

A confirm pass on v2 returned **NEEDS-REVISION** with a six-item minimal diff. All six are folded:

| # | Correction |
|---|---|
| 1 | **v2's substrate removed a load-bearing C3R.k condition.** v2 claimed dropping `producer_subsistence = 4` was a "strengthening." It is **not monotone**: the mint feeds producers and *frees their money for recipe inputs* (`phases.rs:988-992`), which bears directly on the money-satiation wall the lever targets. **Every landed C3R.k wall/delivery result ran with `producer_subsistence = 4`** (`surplus_ask.rs:50`), and C3R.c measured the `= 0` regime as 1–5 births then structural extinction (`docs/c3r-keystone.md:56`). v2's substrate was therefore a *second* plausibly-null-by-construction design. **Restored** (§2.1). Verified coherent: the staple mint gates on `!own_labor_subsistence_can_run() && !retire_food_mints()` (`phases.rs:973`), **not** on `earned_provisioning` — so `..._earned()`'s `producer_subsistence = 0` is a config choice, not a runtime consequence, and restoring it genuinely re-runs the mint. |
| 2 | **`mortal_producer_tool_inheritance` is not an override** — the heritable constructor already sets it (`scenarios.rs:413`) and earned inherits it. Moved from the delta list to an assertion. |
| 3 | **`WALL_CROSSED` was specified but unbuildable.** The §2.7 chain needs identity-bearing streams that are closure-gated (`burden.rs`, `reproductive_burden.rs:186-203`) and recorded in files the lock forbids (`phases.rs:562`, `demography.rs:417`, `phases.rs:2424`, `phases.rs:855`); the aggregate `producer_birth_funded_by_channel()` cannot join a funded birth to the *same* descendant and is empty unless the acquisition ledger is active (`mod.rs:10842`). **Under this file lock `WALL_CROSSED` is deleted as an emit-able outcome**; every joint sustain routes to `WALL_CROSSED-UNATTRIBUTED`. Building the identity telemetry is a larger milestone and is not needed for this composition test. |
| 4 | **G-2b contradicted the invalid states.** A seed cannot both hard-fail a guard and be reported as `LEVER_NOT_APPLICABLE` / `INVALID_ASK`. G-2b is now conditional on an applicable wall and a passing V-1, and a new `INVALID_DELIVERY` per-seed state covers "ask posts and fills but no heir delivery" — the most likely failure mode — counted as invalid for `GRID-INVALID`. |
| 5 | **Per-seed predicates were not mutually exclusive** (`wall = None` + V-2 false matched two states; both single-lever cells sustaining matched two). The table is now explicitly **first-match in listed order**, and `assert_determinate` must verify *that ordered classifier*. |
| 6 | **The loss decomposition is cumulative** (`mod.rs:4691`), so a whole-run split would dilute the treatment with the identical pre-`W` prefix. Lens 5 now requires **post-`W` deltas**, like lens 4. |

The confirm pass also verified `saving_allocation_obs = true` is safe: runtime-only, its sole canonical
footprint is tag 32 (`digest.rs:649`), and a landed test proves ON is OFF-plus-that-tag with no
behavioural drift (`saving_allocation_obs.rs:93`). Identical within each arm, so G-6 holds and no
golden moves.

### −0.7 Second confirm-pass fold (v2.2 — the control-inertness defect)

A second confirm pass on v2.1 verified the substrate is coherent (see below) and found **one
remaining defect of the same class as the two that killed v1 and v2**: a pre-registered design that
converts an *un-measured substrate behaviour* into either an uninterpretable abort or a wrong bucket.

**The defect.** §−0.6 #4 made three of G-2b's four legs conditional but left the fourth —
`off_flour_baked == 0` in (Off, Off) — as an unconditional suite-failing guard. That condition is a
**measured property of the C3R.k substrate** (5/5), not an invariant of this never-run one. This
substrate is precisely where the control might bake unaided: earned transfers keep producer-house
members gold-funded → heirs survive past founder death (the mechanism C3R.k lacked) → a surviving,
less-satiated holder posts a flour ask → the L2 appraisal reads it → an heir adopts and bakes.
Two ways that bites:

1. **As a guard:** any walled, V-1-passing seed with `off_flour_baked > 0` **panics `cargo test`**,
   aborting the pre-registered grid mid-build — forcing exactly the stop-and-report the design
   elsewhere works to avoid, or inviting the build loop to "fix" it by weakening the guard.
2. **If merely dropped:** the hole moves into the classifier. States 5–7 of v2.1 never consulted the
   (Off, Off) control's sustain, so a self-sustaining substrate would classify
   `SAVING_ALONE_CROSSES` → `SAVING-SUFFICES`, crediting the saving motive with what the substrate
   does alone. (The panic was masking this misattribution; both handlings are wrong.)

**Fixed** by demoting the leg to a measurement and adding the `CONTROL_NOT_INERT` per-seed state,
ordered ahead of `SAVING_ALONE_CROSSES` so a self-recovering control routes to `GRID-INVALID`.

**Substrate verified.** The pass traced the constructor chain and confirmed §−0.6 #1: `frontier()` →
`frontier_endogenous()` sets `producer_subsistence = 4` (`scenarios.rs:294`) and nothing on the path
to `..._heritable()` resets it, so **every landed C3R.k result did run with the mint**. `..._earned()`
retires it by *quantity* (`= 0`, `scenarios.rs:441`), not by flag, so restoring 4 is coherent rather
than contradictory, and `run_earned_provisioning_transfers` (`phases.rs:2984-3041`) is an orthogonal
conserved transfer that composes with the mint.

**One measurement obligation added.** Per C3R.c, the earned transfer fired **zero times in all
fifteen runs** (the 16-gold child endowment against a price of ≈1 leaves the gap never positive,
`scenarios.rs:311`, `phases.rs:3001`). The substrate is therefore likely "C3R.k with the gate open
and near-inert transfers" — good for anchor fidelity. **The write-up must report
`provisioning_transfers` before describing `earned_provisioning` as a live confound** rather than
assuming it from the flag being set (§2.4 lens 7).

**Minor items folded:** lens 5 is undefined on a no-wall seed (no `W` to delta from) → report
whole-run or `N/A` there; `MATCHED_LIFT`/`ADVERSE` pinned to **either** lens, not both;
`chain_config_birth_stock_saving_active` is a **private** fn (`mod.rs:14787`) so G-2a must replicate
the predicate from the public fields; a 5/5 `ASK_ALONE_CROSSES` grid lands in `HETEROGENEOUS`, which
is safe (it draws no conclusion) and is noted so it is not mistaken for an oversight.

---

## 1. The question

Two levers were built against two walls, and **have never been active together**:

| Lever | Built in | Wall | Measured result |
|---|---|---|---|
| `birth_stock_saving` + `Motive` | C3R.d | reproduction — no fund assembles for the birth endowment | the saving bid loses its allocation contest, three-way split (§−0.3) |
| `satiated_surplus_ask_at` + `Flour` | C3R.k | pricing — money-satiated holders won't price costless flour | crosses causally; re-ignition does not persist |

**The hypothesis, stated as an interaction and scoped to what it can touch:** the C3R.k lever
directly addresses only the **no-offer** loss family (⅕–⅖ of C3R.d's losses). If removing the
no-offer bucket is sufficient to let the saving bid clear — either because the residual families
shrink when supply appears, or because the freed bids win contests they previously lost — then C3R.d
and C3R.k are one null measured twice. If the residual `NoBidPosted` and `CompetitiveLoss` families
absorb the freed opportunities, the null persists **for a named reason**, which points at E1
(non-satiated money demand) rather than at an unexplained wall.

Either outcome is worth more than the terminal claim's current standing, which rests on a base where
the composition is structurally impossible (§−0.1).

### Base facts (what this milestone may NOT claim as new)

- **BF-1 — DH.b already swept the saving arm.** 60 cells: burden `q ∈ {0,1,2,3,4,8}` × arm
  `{Off, On(Motive)}` × seeds `[3,7,11,19,23]`, returning a **rung-level null** — the arm changed no
  matched cell's verdict rung (report §34). Not a behavioural null: the arm engages, and births
  differ in two matched `q=1` cells — **downward** (19: 13→12, 23: 11→8). **This milestone must beat
  that prior, not ignore it.**
- **BF-2 — DH.b's base differs.** `frontier_closed_circulation()`, not this substrate. The
  load-bearing difference is that **no DH.b cell had `stale_input_price_fix`**, so `InputPriceAbsent`
  — the lever's wall — was unreachable there. (`producer_house_cap` is 2 on both; struck.)
- **BF-3 — DH.b predates the lever.** DH.b landed `1cf6260` (2026-07-14); C3R.k landed `6055656`
  (2026-07-23). No DH.b cell had a purchasable flour market after founder die-off.
- **BF-4 (CORRECTED, inverted from v1) — `earned_provisioning` is an activation prerequisite for the
  saving motive, not a confound** (`gates.rs:74-81`, `mod.rs:14783-14791`). The substrate **must**
  carry it. See §−0.1.
- **BF-5 — C3R.k's collapse mechanism is half test-backed.** Durably asserted on all five seeds:
  starvation deaths = 0, removal is old age, every gate-fired heir-adopter exits by death not
  de-adoption. **Probe-indicated only:** that `food_provision = 0` dries the heir stream via the
  birth-endowment gate.

---

## 2. Cut 1 — the 2×2 composition (the whole milestone)

### 2.1 The substrate

**C3R.k's regime, plus the minimum change the engine requires to make the saving motive
activatable at all** — nothing more:

```
base = SettlementConfig::frontier_mortal_producers_earned()      // scenarios.rs:437
       + chain.producer_subsistence  = 4                         // RESTORE C3R.k's delivery regime
       + chain.stale_input_price_fix = true                      // C3R.k override, load-bearing
```

Fixed identically across all four cells. Notes the implementer must not re-derive:

- **Assert, do not set** (already true on this base, and not treatments): `earned_provisioning = true`,
  `mortal_producer_inheritance = true`, `mortal_producer_tool_inheritance = true`
  (`scenarios.rs:413`), `producer_house_cap = 2` (the heritable default, `mod.rs:143`), and
  `food_provision = 0` on the producer households (`scenarios.rs:444-452`).
- **`producer_subsistence = 4` is restored deliberately** (§−0.6 #1). Every landed C3R.k
  wall-and-delivery result ran with it; the `= 0` regime is C3R.c's, which extinguishes structurally.
  Removing it would make the lever's wall and delivery unproved on the substrate that is supposed to
  reproduce them.
- **The one real delta versus C3R.k is `earned_provisioning = true`** — which is not free: besides
  gating the saving motive it activates conserved producer→household gold transfers
  (`phases.rs:2984-3030`). That is the price of admission for testing the composition at all, and it
  must be declared in the write-up as a difference from the C3R.k anchor, not glossed.
- **Versus C3R.d/e** (`frontier_mortal_producers_saving()`), this substrate adds
  `stale_input_price_fix` and `producer_subsistence = 4`. C3R.d/e are therefore a **mechanism prior,
  not a matched cell** — do not report deltas against them as if they were controls.

**The exact C3R.k cells are NOT in this grid.** They are cited as **external anchors** only.

### 2.2 The grid

```
lever  ∈ { Off,  On(at W, SurplusAskScope::Flour) }
saving ∈ { Off = (birth_stock_saving=false, mode=Off),
           On  = (birth_stock_saving=true,  mode=Motive) }      // gate-active on this substrate
obs    : saving_allocation_obs = true in BOTH saving-On cells   // identical → no within-arm skew
seeds  = [3, 7, 11, 19, 23]
HORIZON = 1_600, FINAL_WINDOW = 160, PRODUCE_FLOOR = 300
```

`W` is **one per-seed value** measured on the **(Off, Off)** control and used by both lever-On
cells — a fixed treatment, so this is a true factorial. Each arm's own first wall is *reported* as
an observation, never used as an activation tick.

### 2.3 The wall finder

The landed `find_wall` asserts a wall exists and panics otherwise (`surplus_ask.rs:124-127`).
v2 requires an `Option`-returning variant: `None` → the seed classifies `LEVER_NOT_APPLICABLE`
(§2.6) and is reported, never silently dropped. A substrate that never de-staffs is itself
arc-relevant evidence.

### 2.4 Measurement lenses (all reachable on this substrate — verified)

1. **Sustain** (the C3R.k lens, *complete*): final-window bread ≥ `PRODUCE_FLOOR`, ≥1 living Baker,
   `baker_gold > 0`, **and `miller_gold > 0`** (`surplus_ask.rs:195-202`).
2. **Delivery** (the C3R.k causal join): gate-seq → cross → fill → same-tick heir Baker transition,
   `on_flour_baked > 0`, `off_flour_baked == 0` (`surplus_ask.rs:204-214`).
3. **Reproduction**: `producer_house_births()` (`mod.rs:13112`), `producer_house_deaths()`,
   `birth_stock_injections_completed()`, `birth_stock_source_shortfalls()` (`mod.rs:13703-13708`).
4. **Saving engagement**: `birth_stock_wants_emitted()`, `birth_stock_eligible_opportunities()`,
   `birth_stock_attributable_purchases()`, `birth_stock_reached_four_count()`,
   `birth_stock_held_max()` (`mod.rs:13678-13698`) — **all read as post-`W` deltas** (§−0.2).
5. **Loss decomposition** (the WHY evidence, new to this milestone): the `SavingLossOutcome` split
   via `saving_allocation_obs` (`mod.rs:4622-4639`, accessor `mod.rs:9977`, gate `gates.rs:87-89`).
   The accumulator is **cumulative** (`mod.rs:4691`), so this lens is read as a **post-`W` delta**
   — a whole-run split would dilute the treatment with the identical pre-`W` prefix (§−0.6 #6).
   **Pre-registered as the required explanation of any null**: if the no-offer family collapses
   post-`W` and the null persists on `NoBidPosted` / `CompetitiveLoss`, that is a *named, sharper*
   null that points at E1.
6. **Succession/exit**: the census-row inheritor join and vocation-transition tracking the C3R.k
   harness itself uses (`surplus_ask.rs:495-501`, `candidate_recorded_inheritor`) plus the landed
   exit attribution — **not** the closure-gated `burden.rs` events (§−0.4).
7. **Earned-transfer activity** (the substrate-delta check, §−0.7): `provisioning_transfers` /
   `provisioning_gold` from the earned-provisioning stats (`phases.rs:3015-3030`). Reported in every
   cell. C3R.c measured **zero** firings in 15/15 runs, so this lens establishes whether the one
   real delta versus the C3R.k anchor is live or inert — it may **not** be assumed from the flag.

### 2.5 Hard guards (suite-failing) and validity checks

**Guards** (a violation means the substrate moved and the grid is uninterpretable):

- **G-1 conservation** every econ tick, every cell.
- **G-2a gate-active.** `chain_config_birth_stock_saving_active` is **true** in both saving-On cells
  and **false** in both saving-Off cells. This is the §−0.1 tripwire and is not optional.
- **G-2b lever delivers — CONDITIONAL.** Evaluated only on seeds that have an applicable wall
  (§2.3) *and* pass V-1. On those seeds, in (On, Off): `delivered()` holds per the landed join.
  A dead lever must fail here, not silently corrupt the joint cell (§−0.5 #5). Seeds without a wall
  or failing V-1 are **reported as invalid states, never suite-failures** — a seed cannot both
  hard-fail a guard and participate in `GRID-INVALID` (§−0.6 #4). If the wall/V-1 hold but delivery
  does not, the seed is `INVALID_DELIVERY`, not a guard violation.
  **The control's inertness is NOT a guard.** `off_flour_baked == 0` is a *measured property of the
  C3R.k substrate* (5/5, `surplus_ask.rs:5-15`), **not an invariant of this one** (§−0.7). A
  (Off, Off) cell that bakes flour post-`W` classifies the seed `CONTROL_NOT_INERT` — a
  measurement, never a suite failure.
- **G-3 substrate identity.** Assert the constructed config equals the §2.1 recipe field-by-field
  (constructor-delta assertions — *not* identity to another test crate's private fn), and assert the
  redundant/no-op fields hold the values §2.1 names.
- **G-4 two-field discipline.** The On arm sets both fields; `SufficiencyControl` is unreachable.
- **G-5 no starvation confound.** `hunger_critical = need_max + 1` asserted, not assumed (the
  over-read #14 tripwire).
- **G-6 prefix identity.** Within each saving arm, the realized-state prefix before `W` is identical
  between its lever-Off and lever-On cells, with the configured future-policy record omitted
  (the landed pattern, `surplus_ask.rs:379-387`). Full canonical bytes are *expected to differ*.

**Per-seed, per-intervention validity** (checked before any economic classification):

- **V-1 lever engaged**: a gate target is present at `W` and the ask posts (else the seed is
  `INVALID-ASK` for the lever-On cells).
- **V-2 saving engaged in time**: post-`W` deltas of `birth_stock_wants_emitted` and
  `birth_stock_eligible_opportunities` are > 0, **and** ≥1 living producer-house member exists at
  `W`. If not, the seed is `NO_OVERLAP` — the composition never happened. **Never `WALL_HOLDS`.**

### 2.6 Classification — per seed first, then an exhaustive aggregation

**Per-seed state — FIRST MATCH IN LISTED ORDER.** The predicates below overlap by construction
(e.g. no wall *and* V-2 failing; both single-lever cells sustaining), so the order **is** the
definition. `assert_determinate` must verify *this ordered classifier*, not the predicates in
isolation (§−0.6 #5).

| # | State | Predicate |
|---|---|---|
| 1 | `LEVER_NOT_APPLICABLE` | no wall on this seed (§2.3) |
| 2 | `INVALID_ASK` | V-1 fails in a lever-On cell |
| 3 | `INVALID_DELIVERY` | wall and V-1 hold, but (On, Off) does not `deliver()` |
| 4 | `NO_OVERLAP` | V-2 fails in (On, On) |
| 5 | `CONTROL_NOT_INERT` | (Off, Off) bakes flour post-`W` (a fortiori if (Off, Off) sustains) |
| 6 | `SAVING_ALONE_CROSSES` | (Off, On) sustains |
| 7 | `ASK_ALONE_CROSSES` | (On, Off) sustains |
| 8 | `JOINT_CROSSES` | (On, On) sustains (and, by ordering, neither single-lever cell did) |
| 9 | `MATCHED_LIFT` | (On, On) strictly exceeds **both** single-lever cells on **either** lens 3 or lens 6 (producer-house births, or living Bakers at horizon) |
| 10 | `ADVERSE` | (On, On) strictly below **both** single-lever cells on **either** of those lenses |
| 11 | `NO_LIFT` | otherwise |

States 1–5 are **invalid** for aggregation. States 6–11 are valid.

`CONTROL_NOT_INERT` is ordered **before** `SAVING_ALONE_CROSSES` deliberately: a substrate that
re-staffs its own chain without either lever must route to `GRID-INVALID`, **not** mint a
`SAVING-SUFFICES` that credits the saving motive with what the substrate does on its own. It is also
arc-relevant evidence in its own right — earned provisioning plus a producer subsistence floor
re-igniting the chain unaided would bear directly on the terminal claim — so it is **reported, never
panicked**.

Lift is a strict numeric comparison against both single-lever cells — **not** v1's zero→nonzero
special case, which excluded lifts from already-nonzero baselines.

**Grid aggregation** (exhaustive over all five-seed combinations; ties broken by this order):

1. **`GRID-INVALID`** — fewer than 4 seeds are valid (states 1–4 above). Report the invalidity
   reasons and their distribution; classify nothing economic.
2. **`SAVING-SUFFICES`** — any `SAVING_ALONE_CROSSES`. The composition gets no credit; report it
   separately. (Also arc-reopening, by a different route.)
3. **`WALL_CROSSED-UNATTRIBUTED`** — `JOINT_CROSSES` on ≥3 valid seeds. The economy sustains under
   the joint policy; *internal reproduction finance is NOT established* (§2.7).
4. **`PARTIAL_LIFT`** — ≥1 `JOINT_CROSSES` or `MATCHED_LIFT`, below the ≥3 bar.
5. **`WALL_HOLDS`** — `NO_LIFT` on **5/5** valid seeds.
6. **`HETEROGENEOUS`** — anything else (including any `ADVERSE`). Report the per-seed table; draw no
   aggregate conclusion.

**`WALL_CROSSED` (attributed) is NOT an emit-able outcome of this milestone** — the evidence it
would require is unavailable under this file lock (§−0.6 #3, §2.7).

Note that a **single** valid internally-financed counterexample rebuts an unconditional "cannot."
1–2/5 therefore lands in `PARTIAL_LIFT`, never folded into `WALL_HOLDS`.

### 2.7 Why no positive result here can claim internal reproduction finance

Claiming *internally financed reproduction and re-entry* would require tracing, on ≥1 seed, a
post-activation chain end to end: admissible (market or self-produced, **not**
seeded/minted/intervention-origin) endowment funding → a producer-house birth → that descendant
inheriting a tool → adopting the producer vocation → executing its stage → the late-window sustain.

**That join is not measurable under this file lock, and the milestone accepts the limit rather than
widening the lock.** The identity-bearing streams are closure-gated and empty on any non-closed base
(`burden.rs`; proven by `reproductive_burden.rs:186-203`), their recording seams live in forbidden
files (`phases.rs:562`, `demography.rs:417`, `phases.rs:2424`, `phases.rs:855`), and the aggregate
`producer_birth_funded_by_channel()` cannot join a funded birth to the *same* descendant and is
empty unless the acquisition ledger is active (`mod.rs:10842`). No accessor can recover events that
were never recorded.

**Therefore:** a joint sustain classifies `WALL_CROSSED-UNATTRIBUTED` and must be written up as
"the policy bundle sustains on this substrate." It may **not** be reported as falsifying the
terminal claim — though it would be strong grounds to commission the identity-telemetry milestone
that could.

### 2.8 Non-goals

No new lever, no new mechanism, no changed default. Explicitly out of scope: the output-side
stale-price fix (E3), non-satiated money demand (E1), the persistent workshop (C4R), granary, credit,
hiring, and the lifespan sweep (its own milestone, §−0.5 #8).

---

## 3. Determinism and goldens

- The milestone adds **no engine flag and no behaviour**; it composes flags that are already
  declared, already digested, and already default-off (`satiated_surplus_ask_at` → `digest.rs:200-207`;
  saving tag 31 → `digest.rs:644-648`; `saving_allocation_obs` → `digest.rs:654-656`).
- **Acceptance:** no digest *implementation* changes and **no existing golden moves**. The full suite
  stays green and every golden byte-identical.
- Active experimental arms are *expected* to have **distinct** canonical identities. Only the
  **realized-state prefix with the configured future-policy record omitted** is identical before `W`
  (§2.5 G-6). Do not assert full canonical-byte equality across arms.

---

## 4. File lock (HARD)

**Create:** `sim/tests/lever_saving_composition.rs`

**May modify — additively, read-only observation only, and only if no existing accessor suffices:**
`sim/src/settlement/mod.rs`

**Must NOT modify, for any reason:** anything under `econ/`, `life/`, `world/`; any existing file
under `sim/tests/` (including `surplus_ask.rs`, `reproductive_burden.rs`,
`flour_holder_ask_census.rs`); anything under `sim/tests/goldens/`; any constructor in
`sim/src/settlement/scenarios.rs`; any default value anywhere; any gate in `sim/src/settlement/gates.rs`.

**Weakening the `earned_provisioning` prerequisite in `gates.rs` to make the saving arm activate on
the heritable base is the single worst possible outcome of this milestone.** It would introduce
engine behaviour purely to make an experiment run. If that appears necessary, **stop and report**.

## 5. Size budget

One new integration test file, ≤ 1,000 lines. At most one additive read-only accessor, justified in
the change description. Zero new config fields, zero behaviour changes, zero moved goldens.

## 6. Acceptance criteria

1. The 2×2 runs on all five seeds; every seed gets a per-seed state and the grid gets exactly one
   aggregate bucket, with `assert_determinate` proving the classification inverts the record.
2. All six guards hold; V-1/V-2 are evaluated per seed and reported.
3. The loss decomposition (lens 5) is reported for both saving-On cells regardless of outcome, as a
   post-`W` delta on walled seeds and whole-run/`N/A` on no-wall seeds. Lens 7
   (`provisioning_transfers`) is reported in every cell.
4. `cargo test` green, `cargo clippy -D warnings` clean, `cargo fmt --check` clean.
5. Every golden byte-identical; no digest implementation change.
6. The finding is written up honestly, **including** the §−0.1 structural finding, which stands
   regardless of what the grid returns.

## 7. What each outcome obliges

| Bucket | Obligation |
|---|---|
| `WALL_HOLDS` (5/5) | The terminal claim survives **this two-lever composition on this substrate**. Not "strongest available falsification" — E1/E3/C4R are unbuilt. Report the loss decomposition as the named reason. |
| `PARTIAL_LIFT` | Re-scope the terminal statement to "not with these two levers." Name the narrower successor. |
| `WALL_CROSSED-UNATTRIBUTED` | Report the sustain. Explicitly do **not** claim internal reproduction finance, and do **not** report the terminal claim as falsified (§2.7). Grounds to commission the identity-telemetry milestone that could settle it. |
| `SAVING-SUFFICES` | The lever was never needed; C3R.d's null is the one to re-examine. |
| `GRID-INVALID` / `HETEROGENEOUS` | Report; neither confirms nor refutes. Diagnose before any retry. |

**Independent of every bucket:** §−0.1 stands — the terminal claim was measured on a base where the
saving motive cannot be enabled.
