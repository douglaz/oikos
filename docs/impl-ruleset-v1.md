# impl-79 — `RulesetV1`: a named, versioned **product-integration baseline**

Status (spec): **v2.1 — dual review + dual confirm pass folded. BUILD-READY.**

Not an experiment, and **not a release-ready product economy**. A versioned, frozen configuration
that the game's plumbing can be *built and tested against*, with a policy for how it changes and an
explicit register of what it knowingly carries.

---

## −0. Dual-review fold (AUTHORITATIVE)

Both reviews returned **NEEDS-REVISION** and converged: the milestone is sound, but v1 as drafted
**did not actually freeze anything** and **could goldenize a deterministic failure**.

| # | Correction |
|---|---|
| 1 | **The freeze guaranteed drift.** `ruleset_v1()` derived from `frontier_capital()` while AC2 compared it against the *current* `frontier_capital()` — an upstream edit moves both sides and the test still passes. v1 is now a **self-contained resolved snapshot** calling no `frontier_*` constructor; "base + delta" is retained as **mint-time provenance only** (§4). A caller must also not be able to mutate a `SettlementConfig` while retaining version 1 — generation rejects any version-tagged config unequal to the pinned snapshot. |
| 2 | **The version could not reach the digest under the file lock.** `canonical_bytes()` sees `Settlement`, not the input config (`digest.rs:13-18`), and both runtime constructors that would carry the version live in `generation.rs` (`:1284`, `:1691`), which v1 forbade. `generation.rs` is added to the lock for the version-carry only. |
| 3 | **THE EXACT v1 CONFIG HAS NEVER BEEN RUN.** The `frontier_capital()` headline tests use **seed 1** (`producible_capital.rs:191-230`); C3R's five-seed L2 evidence runs on a materially altered mortality-derived config with the mortal flags re-disabled (`baker_roundtrip_2x2.rs:75-106`), which is *close to* but **not** `frontier_capital()`. So all seven original acceptance criteria could pass on an economy nobody verified functions — "determined before any run" in policy form, and digest goldens would **freeze a deterministic collapse**. A multi-seed semantic viability gate now runs **before** any golden is minted (§6), and **its failure blocks v1 rather than becoming the new expected golden.** |
| 4 | **"Most-composed configuration that demonstrably functions" was false.** The chart omitted the flagship branch: `frontier_coemergent()` → `_strong` (S9, money genuinely emerges) → `_strong_originary` (S10) → `_strong_entrepreneurial` (S11) is *more* composed. Corrected in §4, with the deferral reasons stated. "Demonstrably functions" also belongs to **base + delta**, not the base — base-without-fix collapses the baker class. |
| 5 | **Register item 1 was materially false**, and this is the honesty defect the review was asked to hunt. v1's real mortality model: **old-age death for lineage members ONLY**, and **starvation disabled colony-wide** (`hunger_critical = need_max + 1` inherited and never enabled on this line; only the cultivation branch turns it on, `scenarios.rs:1136`). A colonist with `lifespan = None` is never age-removed (`demography.rs:992`), and only lineage members get lifespans — so the 44 consumers and 24 gatherers are immortal too, not just the chain roles. Written as drafted, a team could build survival mechanics on a config where **famine cannot kill anyone**. |
| 6 | **The L1/L2 negative interaction was omitted.** C3R.h cut-2 measured `EITHER_SUFFICES`: L2 alone sustains (9 bakers, ~12,000 loaves, bread **eaten**, baker class gold-lean but solvent, floors ~10-220); L1 alone sustains *and* makes bread **sell** cash-positive; **L1+L2 COLLAPSES** (`living_bakers = 0`, 27 loaves) — `baker_roundtrip_2x2.rs:3-26`. Recorded in §4 and the register as a **v2 hazard**: composing `retire_food_mints` onto v1 destroys the economy. |
| 7 | **The §2 claim overreached.** This does not "implement §4.4" — replay additionally requires the engine schema version, content hash, command log, save, and migration, all absent. It **establishes one prerequisite**: ruleset identity. Also, the digest *commits to* the version but its FNV hash does not *expose* it, so a readable accessor is required. |
| 8 | **AC7 was undefined and self-contradictory.** The chosen base deliberately enables mechanisms still documented as experimental (`perishable_decay_bps`, `recurring_motive`, `project_input_bids`), so "no experiment gate active" is false by construction. Replaced with an **enumerated** diagnostic-only/excluded-lever list, asserted via an exhaustive destructure so a future flag forces a decision rather than silently escaping. |
| 9 | `entrepreneurial_forecasts` moves from the register to **exclusions** — an absent mechanism is not shipped scaffolding — reworded from "unproven either way" to *not established as a correction, and not composed on this base*. `flour_census_armed` is not a config flag (a test-API runtime arm) and is struck from the exclusion table. `ChainConfig` has **140** fields, not 139. The `recurring_motive` / `project_input_bids` cite is `scenarios.rs:291-292`. |

