# Plan — the realism scoreboard, and what it is for

Status: **adopted 2026-08-01.** Supersedes the forward slice of
`docs/review-and-replan-2026-07.md` (its diagnosis and P1–P4 sequencing stand; the P4 C3R arc it
scheduled has closed). Companion to `docs/adr/0001-scoreboard-claims-sufficiency-not-consistency.md`
and the glossary in `CONTEXT.md`.

---

## 1. The goal, stated plainly

> A simulator that is realistic, showing praxeology to be consistent with real-world economics — and
> in the end, **full civilizations developing from scratch**. A fancy visualization that is a lie is
> not a goal.

That last sentence is the ordering principle for everything below.

## 2. What "realistic" means here

Three senses were separated, because they were doing incompatible work (`CONTEXT.md`):

| Sense | Commitment |
|---|---|
| **Mechanism realism** — agents act; nothing about the outcome is scripted | **Have it.** The project's real achievement |
| **Outcome realism** — the sim reproduces regularities *not built into it* | **The target** — and *not* a new one: report §1 states the project was built to ask whether these phenomena emerge "rather than being assumed or hard-coded," under a standing *no smuggling* discipline. What is missing is **systematic scoring and colony-scale integration**, not the aim |
| **Magnitude realism** — numbers match real-world magnitudes | **Out of scope.** Quantities are dimensionless, so no result may be argued from a magnitude looking plausible |

Validation targets are **theoretical regularities** (Menger on money's origin, Böhm-Bawerk on
roundaboutness, ABCT on cycles), **not historical episodes** — reproducing an episode requires
hand-placing geography, politics and institutions, which forfeits the emergence claim that makes the
project distinctive.

## 3. What a result asserts

Per ADR-0001: **sufficiency under disclosed conditions, never consistency.** A failure is never a
refutation of the theory — but it is frequently a closed finding about the *simulator*, and the board
must be able to say so.

Statuses: `green(clean)` · `scaffolded` · `open` · `blocked(M)`.

## 4. The board

### 4.1 Rungs are typed

Three kinds, because "green" means something different for each, and rendering them in one grammar
would be the lie the goal forbids:

- **Emergence** — needs a corpus, a declared envelope, a rate, and true negatives.
- **Conditional (comparative statics)** — given a lever, a sign follows, with a **matched twin**
  (§4.2: the absent arm for a binary lever, the pre-registered baseline for a scalar) in which it
  does *not*. **Interventional by construction:** the lever
  *is* the treatment under test, so by §4.2's precedence a conforming conditional result is always
  interventional and these rungs have **no emergent cell**. Creating one would leave a cell no
  conforming result could ever populate — a permanent blank the board would render as if it were
  unearned work. Emergence and viability rungs carry **both** modes: a regularity that can arise
  unaided can also be studied by imposing it, and that contrast is the point.
- **Viability** — the economy sustains a structure unaided. The hard ones; the entire 2026 record is
  about these. Two-sided too, and the arm is easy to forget because the positive result *looks*
  self-evidencing: a viability green additionally requires a **matched arm with the mechanism
  credited for the survival removed, in which the structure fails**. Without it, a run that survived
  on an unnoticed scaffold is indistinguishable from one that survived on the claimed mechanism —
  and the C3R arc is a fourteen-instance demonstration that this is the normal case, not the
  paranoid one. A sustained run with no such arm is `open`, not green.

### 4.2 Both modes first-class from the start

**The two are decided by one question, asked first: is there a treatment under test?** They are not
two tests a result can pass at once. Without that precedence they overlap on the most common case in
the whole programme — a price ceiling producing a shortage supplies no response variable and
bypasses no causal path (the shortage arises through the market process), so it would qualify as
*both*, and §4.2's own rule against summing the modes would be unenforceable.

- **Interventional** — **a treatment is supplied and is the thing under test** — an institution or
  policy, but equally a comparative static such as a time-preference, saving-rate or subsistence
  setting. Its consequences must follow, and must fail to follow in the matched twin. Takes
  precedence: any result with a treatment under test is interventional, however emergently the
  consequence arrives.
  **The twin differs by treatment type.** A binary institution has an absent arm — no charter, no
  ceiling. A *scalar* has none: every configuration must assign time preference some value, so
  "absent" is not a state the engine can be in and an arbitrary zero would be a different
  intervention, not a control. Scalar treatments therefore declare a **pre-registered baseline
  level** as the control arm, fixed before the run, and the claim is the *contrast against that
  baseline*. Removal-style twins are reserved for binary treatments.
