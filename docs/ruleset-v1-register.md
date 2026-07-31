# `RulesetV1` — the register of liabilities and composition hazards

Ships with `RulesetV1` (`sim/src/settlement/ruleset.rs`, `RULESET_V1_VERSION = 1`).

This is a **work list, not an alibi**. Every entry states what v1 knowingly carries, the
evidence for it, and a **testable removal condition** — the thing that must be true before the
entry can be struck, in a form a future milestone can actually check. Entries are named for
*liabilities and hazards* because the last one is a future composition interaction rather than
an active scaffold.

`RulesetV1` is a **product-integration baseline**: a versioned, frozen configuration the game's
plumbing can be built and tested against. It is **not** a release-ready product economy. The
`sim/tests/ruleset_v1.rs` §6 gate certifies that the production chain **composes and runs** on
it — nothing more (see blocker 2b).

**Three release blockers**, labelled below: **mortality (1)**, **emergent money (2)**, and
**buyer income (2b)**. Entries: ten numbered 1–10, plus the inserted release blocker 2b.

---

## 1. Mortality is old-age-only and lineage-only; famine can kill nobody — **RELEASE BLOCKER**

`hunger_critical = need_max + 1` is inherited from `frontier()` (`mod.rs:3727`) and never
enabled on this line — only the cultivation branch turns it on (`scenarios.rs:1136`). A
colonist with `lifespan = None` is never age-removed (`demography.rs:992`), and only lineage
members are given lifespans. So the 44 consumers, the 24 gatherers, **and** the chain roles are
immortal: **starvation is unreachable colony-wide**, and `mortal_chain_producers = false`.

**Do not build survival mechanics against this baseline.** A hunger *bound* asserted over v1 is
vacuous — hunger clamps at `need_max` and nothing dies of it.

*Why shipped:* the entire C3R arc (a–m) established that the mortal chain collapses on a
`HolderWithoutAsk` phantom-seller wall and that no tried lever sustains it. The alternative is
knowingly shipping the collapse.

*Removal condition (testable):* the `HolderWithoutAsk` root cause fixed, then a `v2` mint whose
config has **reachable starvation** (`dynamics.hunger_critical <= dynamics.need_max`) **and**
intended lifespan coverage (every colonist class the design means to be mortal actually carries
a lifespan), passing a §6-equivalent gate.

## 2. Money is designated GOLD, not emergent — **RELEASE BLOCKER**

`barter = None` plus seeded gold endowments (`scenarios.rs:283-315`), in a project whose
constitution is Mengerian emergence. Arguably the largest scaffold here.

*Removal condition (testable):* the L2 fix composed onto the coemergent branch
(`frontier_coemergent` → `_strong` → `_strong_originary` → `_strong_entrepreneurial`) **and**
that composition passing a §6-equivalent viability gate — **emergence plus viability**, not
composition alone.

## 2b. Buyers have no recurring income; wage labor is off — **RELEASE BLOCKER**

v1 runs on seeded gold endowments and mints. A colony can satisfy every §6 predicate —
conserved production, staffed stages, one early capital build, persistent unmet wants — while
buyers never *earn*. The integration spec names this exactly: without the buyer-income loop it
is a **subsidy-bound colony, not a market economy**
(`spec-civ-game-integration.md:45-49`). `wage_labor = false` on this base.

This is why the §6 gate is named the **chain-integration viability gate**, and why its demand
predicate is honestly called *want-side liveness* rather than fulfilled market demand.

*Removal condition (testable):* the C1–C4 circular-flow work landed, then a §6-equivalent gate
that measures **fulfilled** demand — non-lineage buyers paying for chain output out of *earned*
income — rather than want-side liveness.

## 3. `producer_subsistence = 4` — a pre-market producer floor, in both staple and WOOD

Minted before the market each tick (`phases.rs:948-1010`), so a producer's money
frees entirely for recipe inputs. Honestly a household subsistence garden — which the code
comment already calls it — but a **mint**.