### −0.10 Confirm-pass fold (v2.1 — AUTHORITATIVE)

Both confirm passes returned **NEEDS-REVISION**. Every mechanism claim in v2 checked out against the
code (tag 38 free; `None` emits genuinely zero bytes since the digest is direct concatenation, not
outer length-framed blocks; `PartialEq` already derived; the generation rejection breaks no existing
caller). What remained were defects that would either stall the build loop or reopen the hole this
revision exists to close.

| # | Correction |
|---|---|
| 1 | **THE SAME FAILURE CLASS RECURRED ONE LEVEL UP.** §6 said "predeclared multi-seed set" and "a declared floor" — and then declared **neither**. Handed to an automated build loop, that means running v1 first and choosing seeds and floors that pass: *"determined before any run"* reappearing at the **semantic** level, inside the section written to prevent it at the byte level. All gate constants are now **frozen in this spec, before the first run** (§6), taking their values from `baker_roundtrip_2x2.rs:31-40` — chosen for C3R.h before RulesetV1 existed, so they cannot have been tuned to this result. |
| 2 | **The matched control would have false-failed a sound economy.** "Fix-off fails and fix-on passes on every seed" is wrong: **seed 3's base arm already functions**, and the landed test explicitly declines to assert base-fails per seed for exactly this reason (`baker_roundtrip_2x2.rs:369-371`). The control is also now a **copy of the frozen snapshot with only the flag flipped** — not a fresh call to a live constructor, which would drift. |
| 3 | **The freeze overclaimed.** v1 freezes **resolved configuration identity plus *sampled* behaviour** — not interpreter semantics. A product golden catches a rule-body change only where a sampled seed/checkpoint diverges; it misses untested seeds, divergence that later reconverges, and telemetry deliberately excluded from canonical bytes. Stated in §3, with the rule that **any intentional behaviour-affecting edit reachable by v1 requires a v2 — even if no golden moves.** |
| 4 | **A configuration hole:** `ContentSet`'s registry, ids, and recipes are **private**, so the snapshot *cannot* be fully literal — it must call `ContentSet::grain_flour_bread()` (`content.rs:133-181`). If both the snapshot and its comparison literal call it, **content drift moves both and the pin passes.** Named as the sole subordinate-constructor exception, with its resolved goods and recipes **independently pinned**. |
| 5 | **The literal is a ~200-value typo trap** accumulated across four constructor layers; a transcription slip ships a *different economy* and the pin then faithfully freezes the typo. A **mint-time provenance audit** is added. It does not reintroduce the v1 drift defect, because the two tests fail in **opposite patterns**: pin alone fails ⇒ v1 changed; provenance alone fails ⇒ upstream drifted. Diagnostic, not circular. |
| 6 | **The gate could pass a broken economy in a nameable way:** seeded gold + immortal staff + one early capital build + persistent unmet wants + conserved production satisfies the prose while **buyers have no recurring income**. The integration spec says that without the buyer-income loop this is a *subsidy-bound colony, not a market economy* (`spec-civ-game-integration.md:45-49`), and wage labor is off in this base. **A third release blocker is added**, and the gate is renamed the **chain-integration viability gate** — not proof that "the economy functions." Predicate names are corrected to what they measure: *bounded-horizon liquidity*, not permanent solvency; *want-side liveness*, not fulfilled market demand. |
| 7 | **§9 contradicted §8.** The lock permitted `digest.rs` edits for "tag 38 only," but adding a field to `Settlement` **forces** an edit to the `digest_coverage_settlement` destructure or the crate will not compile — the guard's whole purpose. Widened. The guard cite is corrected to **`digest.rs:2094`** (the `Settlement` guard); `2496-2545` is the ChainConfig NOT-DIGESTED list. |
| 8 | **AC7 must destructure BOTH `SettlementConfig` and `ChainConfig`** — `closed_circulation` is a *top-level* field, so a chain-only guard cannot classify it. |
| 9 | The generation rejection must sit at the **top of `generate`, ahead of the finance early return** (`generation.rs:25-26`), or a tagged finance config skips the check. |
| 10 | Register: **+ the L2 optimistic reservation-price proxy** (an appraisal proxy, not an executable quote); removal conditions made **testable**; item 1 requires *reachable starvation and intended lifespan coverage*, item 2 requires *emergence plus viability*, not composition alone. Renamed to cover **liabilities and composition hazards**, since the L1/L2 entry is a future interaction rather than an active scaffold. Item 6's cite corrected to `scenarios.rs:299-301` (`mod.rs:3590-3610` sets `bread_buffer = 64`, not 8). |
| 11 | Size budget is **soft** (≤800 authored non-fixture lines) — the literal plus a two-struct exhaustive destructure plus the gate plausibly exceeds 600. Budget overrun is a **stop-and-report**, never a reason to thin a guard. |