- **Emergent** — **no treatment under test.** That is the whole test. Whether a scaffold turned out
  to be load-bearing is **not** a mode question — it is what the *status* records, `green(clean)`
  versus `scaffolded`.

**Mode and scaffolding are independent axes, and conflating them breaks the board.** An earlier
draft folded "no exogenous feature supplies the response variable" into the emergent definition.
That leaves the board's own headline example — row 1's scaffold-dependent money result, reproduced
with no treatment under test — as neither emergent (a scaffold is load-bearing) nor interventional
(nothing was treated): no cell to sit in, and `scaffolded` unreachable by construction. Mode answers
*what was tested*; status answers *what the result cost*. Both are needed, and neither substitutes
for the other.

The interventional mode is often the *more* persuasive demonstration: "money emerged" invites *your
model was built to do that*, whereas "we imposed a price ceiling and got shortages, hoarding and
quality decay, and removing it reversed them" shows a visible mechanism against a visible
counterfactual. It is also the game's own premise — colonists act, the player governs — so the
intervention studies and the game are the same artifact for two audiences.

**Guard:** intervention greens are much cheaper than emergence greens. They are separate claim types.
An intervention green is **never** evidence for the emergence claim beside it, and the two are never
summed.

### 4.3 The rungs

| # | Regularity | Type | What exists today (inventory, **not** a status) |
|---|---|---|---|
| 1 | Money emerges from barter (Menger) | emergence | measured at colony scale (S21f/h; 12-seed sweep in S21i), scaffold-dependent |
| 2 | Division of labor from price spreads | emergence | one curated config; never run at the 60%/50-seed bar |
| 3 | Capital lengthens with saving (Böhm-Bawerk) | conditional | mechanisms present; long-horizon outcome unmeasured |
| 4 | Production survives its producers | viability | C3R a–m; no substrate has sustained it |
| 5a | Current-income closure | viability | C1N clears, but only where scarcity keeps need recurring |
| 5b | **Reproductive-fund closure** | viability | ~7 attempts; the §8 measurement RAN 2026-08-03 (impl-80/C3R.n → `MIXED_NO_MAJORITY`, `CORRECTION_ABSENT`; report §41). `CORRECTION_ABSENT` is settled; only the **bucket** is pending impl-81 |
| 6 | Credit expansion → malinvestment → bust (ABCT) | conditional | demonstrated in the lab on **designated** gold (`econ/src/scenario.rs:2177`) seeded by a *static* bridge — not runtime-emerged money; the live V2→M3 bridge is still missing (`game-spec.md` §13) |
| 7 | Population checks on subsistence (Malthus) | conditional | landed (S14/S17) |
| 8 | Price convergence with trade | conditional | sign only, one route |

**Every cell starts `open`, and that is deliberate.** `CONTEXT.md` holds the one authoritative
definition of each status — this document never restates them, so the two cannot drift — and its
`open` covers exactly the board's initial state, including the carve-out that a mechanism named by a
legacy result does *not* lift a cell out of `open` while it lacks §5.1 identities. So no fifth
`unscored` status is introduced and the four-state enum stays authoritative. The
column above is **provenance, not status**: it records what has been run, and **prior work does not
lift a cell out of `open`**. Nothing starts `green(clean)`, `scaffolded` or `blocked(M)`, because:

- **A status is earned by a measurement under §5.1's identity discipline**, not by reading the record.
  Historical results predate that discipline and carry none of the required commit / config-hash /
  envelope / detector / scaffold identities, so they cannot be scored without a rerun — and per
  ADR-0001 a green without its envelope and substrate identity is an overclaim.
- **A status is per lane AND per mode — and a cell is a *set*, not a verdict.** §4.2 requires
  emergent and interventional results to be kept separate and never summed; §5 requires diagnostic
  and integration lanes kept separate. So `(rung, lane, mode)` selects a cell — four per emergence or
  viability rung, two per conditional rung (§4.1: no emergent cell exists there), never one. But the diagnostic lane runs *many* substrates per rung, and §5.1 requires substrate and
  envelope identity to travel with every claim, so a cell **holds a collection of condition-keyed
  claims**, each carrying its own full identity. It never collapses them. Where a renderer needs one
  glyph, the summary is the **weakest** claim present under the fixed ordering
  `green(clean)` > `scaffolded` > `blocked(M)` > `open`, always shown with the claim count and any
  disagreement. Weakest, not strongest: a headline must never be stronger than the weakest evidence
  behind it, or one favourable substrate launders a cell that another substrate contradicts. The
  ordering is fixed here so two renderers cannot pick opposite headlines from identical claims. Two substrates disagreeing is a result — it is how a scaffold
  dependency announces itself — not a rendering problem to average away.