*Removal condition (testable):* a `v2` with `producer_subsistence = 0` (or the floor replaced by
own labor) that still passes the §6 gate.

## 4. Demographic hearth mints

The lineage `food_provision` / `wood_provision` hearth (`demography.rs:1080-1135`) provisions
every living lineage member each econ tick. Conserved and accounted (booked to
`report.endowment`), but a source the colony does not produce.

*Removal condition (testable):* a `v2` whose households carry `food_provision == 0` and
`wood_provision == 0`, still passing the §6 gate.

## 5. `perishable_decay_bps = 1_500` — a satiation patch, not a spoilage model

Satiated holders' staple/grain hoards decay so hunger recurs and the holder re-enters the
market, keeping demand (and the chain) running. It exists to defeat money-demand satiation, not
to model spoilage.

*Removal condition (testable):* a `v2` with `perishable_decay_bps = 0` that still passes the §6
gate — i.e. recurring demand comes from somewhere real.

## 6. Cold-start seeding

`latent_flour_seed = 12`, `bread_buffer = 8`, `consumer_staple_buffer = 2`
(`scenarios.rs:299-301`), `wood_buffer = 48`, and `consumer_wood_buffer = 1`, plus the
latent candidate pool and seeded tools. The chain's **bootstrap** is assisted; its
**operation** is not. The WOOD stocks are endowments too (`mod.rs:14882`), including
enough producer-side WOOD to cover the initial `tool_build_wood = 6` cost.

*Removal condition (testable):* a `v2` with all five stock buffers at `0` that still passes
the §6 gate (the chain prices and staffs itself from a cold start).

## 7. `subsistence_on_grain = true` — load-bearing, and coupled to entry 10

Raw grain is a directly-edible subsistence floor, so the roundabout bread chain is optional
specialization on top of it. Load-bearing given the L1/L2 interaction: L1 is
`retire_food_mints` **plus** `subsistence_on_grain = false`, and L1+L2 collapses.

*Removal condition (testable):* resolved together with entry 10 — a `v2` that turns it off
without composing L1 onto L2, passing the §6 gate.

## 8. `per_agent_capital = false` — the superseded capital planner

v1 retains the S7 settlement-level capital planner with the cardinal payback test
(`mod.rs:1671-1687`) that S10's ordinal, per-agent flagship superseded. S10's choice is proven
on the *coemergent* branch, not on this base.

*Removal condition (testable):* `per_agent_capital = true` composed on this base (or its
successor) passing the §6 gate, in a `v2` mint.

## 9. The L2 correction is an optimistic appraisal proxy, not an executable quote