---

## 1. The problem, in numbers

`ChainConfig` carries **55 boolean flags** across **140 fields**; `scenarios.rs` defines **67**
`frontier_*` constructors; `gates.rs` holds **31** runtime composition predicates. Nothing answers:
which configuration *is* the game, which fixes are normative, which mechanisms are mutually coherent,
which old behaviour must stay reproducible but stop being default.

The goldens are a **research** contract — *"did this experiment change?"* — and they have begun to
fossilize known-wrong behaviour: `stale_input_price_fix` is default-off with the in-code
justification *"so existing runs keep the prior realized-price path byte-for-byte"* (`mod.rs:1708`),
though C3R.h proved the stale appraisal collapses the baker class.

## 2. What this establishes (narrowed)

`game-spec.md` §4.4 prescribes a versioning policy that was never built — *"balance patches and bug
fixes bump the schema version and break replay compatibility deliberately."* This milestone
**establishes one prerequisite of it: ruleset identity.** It does **not** deliver replay: that also
needs the engine schema version, content hash, command log, save format, and migration, none of which
exist (`spec-civ-game-integration.md` §5.2/§5.4).

What it does settle is that adopting a *proven bug fix* into the product baseline is the rule the
constitution already states, not a new policy.

## 3. What `RulesetV1` is

```rust
pub const RULESET_V1_VERSION: u32 = 1;
pub fn ruleset_v1() -> SettlementConfig;   // a RESOLVED, SELF-CONTAINED snapshot
```

**Self-contained**: it calls no `frontier_*` constructor and no mutable default. Every field is
written out, with **exactly one permitted exception**: `ContentSet::grain_flour_bread()`
(`content.rs:133-181`), whose registry, ids, and recipes are private and cannot be written literally.
Because that constructor is shared, **content drift would move the snapshot and its comparison
literal together and the pin would still pass** — so v1 *independently pins* the resolved good
entries and full recipes it yields.

**What the freeze does and does not cover.** v1 freezes **resolved configuration identity plus
sampled behaviour**. It does **not** freeze interpreter semantics: a rule-body change in
`phases.rs`/`econ/` is caught only where a sampled seed and checkpoint actually diverge, so untested
seeds, divergence that later reconverges, and telemetry excluded from `canonical_bytes` all escape.
The product lane is a strong regression sentinel, not a proof.

**Therefore:** *any intentional behaviour-affecting rule or content edit reachable by v1 requires a
`v2` — even if no golden moves.* Exhaustive enforcement needs the deferred engine-schema and
content-hash identity work (§7 non-goals).

**Frozen**: once landed, `ruleset_v1()` never changes. A product-economy change mints
`ruleset_v2()` and bumps the version; it does not mutate v1.

**Non-forgeable**: generation rejects a version-tagged config that is not equal to the pinned
snapshot, so a caller cannot mutate `SettlementConfig` and keep the v1 label.

## 4. Provenance: base and delta (mint-time only, not a runtime derivation)

**Provenance base: `frontier_capital()`** — the final constructor before the mortality branch
(`scenarios.rs:363-403`).

It is **not** the most-composed configuration in the repo. The flagship branch —
`frontier_coemergent()` → `_strong` (S9, money genuinely *emerges* under the strong Menger bar) →
`_strong_originary` (S10) → `_strong_entrepreneurial` (S11) — is more composed. It is deferred for
three stated reasons: it changes the money regime, subsidy levels, roster scale, and capital
parameters at once; it deliberately defers provisioning-at-scale (`scenarios.rs:561-562`); and the L2
fix has never been run under emergence. **v1 is therefore the most-composed *designated-money*
predecessor of the C3R branch — not the project's most advanced economy.**