- **`blocked(M)` in particular must be earned.** C3R's terminal claim *is* a standing closed finding
  with its mechanism named — report §40 corrected a sub-clause and left it intact — so rungs 4 and
  5b are not `open` for want of a finding. They are `open` **on identity grounds**: like every
  legacy result they carry none of §5.1's required identities and cannot be scored without a rerun.
  Distinct from that, naming the *specific* M that §8 tests — destitution vs allocation contention
  vs satiation — before the measurement discriminates them would promote a hypothesis to a closed
  finding, the confirmation asymmetry ADR-0001 exists to prevent. Two different reasons; neither is
  "§40 reopened C3R."

Not a single line: #7 is a substrate prerequisite for generational claims, #8 a parallel
multi-settlement branch, #6 downstream of money, saving, production and income closure.

## 5. Substrates — two lanes

RulesetV1 cannot be the scientific substrate: it freezes an economy where starvation is impossible,
chain specialists never die, money is designated, and the **pure-consumer class** never earns. (Its 24
gatherers *do* have recurring income and are the dominant external buyers — the register is explicit
that the blocker is the consumer class and the absence of a gate proving final demand funded from
earnings, not that nobody earns.) It remains what it says it
is — the frozen baseline the *game* is built against, versioned forward as blockers clear.

- **Integration lane** — a common founding-band substrate. **Only results here count toward
  "civilization from scratch."**
- **Diagnostic lane** — per-rung substrates. They establish mechanisms and identify which scaffold
  holds up which result, but they never turn the capstone green.

A result may be `green(clean)` in the diagnostic lane and still `open` in the integration lane —
the lanes are separately keyed cells drawing on the same four statuses, never a fifth "red". That
gradient is what the board exists to show, without laundering an isolated result into civilization
realism.

### 5.1 The discipline that makes the diagnostic lane safe

Mis-attributing a number across substrates has already bitten this project twice, so prose care is
not enough:

1. **Every datum carries its full identity** — commit, resolved-config hash, envelope version,
   scaffold vector, detector version, seeds, horizon. **Never cite a bare number.** Substrates are
   minted as versioned, non-forgeable rulesets using the impl-79 machinery.
2. **Nest within an experiment family** — along an explicit dependency edge, a study's config
   differs from its parent's by *removals only*, never re-additions. (The known confusion came from
   a re-addition.) This does **not** apply between unrelated rungs: the rungs are not a single line,
   and demanding removal-only nesting across e.g. ABCT → Malthus → price convergence would suppress
   mechanisms the next study needs.
3. **Relevance is presumed until tested.** A scaffold is declared irrelevant only by a matched
   ablation or a pre-registered causal argument — before seeing the result.
4. **Suspected interactions get factorial arms**, never one-at-a-time removal. The register's own
   L1/L2 case is the proof: each lever alone sustains the chain; together they collapse it.
5. **Cross-substrate comparison is forbidden** unless the study declares a matched contrast.
   Transfers are **re-runs, not arguments**.

## 6. The assumption ledger

"Scaffold-free" cannot mean "no exogenous premises" — a founding band necessarily has bodies,
resources, needs. **A scaffold is an exogenous feature that supplies the response variable or
bypasses the causal path under test.** A resource stock is a boundary condition; a bread mint
replacing earned provisioning is a scaffold; a bank charter is a *treatment*.

RulesetV1's register is generalised into an **assumption ledger**, unified with the board so the two
cannot drift, in five numbered classes. **These numbers are load-bearing** — `CONTEXT.md`'s
`scaffolded` status is defined against class 4 (as mapped per claim, below) — so they are fixed, and
are *not* the register's own entry numbers (ten numbered 1–10, plus the inserted release blocker
2b), which are a different list:

1. Boundary conditions and founding endowments
2. Agent decision mechanisms
3. Exogenous institutions and treatments
4. **Outcome-bypassing scaffolds** — the only class that makes a rung `scaffolded`
5. Measurement definitions and realism omissions

**The class lives on the mapping, not on the entry.** Whether an assumption is an outcome-bypassing
scaffold is *relative to the causal path under test* — §6's own definition says "under test" — so the
same assumption takes different classes against different claims. Designated money is class 4 against
rung 1, whose response variable it supplies outright; against a credit-cycle study it is class 1, a
boundary condition the experiment is entitled to assume. Filing one global class per entry would
guarantee a mis-score on every cell that reads it the other way. So each entry maps to every cell it
bears on, and **the class is carried on that edge** — one entry, many classes, one per cell.