`stale_input_price_fix` values a recipe input at the minimum non-self holder **reservation
ask** (`mod.rs:10568-10590`). That is a fresh, deterministic appraisal proxy — **not a
guaranteed clearing price**: it has no ordering guarantee against a live ask, and a candidate
can adopt against a price the book would not currently honour. It is the right fix for the
frozen-realized-price bug (v1's one delta) and it is still a proxy.

*Removal condition (testable):* an **executable top-of-book read** replacing the reservation
proxy, passing the §6 gate. Note the constraint that produced the proxy: the live order book
(`Society::reservations` / `live_quotes`) is **not** serialized by `canonical_bytes`, so a
digested flag may not steer role choice by it — an executable read must first join the
determinism surface.

## 10. The L1/L2 composition hazard — `retire_food_mints` on top of v1 COLLAPSES the chain

**The single most important thing to know before editing this ruleset.** C3R.h cut 2 measured
`EITHER_SUFFICES` with a real negative interaction (`baker_roundtrip_2x2.rs:3-26`):

| arm | result |
|---|---|
| base | bakers collapse (`living_bakers = 0`) |
| **L2** (`stale_input_price_fix`, = v1's delta) | 9 bakers, ~12,000 loaves, bread **eaten**, baker class gold-lean but solvent |
| **L1** (`retire_food_mints` + raw-grain subsistence off) | 3 bakers, ~4,000 loaves, bread **sells** (round trip cash-positive) |
| **L1 + L2** | **COLLAPSES** — `living_bakers = 0`, 27 loaves |

A future `v2` that adopts `retire_food_mints` on top of v1 destroys the economy. This is a
future *interaction*, not an active scaffold — it is registered so it cannot be rediscovered
the hard way.

*Removal condition (testable):* the mechanism behind the negative interaction identified and
fixed, then an L1+L2 arm passing the §6 gate on all five seeds.

---

## The freeze, and what it does not cover

`RulesetV1` freezes **resolved configuration identity plus sampled behaviour**. It does **not**
freeze interpreter semantics: a rule-body change in `phases.rs` / `econ/` is caught only where a
sampled seed and checkpoint actually diverge, so untested seeds, divergence that later
reconverges, and telemetry excluded from `canonical_bytes` all escape. The product lane is a
strong regression sentinel, not a proof.

**Therefore: any intentional behaviour-affecting rule or content edit reachable by v1 requires a
`v2` — even if no golden moves.**

`ruleset_v1()` never changes once landed, and **product goldens are immutable under a given
version**: a moved product golden is either a bug to revert or a `v2` mint, never a
regeneration.

---

## Build notes — three spec deviations, reported rather than worked around

**§10 size budget: OVERRUN, reported.** The soft budget is ≤800 authored non-fixture lines in
new files. Actual: `sim/src/settlement/ruleset.rs` 307 + `sim/tests/ruleset_v1.rs` 905 = 1,212.
§10 says an overrun is a **stop-and-report, never a reason to thin a guard or drop a
predicate**, so this is the report and nothing was thinned. Where it went: the ~200-value
resolved literal (§3 requires it self-contained), the AC7 exhaustive destructure of *both*
`SettlementConfig` and `ChainConfig` (~200 lines of field bindings that exist so a future flag
is a compile error), and the §6 gate with its per-seed evidence table.

**§6 criterion 3: divergence is measured on behaviour, not on the two-arm digest.** §6 words
criterion 3 as "the paired runs **diverge** (digest inequality at horizon)". In the required
tagged-v1 versus unversioned-control pairing, that comparison is vacuous as behavioural evidence:
§8 makes the v1 arm emit digest tag 38 while §6 makes the control unset the version, so
`arm.digest != ctl.digest` holds before either economy takes a tick and a behaviourally **inert**
`stale_input_price_fix` would still pass it. A third, untagged-v1 arm could make a full-state digest
comparison meaningful; the permanent gate instead uses a targeted **behaviour tuple** (window
miller/baker floors, window flour and bread produced, window baker-gold floor, tools built,
acquired-tool actors, window flour gold spent), which an inert flag collapses to equality. It
separates on all five seeds — including seed 3, where both arms pass the composite (flour 2499 vs
2505, bread 1434 vs 1440, baker gold 12 vs 8, flour gold spent 478 vs 514). The substance of
criterion 3 — the paired economies diverge, with nonzero L2 appraisal attempts — is implemented;
the measurement is deliberately narrower than a third-arm full-state digest, and the call site
records why.

**§9 struct-literal count: six, not one.** §9 calls `viable()` "the only full
`SettlementConfig` struct literal in the workspace". It is not: adding `ruleset_version` forced
`ruleset_version: None` into six literals in `sim/src/settlement/mod.rs` — `viable()`,
`grain_flour_bread_chain()`, `research_control()`, `emergent_chain_control()`,
`barter_camp_control()`, and `frontier()`. All six are inside the file the lock already permits,
every addition is `None` (so no existing byte stream and no existing default moves), and no
other value was touched. Recorded here so a later auditor comparing the diff against §9's
parenthetical does not read the five extras as a lock breach.