**Delta: one flag.**

| Flag | v1 | Evidence |
|---|---|---|
| `stale_input_price_fix` | **`true`** | C3R.h: off, role-choice values a recipe input at a frozen last-trade price with no recency gate and the baker class collapses; on, the chain staffs and sustains. Off is a **bug**; §4.4 says bug fixes bump the version. |

`recurring_motive` and `project_input_bids` are already `true` in the base (`scenarios.rs:291-292`).

**⚠ v2 HAZARD — the L1/L2 negative interaction.** C3R.h cut-2 measured `EITHER_SUFFICES` with a real
negative interaction (`baker_roundtrip_2x2.rs:3-26`): L2 alone sustains (bread **eaten**, baker class
gold-lean but solvent); L1 (`retire_food_mints` + raw-grain subsistence) alone *also* sustains and
makes bread **sell** cash-positive; **L1 + L2 together COLLAPSE** the chain. Any future v2 that adopts
`retire_food_mints` on top of v1 destroys the economy. This is the single most important thing to
know before editing this ruleset.

**Exclusions:**

| Flag | v1 | Why |
|---|---|---|
| `entrepreneurial_forecasts` | `false` | Not established as a correction, and not composed on this base. An absent mechanism, not shipped scaffolding. |
| `satiated_surplus_ask_at` | `None` | C3R.k measured it causally effective and **insufficient**; C3R.m found no supporting bid-side evidence. A research lever. |
| `per_agent_capital` | `false` | S10's ordinal capital choice is proven on the *coemergent* branch, not on this base. (Its consequence — the global planner — is registered, §5.) |
| `birth_stock_saving`, `closed_circulation`, `saving_allocation_obs`, and every other research/observation gate | `false` | Instruments. Enumerated explicitly in the AC7 list, not by a vague predicate. |
| `mortal_chain_producers` | `false` | §5 item 1 — the largest known gap, and a **release blocker**. |

## 5. The register — liabilities and composition hazards v1 ships knowingly

`docs/ruleset-v1-register.md` ships with v1. Each entry states its evidence **and a testable removal
condition**, so the register is a work list, not an alibi. (Named for *liabilities and hazards*
because the last entry is a future interaction rather than an active scaffold.)

**Three release blockers**, labelled as such: mortality (1), emergent money (2), and buyer income (2b).

1. **Mortality is old-age-only and lineage-only; famine can kill nobody.** `hunger_critical =
   need_max + 1` is inherited and never enabled on this line (only `scenarios.rs:1136`, the
   cultivation branch, turns it on). A colonist with `lifespan = None` is never age-removed
   (`demography.rs:992`) and only lineage members get lifespans — so the 44 consumers, 24 gatherers,
   **and** the chain roles are immortal. **Do not build survival mechanics against this baseline.**
   *Why shipped:* the entire C3R arc (a–m) established the mortal chain collapses on a
   `HolderWithoutAsk` phantom-seller wall and that no tried lever sustains it; the alternative is
   knowingly shipping the collapse. *Removal condition:* the `HolderWithoutAsk` root cause, then a
   v2 mint. **Release blocker.**
2. **Money is designated GOLD, not emergent** (`barter = None` + seeded gold endowments,
   `scenarios.rs:283-315`) — in a project whose constitution is Mengerian emergence. Arguably the
   largest scaffold here. *Removal condition:* the L2 fix composed onto the coemergent branch **and**
   that composition passing a §6-equivalent viability gate — emergence *plus* viability, not
   composition alone. **Release blocker.**

2b. **Buyers have no recurring income; wage labor is off on this base.** v1 runs on seeded gold
   endowments and mints. A colony can satisfy every §6 predicate — conserved production, staffed
   stages, one early capital build, persistent unmet wants — while buyers never earn. The integration
   spec names this exactly: without the buyer-income loop it is a **subsidy-bound colony, not a
   market economy** (`spec-civ-game-integration.md:45-49`). *Removal condition:* the C1–C4
   circular-flow work, then a §6-equivalent gate that measures *fulfilled* demand rather than
   want-side liveness. **Release blocker.**
3. **`producer_subsistence = 4`** mints a producer floor **in both staple and WOOD** before the
   market (`phases.rs:944-956`, `:990-1010`). Honestly a household subsistence garden — which the
   code comment already calls it — but a mint.