It needs a second, **engine-level** tier the current register does not have — including: **finite,
satiable want scales** (the bounded demand horizon diagnosed in §8); seeded recipe knowledge and the latent candidate pool;
`bread_is_staple` demand topology; the recurring child gold endowment; the hardcoded
Consumer/producer class boundary; the immortal surround as market anchor; and the fact that **era
thresholds and money-promotion floors are configured definitions, not emergent facts**.

## 7. The capstone

A founding band climbs **Forager → Capital** as an unscripted baseline trajectory, with interventions
studied first-class at every rung. **Credit → Modern are conditional rungs**: given the chartered
institution, the consequences follow by necessity — and fail to, without it. The requirement was
never "no exogenous institution"; it is **"no scripted outcome."**

**Two gaps, named rather than papered over.** The era model carries seven rungs — `Forager`,
`Barter`, `Money`, `Specialist`, `Capital`, `Credit`, `Modern` (`sim/src/era.rs:98-118`) — and §4.3
supplies a predicate for only some of them. **`Barter`** needs a sustained reciprocal-exchange
predicate the board does not have; row 8 cannot serve, being an explicitly parallel
multi-settlement price-convergence branch rather than a founding-band rung. **`Modern`** needs
fiat-as-marginal-medium; the only finance row is ABCT, which serves `Credit`. So a re-founded
detector does **not** yet cover the ladder end to end. Until each gap has a regularity with its own
matched control, those two rungs have **no scoreboard cell at all** and stay on their legacy
triggers — visibly outside the board, not silently inside it. If the UI wants a label for that,
`unscored` is a **presentation-only** word for "no cell exists here"; it is not a fifth claim
status and nothing stores it.

A single run is an existence witness, not robustness. The scientific capstone is a corpus-backed
trajectory suite with matched controls; one ladder run is kept as the public demonstration witness.

**The era detector is re-founded, not validated.** There is no ground truth to validate it against
except the rungs themselves, and it would actively mislead: its Capital trigger is *occupancy* (both
stages staffed) when the glossary already records occupancy-without-function as a real failure mode,
and its Money trigger is blind to emergent-vs-designated provenance. It becomes a **rendering of the
board's own measured predicates** — flow, not occupancy; provenance, not `is_some`. Scheduled when
the **integration-lane, emergent cell of rung #4** reaches `green(clean)` — not on any rung-wide
verdict, which §4.3 does not define, and not on a diagnostic or interventional green. Those are
real results but they are isolated or treatment-dependent, and re-founding the capstone on one
would let the era banner claim a civilization the integration lane never demonstrated.

## 8. Order of work

**This section owns global ordering.** Dated milestone records throughout the corpus — README status
blocks, `docs/engine-divergence.md` entries, the report's "next slice" lines, `c3r-keystone.md`'s
"next lever" — each close with what came next *for that arc*. Those are conclusions of their own
finding and are left standing unrewritten, as the record requires. **None of them sequences the
project**; where one appears to conflict with the order below, this section wins and the dated line
is history, not an instruction.

**First move, part 1 — the §40 measurement (already built).** Re-run the C3R.d cells under
observation on their **own producer-food-mint-free substrate** (impl-80 §2: *not* globally
mint-free — the surrounding population is unchanged, and the shorthand invites exactly the
over-general destitution prior the result then contradicts) and read the loss decomposition there. Bounded
verdict either way. **No new lever.** Pre-registered in §40, engine-side and obs-gated — days, not a
milestone. It discriminates destitution from allocation contention from already-provisioned satiation
*on the correct substrate*, and applies the project's own doctrine — diagnostics before interventions
— to the one place circumstance violated it.

**Part 1 has run (impl-80 / C3R.n, 2026-08-03).** It returned `MIXED_NO_MAJORITY` and
`CORRECTION_ABSENT` — see `report-emergence-and-its-limits.md` §41. Per its own §5.3 that bucket
**triggers part 2 below** — but that trigger is **conditional, not merely deferred**.
`CORRECTION_ABSENT` is **settled** as a fact about its own denominator (`N/unfilled`) — its bound
proves it cannot move — but it is **not** a verdict on §40: on §40's denominator
(`N/no_bid_posted`) the dominance reproduces here, 85.7–100%. See report §41. The **bucket** is what impl-81
re-reads, correcting a leaf defect (`NoGold` is returned before the already-provisioned check) that
makes the correction mass a lower bound.

**Part 2 is authorized only if impl-81 §5a returns `C3RN_BUCKET_CONFIRMED`.** impl-81 is the
governing pre-registration for that re-read, and its own §5a exists because the bucket can flip.
On any other outcome, what happens next is re-decided on the corrected numbers — not inherited
from the landed run. Reading this as a purely temporal hold, satisfied by any re-read reporting
anything, would start part 2 in violation of the registered spec.