4. **Demographic hearth mints** — the lineage `food_provision` / `wood_provision` hearth
   (`demography.rs:1080-1135`).
5. **`perishable_decay_bps = 1_500`** makes satiated holders' stock decay so demand recurs. A patch
   for money-demand satiation, not a spoilage model.
6. **Cold-start seeding** — `latent_flour_seed = 12`, `bread_buffer = 8`,
   `consumer_staple_buffer = 2` (`scenarios.rs:299-301`), plus latent candidates and tools. The
   chain's *bootstrap* is assisted; its *operation* is not.
7. **`subsistence_on_grain = true`** — load-bearing given the L1/L2 interaction (§4).
8. **`per_agent_capital = false`** retains the S7 settlement-level capital planner with the cardinal
   payback test that S10's ordinal flagship superseded (`mod.rs:1671-1687`).
9. **The L2 correction is an optimistic appraisal proxy, not an executable quote.**
   `stale_input_price_fix` values a recipe input at the minimum non-self holder *reservation ask*
   (`mod.rs:10547-10562`) — a fresh, deterministic appraisal proxy, **not a guaranteed clearing
   price**. It is the right fix for the frozen-price bug and it is still a proxy. *Removal
   condition:* an executable top-of-book read.
10. **The L1/L2 composition hazard** (§4) — a future interaction, not an active scaffold:
   `retire_food_mints` composed onto v1 **collapses** the chain.

## 6. The chain-integration viability gate — constants FROZEN HERE, before any run

**Rationale:** the exact v1 config has never been run (§−0.3). Minting a digest golden first would
freeze whatever it does, including a collapse.

**This is a chain-integration gate, not proof that "the economy functions."** It certifies the
production chain composes and runs on this config. It does **not** certify a market economy — see
release blocker 2b (§5).

**Constants, frozen in this spec.** Taken from `baker_roundtrip_2x2.rs:31-40`, chosen for C3R.h
*before* RulesetV1 existed and therefore not tunable to this result. The build **may not change
them**; a gate failure is a stop-and-report.

```
SEEDS          = [3, 7, 11, 19, 23]
HORIZON        = 2_400 ticks
FINAL_WINDOW   = 160
PRODUCE_FLOOR  = 300 loaves per seed per final window
```

| Predicate | Requirement | Named honestly as |
|---|---|---|
| Conservation | physical and money conservation **every tick** | exact |
| Chain liveness | a living Miller **and** Baker throughout the final window | window-based, not point-sampled |
| Operation | final-window flour production `> 0`; bread production `≥ PRODUCE_FLOOR` | mints are booked to `report.endowment`, **not** `produced_of`, so a hearth cannot fake the floor |
| Liquidity | baker-class gold `> 0` through the final window | **bounded-horizon liquidity**, not permanent solvency |
| Capital | `tools_built() > 0` and ≥1 acquired-tool actor | exercised, not merely possible |
| Demand | `nonlineage_survivors > 0` **and** final-window `flour_gold_spent > 0` | **want-side liveness**, not fulfilled market demand. Bread *sales* are explicitly NOT the predicate — under L2 bread is the eaten staple and the round trip is cash-negative, so a zero-sales seed would false-fail. |

**Matched control.** A copy of the **frozen snapshot** with only `stale_input_price_fix = false` and
the version unset — *not* a fresh call to a live constructor, which would drift. The comparison
passes iff:

1. v1 passes the composite on **every** seed, **and**
2. the control fails the composite on **at least one** seed — **not** per-seed fail→pass:
   **seed 3's base arm already functions**, and the landed test declines to assert otherwise
   (`baker_roundtrip_2x2.rs:369-371`), so a per-seed rule would false-fail a sound v1, **and**
3. the paired runs **diverge** (digest inequality at horizon) with nonzero L2 appraisal attempts —
   the cheap proof the corrected branch is genuinely exercised on *this* config.

**If the gate fails, v1 is blocked. The failure must NOT be converted into the expected golden**, and
no predicate may be weakened to make it pass.

**The gate ships as a permanent test** in `sim/tests/ruleset_v1.rs`, not a one-off pre-mint check.
The §7 immutability policy is unenforceable by construction — any golden *can* be regenerated and
committed — so the persistent gate is the only mechanical teeth behind it.

## 7. Goldens: two lanes, one hard gate, one policy

- **NEW product lane** — one consolidated fixture under `sim/tests/goldens/product/`, pinning
  digests **on the §6 gate seed set at the §6 gate horizon** (2,400). Anything shorter lets an
  interpreter change that diverges late escape the byte pin entirely. This is the sole byte pin on
  the fix-ON code path — every existing golden pins fix-OFF configs — so it must be multi-seed.
- **Research lane — UNCHANGED.** Every existing golden, M-series included, **byte-identical**.
- **Hard gate:** if any existing golden moves, the milestone is wrong. Do not regenerate one.
- **Immutability policy (new):** **product goldens are immutable under a given version.** A moved
  product golden is either a bug to revert or a `v2` mint — **never a regeneration.** Without this
  sentence the freeze is one regeneration away from fiction.

## 8. Determinism

The version is carried `Option<RulesetVersion>` from config into `Settlement` and emitted **ON-only**
under the next free digest tag (**38**; 1–37 are taken), outside the satiated-surplus conditional.
`None` emits **zero bytes**, so no existing stream moves — the exhaustive-destructure guard
(`digest.rs:2496-2545`) will force the new field to be classified. The FNV digest *commits to* the
version but does not expose it, so a **readable accessor** ships alongside.

## 9. File lock

**Create:** `sim/src/settlement/ruleset.rs`, `docs/ruleset-v1-register.md`,
`sim/tests/ruleset_v1.rs`, `sim/tests/goldens/product/…`

**May modify:** `sim/src/settlement/mod.rs` (re-export, the version field, the accessor,
the `viable()` initializer — the only full `SettlementConfig` struct literal in the workspace),
`sim/src/settlement/digest.rs` (**the tag-38 emission AND the corresponding
`digest_coverage_settlement` classification at `digest.rs:2094`** — adding the field *forces* that
edit or the crate will not compile), `sim/src/settlement/generation.rs` (**the version-carry copy and
the mismatch rejection only — placed at the top of `generate`, ahead of the finance early return at
`generation.rs:25-26`**, or a tagged finance config skips the check), `sim/src/lib.rs` (re-export).

**Must NOT modify:** anything under `econ/`, `life/`, `world/`; any existing golden outside the new
`product/` subdirectory; `sim/src/settlement/scenarios.rs`; `sim/src/settlement/gates.rs`; any
existing default; any existing test.

## 10. Size budget

**Soft:** ≤800 authored non-fixture lines in new files, excluding golden data and carrier plumbing.
The literal snapshot plus a two-struct exhaustive destructure plus the gate plausibly runs long.
**Overrun is a stop-and-report, never a reason to thin a guard or drop a predicate.**

## 11. Acceptance criteria

1. `ruleset_v1()` is a **self-contained resolved snapshot** calling no `frontier_*` constructor;
   `RULESET_V1_VERSION == 1`.
2. A **frozen-value pin** asserts it equals a written-out literal config (or a pinned
   canonical-config hash), so upstream constructor drift **fails loudly** instead of flowing through.
3. Generation **rejects** a version-tagged config unequal to the pinned snapshot.
4. **The §6 viability gate passes on the exact frozen v1** — multi-seed, long-horizon — *before* any
   product golden is minted.
5. The version reaches the digest (tag 38, ON-only, `None` = zero bytes) and is readable via an
   accessor.
6. **Every existing golden byte-identical**, M-series included; full suite green; clippy/fmt clean.
7. An **enumerated** assertion — via exhaustive destructure of **both `SettlementConfig` and
   `ChainConfig`** with an explicit whitelist — that every diagnostic-only flag and excluded research
   lever is off in `ruleset_v1()`. Both structs are required: `closed_circulation` is a *top-level*
   field, so a chain-only guard cannot classify it. A future flag then forces a decision in this test
   rather than silently escaping.
8. A **mint-time provenance audit**: `ruleset_v1()`, version tag aside, equals `frontier_capital()`
   with only `stale_input_price_fix` flipped — documented as **severable** if upstream later drifts
   intentionally. This catches a transcription typo in the ~200-value literal, which the AC2 pin
   would otherwise faithfully freeze. It does not reintroduce drift: pin alone failing means *v1
   changed*; provenance alone failing means *upstream drifted*.
9. The `ContentSet::grain_flour_bread()` resolved goods and full recipes are **independently pinned**
   (§3), so shared content drift cannot pass both the snapshot and its comparison literal.
10. `docs/ruleset-v1-register.md` carries all ten §5 entries with evidence and **testable** removal
   conditions, and all **three** release blockers are labelled as such.