**First move, part 2 — the source split (needs instrumentation; conditional).** Tracing consumption
and reproductive stock *by source* — earned income, retained production, founding endowment,
recurring mint, transfer, credit — is **not** available today and must not be described as built.
`SavingAllocationObs` records bid outcomes and phase deltas, not provenance; the source-aware
`AcquisitionLedger` is gated on `chain.acquisition_ledger || closure_active()` (plus a provenance
bread good), neither of which holds on `frontier_mortal_producers_saving()`. **Two** scenario paths
do activate it — `scenarios.rs:1194` sets the flag, and `frontier_closed_circulation()` reaches it
through `closure_active()` — and eight test bodies set the flag directly. So the instrumentation
exists and is reusable; it is only this substrate that lacks it; and even when active it merges cold-start stock with hearth mints under
`SeededMinted` and all purchases under `Bought`. So part 2 is a **milestone, not days**, and it runs
**only if part 1 fails to resolve the question** — cheapest asset first.

**Then** mint the board and ledger. **This is not documentation-only.** §5.1 requires resolved-config
hashes, non-forgeable versioned substrate constructors, and envelope/detector/scaffold identities —
machinery that exists today **only** for `ruleset_v1()`, and the historical diagnostic results do not
carry those identities at all. So this step is either (a) schema definition only, with existing
results admitted as unidentified legacy rows, or (b) a real build plus reruns to give them
identities. Pick (a) first; (b) is a milestone and must be budgeted as one.

**Then** the first mechanism build, assuming the measurement lands where the record points: a
**non-satiating want architecture** — ordinal, per-agent, open-tailed demand (Menger's
decreasing-intensity ladders, Mises's cash-balance demand), default-off through the normal pipeline.
This is mechanism realism, not a scaffold: the finite satiable scale is the unrealistic
simplification.

Roughly seven attempts across two substrates converge on it — C1 `WageMarketVacuous`, C1R, P1.5, C1N,
C1S, plus C3R.c and C3R.d. Their common wall is not an institution but the **want architecture**, and
it must be stated precisely, because the mechanism is selected off this diagnosis:

**Demand is not present-only — it is finite and satiates.** Forward-horizon wants do exist
(`Horizon::Next` "hold the medium" wants; the saving motive's four-unit `Next` block), and they do
work: C3R.d records **3–7 attributable saving purchases and 0–3 target assemblies**, and report §40
retracts the categorical reading that nothing reaches saving. What fails is that the ladder is
**bounded** — once fed, a worker exits; once provisioned, a holder will not price a costless surplus;
the fund tops out before it can finance reproduction. C1N is the confirming instance: the advance
clears where money cannot, but only where scarcity keeps need *recurring* — scarcity substituting
environmentally for a demand horizon that otherwise runs out. **The supply half of rung 5 works; the
demand half switches off** — not because it was never there, but because it terminates.

Its discharge tests already exist in the record: a satiated flour holder posts a computable ask on
the C3R.j base · a C1S worker renews ahead of need without scarcity sharpening · ledger entry 5
discharged with `perishable_decay_bps = 0` and demand still recurring.

**In parallel, as measurement only:** publish the M18 emergence baseline with its envelope, labelled
**isolated**. It is a 6–40 agent, 40-period, recipe-free corpus whose pinned rate is a regression
calibration, not a success threshold — it cannot by itself make the colony-scale money rung green.

## 9. Visualization

**This section supersedes the G9 hand-off.** `README.md` and `docs/engine-divergence.md` (the G8c-3
entry) named G9 — the graphical UI — as the next milestone and the explicit hand-off point. That was
the correct reading of the engine arc when written; it is not the sequence adopted here. §8 comes
first. Both documents now carry pointers here: the README retracts the claim in current voice, and
the divergence log — a dated record — keeps its original wording under an inline ⚠ marker.

Gated on realism. Inspectors and "why" traces **verify** and are investment — but they are **not**
free, and an earlier draft of this section said they were. The engine does not retain per-decision
reasons for a UI to drop: `RoleChoiceReason` is a private enum folded into per-run counters
(`sim/src/settlement/mod.rs:5669`), and `reservation_ask_for_money` collapses `AskOutcome` to
`Option<Gold>` inside the engine (`econ/src/agent.rs:597`), with the detail kept only in the armed
flour census. A per-agent, per-tick "why" inspector therefore needs **engine-side retention and
exposure scoped as its own work**, not a presentation layer over data that already exists.

Rendering, player commands and save/replay UX **present**, and wait for the rung they would display
to be earned. The colony builder is sequenced, not abandoned.
