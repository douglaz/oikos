# OIKOS — Emergence and Its Limits

*An experimental report on emergent money, capital, and survival in a praxeologic simulation.*

> Status: working research report (raw material for a future article). Covers the milestone arc
> through S24c (the money sub-arc, the full open-colony-capstone *supply* arc, the mortality-on cold-start finding, its resolution — a produced demand-side survival floor that lets money and mortality coexist — the robustness appendix that finds that coexistence is *band-qualified* (MIXED, load-bearing on WOOD scarcity and SALT-anchor density), and the role-topology arc: endogenizing cultivation entry (S22a — the food-producing class self-forms as *fluid* participation, not a stable class) and testing whether accumulated skill produces occupation (S22b — it does not; the lever bites but does not change the hunger-gated entry/exit) and whether a realized monetary stay-decision does (S22c — it does not either; the profit-stay signal bites with a genuine counterfactual exit-flip but retains only marginally) and whether sunk, owned, durable capital does (S22d — it does not either; the owner-exclusive cultivation tool bites hardest of all, owners take up to 71% of grain, yet capital can only be earned by already sustaining the fluid role so a rare few capitalize and dominate rather than a class forming) and whether capital given *up front and inherited* does (S22e — it does not either; an endowed minority of lineage households with plows that inherit down the line bites massively (641–681 plow→heir transfers per run, heirs cultivate) yet the cohort is flat 0/8 even at universal ownership because the hunger/profit *exit* rotates owners out regardless of who owns the means — a clean five-step negative whose consistent boundary is that occupation needs an explicit role-choice/assignment institution that overrides the exit, not capital of any provenance) — and then testing exactly such an institution (S22f — a *voluntary fixed-term cultivation commitment*: the arc's TURN; the formal predeclared aggregate-churn verdict stays NoStickinessDespiteCommitment, but for the first time the lever forms a persistent, renewing, **minority** committed cultivator core + a working **two-tier** division of labor with a surviving fluid buyer side — genuinely voluntary, not a re-pin (fiat-pin separates as RePinScaffold) — the churn clause failing precisely *because* the model now has a stable core plus a still-churning fluid tier; occupation needs an exit-overriding institution, and even then stabilizes a core, not the whole colony) — and then opening the PRIVATE-PROPERTY arc by testing whether scarce excludable LAND is such an exit cost (S23a — it is not, at least not as a use-it-or-lose-it forfeiture: with the capacity confound removed (the take-1 HardBarrier was a too-few-plots artifact, caught in review), owner-exclusive land lost-if-idle THRASHES — claim→forfeit→reclaim churn ~10× the commons, no stable cohort = NoStickinessDespiteLand — so the exit-cost INSTITUTION'S DESIGN matters: S22f's binding voluntary contract stabilizes a core, this involuntary forfeiture rule destabilizes; a non-forfeiting title / money land-market is deferred to S23b) — and then testing that money land-market (S23b — it does not stabilize either: a post-money alienable market with a genuinely endogenous capitalized-rent price (good plots ~86 SALT vs marginal ~1) goes *thin* — only 5–7 title trades, churn unchanged, no owner-cultivator cohort = LandMarketInert — and the honest caveat is that it is layered on S23a's already owner-collapsed base, so the S23 property arc delivers a clean pair of negatives: private land institutions, forfeiture OR market, fail to stabilize an occupation — forfeiture *thrashes*, the market goes *thin* over owner-dominance — unlike S22f's voluntary contract which preserved a two-tier market) — and then OPENING THE INSTITUTION-SELECTION arc by asking whether a *working* institution can itself EMERGE rather than be supplied (S24a — partly: gating S22f's commitment behind an adopts-norm bit, seeding a minority, and spreading it by generic local imitation of observed success yields a MIXED result — the norm genuinely spreads + recreates a core with all-generic copy drivers, but under sticky adoption usually over-spreads to a re-pin (3/5) or isn't separable from the random-imitation null (1/5 drift), with only 1/5 a clean bounded selection-driven success → a working institution CAN propagate by local selection but cleanly only sometimes; non-sticky/abandonable adoption deferred to S24b) — and then testing that abandonable adoption (S24b — it does not give the clean positive; it DISSOLVES the institution: with bidirectional generic-welfare imitation the norm dies back completely (NormDiesBack 5/5, final adopters 0) because the committed CULTIVATORS are not individually better off than the well-fed fluid BUYERS, so welfare-imitation flows AWAY from the productive role — a "tragedy of imitation": generic individual-welfare imitation does not preserve a division-of-labor institution when the producers who sustain it aren't better off than the buyers they feed. So generic-imitation institution selection is a KNIFE-EDGE: sticky over-spreads/drifts (S24a), abandonable dies back (S24b); the clean positive needs a role-crediting/group-payoff signal or explicit hysteresis = S24c) — and then testing group-payoff (S24c — it ALSO dissolves the institution: local GROUP-welfare imitation lands NormDiesBack 5/5 because the best-welfare GROUP is buyer-heavy, so the gradient selects away from adoption too; two rigor catches en route — a spatial-degeneracy artifact [groups collapsed to the whole population until keyed on a stable home-node anchor] and a verdict mislabel [GroupSignalVacuous→NormDiesBack, since the signal fires and selects away, not "no signal"]. This CLOSES the institution-selection arc as a clean TRIAD of negatives: sticky spreads-but-drifts / individual-abandonable dissolves / group dissolves — local welfare-imitation cannot SELECT a division-of-labor institution because its value is NON-LOCAL, realized through exchange from producers to buyers, so no local welfare observable makes the producer role look best; the institutional layer can be supplied and made to spread by ratchet but under non-circular local welfare-imitation it does not select))). Every result below
> was built additively behind a default-off flag, kept the prior conformance goldens byte-identical,
> conserved every tick, ran deterministically, and was reviewed by an independent second model (Codex)
> at both the spec and the result stage. Honest negative findings are reported as first-class results,
> not failures.
>
> **Central claim (sharpened through S21).** Across conserved, deterministic ABM experiments, Mengerian
> commodity money in OIKOS did not emerge from direct demand, produced supply, or multi-good trade
> alone. It emerged only when **four conditions aligned**: (1) a good with **real direct-use demand** as
> a *non-circular eligibility floor*; (2) **medium-saleability leadership** — the good most accepted in
> *indirect/re-trade* exchange, not the good most consumed; (3) a **tradeable pre-money surplus** for
> the medium to circulate against (whether seeded or, authentically, produced by pre-money
> household labor); and (4) an **exchange institution** that lets the medium be both *sold-for* and
> *spent*. The failures along the way were diagnostic, not dead ends: necessities dominate
> *consumption* metrics, produced supply alone yields *direct* trade, imperfect coincidence can make
> the token *lead* but one-offer clearing *deadlock*, and retiring the food scaffold *collapses* the
> pre-money market until production refills it. This is a model finding, not a theorem.

---

## 1. What OIKOS is, and what we set out to test

OIKOS is an agent-based simulation built to ask whether the core phenomena of Austrian/Misesian
economics — the division of labor, capital, money, interest, entrepreneurial profit and loss, and
Malthusian population dynamics — can **emerge** from individual action under scarcity, rather than
being assumed or hard-coded. The recurring discipline was *no smuggling*: a result only counts if it
arises from agents pursuing their own ends, not from a configured preference that assumes the
conclusion (e.g. "agents want money" before money exists, or "agents prefer bread" so the chain has a
reason to run).

The economy is grounded in physical conservation: a per-tick ledger
(`after = before + regen + endowment + produced − consumed_as_input − consumed − promoted − spoiled`)
is asserted every tick, so nothing is created or destroyed except by a named, accounted channel.
Goods are gathered from depleting/regenerating resource nodes or transformed by labor through
recipes. Determinism is strict (no live RNG in the loop; per-agent heterogeneity from a hashed seed),
so any run is a fixed, reproducible trajectory pinned by a digest of the canonical state.

---

## 2. Method: the milestone pipeline

Each milestone (Sxx) went through a fixed, deliberately adversarial pipeline:

1. **Research** — read-only agents map the relevant engine machinery and report grounded `file:line`
   facts (no design proposals).
2. **Spec** — a written implementation spec: purpose, an *honest falsifiable bar*, the slices, the
   acceptance tests, and the named principled-failure modes.
3. **Spec review (Codex)** — an independent second model reviews the spec for soundness and
   circularity, returning P0–P3 findings; iterated to SPEC-READY (often several rounds).
4. **Build** — for most implementation milestones a two-implementer / multi-reviewer loop (rb-lite)
   builds against the spec on a feature branch until the review panel is clean; a small, well-isolated
   fix (e.g. S21c) is sometimes implemented directly and gated by the same verification + Codex review.
5. **Independent verification** — the orchestrator re-runs the suite, the goldens, fmt/clippy, and
   reads the load-bearing test assertions directly.
6. **Result review (Codex)** — the second model adversarially reviews the *landed* result: is the
   finding genuine, was anything tuned to pass, is the claim honestly scoped?
7. **Merge + record** — on PASS, fast-forward merge, push, and record the result.

Two recurring guards proved decisive: **byte-identical goldens** (the prior milestones' canonical
digests must not move when a new flag is off) caught accidental coupling immediately; and the
**no-tuning discipline** (set principled parameters, *report* the outcome, sweep rather than search
for a passing value) kept the findings trustworthy — especially the negative ones.

The pipeline was not uniformly clean: several rb-lite runs had thin or failed reviewer panels (a
3-reviewer panel often degraded to 2-of-3 or 1-of-3, and two runs died on transient API
overload/rate-limit and were relaunched), and a few milestones were effectively gated by the
orchestrator's independent verification plus the Codex result-review rather than a full clean panel.
The constant was the **Codex spec-review and result-review on every milestone**, not panel uniformity.

---

## 3. The foundational mechanisms (each demonstrated or honestly bounded)

These established that the production, capital, demography, and survival mechanisms self-organize.
(Most were demonstrated with designated or already-emergent money present — they are "non-money-rule"
colony mechanisms, not money-free; the *emergence of money itself* is the separate sub-arc in §4.)

- **S5–S6 — The specialized chain and provisioning at scale.** A grain→flour→bread division of labor
  self-organizes from gatherers, millers, and bakers trading through an exchange; the colony sustains
  a specialized chain at population scale rather than collapsing to autarky.
- **S7 — Producible capital.** Tools (mill, oven) *can* be produced from wood + labor over time via a
  project lifecycle — the chain is not capped at the seed tools — so capital is a roundabout,
  time-consuming investment rather than a fixed endowment. (Scenarios may still seed some starting
  tools; S7 proves new ones are producible, not that the economy starts tool-free.)
- **S10 — Originary interest / intertemporal choice.** Per-agent time preference makes the capital
  decision an *ordinal* intertemporal choice (build now for later output), heritable and heterogeneous
  across the population — interest as a feature of valuation, not a configured rate.
- **S11 — Entrepreneurial error and profit/loss.** Per-agent price forecasts (fallible, biased) drive
  production decisions; a real shock perturbs the economy and the loss *selects* — through capital,
  not yet mortality — making entrepreneurial error falsifiable rather than noise.
- **S13 — Spatial households (a structural prerequisite).** The reproducing lineage population was
  non-spatial (econ-only, hearth-fed) while only the fixed roster could forage. S13 unified the model
  so lineage members are spatial and can forage — the population that *grows* can now *work the land*.
  The load-bearing subtlety: the econ agent arena reuses freed slots with bumped generations, so
  world/econ id coincidence is preserved by *mirroring the exact econ id* into the world, not by
  insertion-order lockstep (which breaks on the first birth-after-death).
- **S14 — Forage carrying capacity (the Malthusian preventive check).** Foraging became a real capped
  commons (per-capita yield falls as more forage it), so the colony's carrying capacity is
  *endogenous*: population grows while fed and **plateaus** when forage scarcity raises hunger past
  the birth-hunger ceiling and births stall. The plateau tracks the forage flow (lower flow → lower
  plateau), bounded by the *preventive* check — fewer births — with no deaths required.
- **S15 — Agricultural intensification (Boserup).** Under forage scarcity, the unfed surplus
  *cultivates* bread by its own labor — tapping the more abundant grain resource via a more
  roundabout, more laborious process — which *raises* the carrying capacity above the forage-only
  plateau. Crucially, cultivation is chosen *only* under pressure (abundant forage → no cultivation):
  the costlier method is adopted exactly when the cheaper margin no longer satisfies wants. This is
  the authentic driver of agriculture — population pressure, not a seeded preference for bread.
- **S17 — Mortality (the Malthusian positive check).** Re-enabling starvation death on the fed,
  plateaued cultivation colony, at principled lab-default thresholds, produced a genuine
  *carrying-capacity band*: births and starvation deaths both phase-track hunger
  (at seed 1 over a 3000-tick measurement window: `corr(hunger, deaths) ≈ +0.65`,
  `corr(hunger, births) ≈ −0.68`), the population oscillates around a bounded band without drift or
  extinction. The insight (which beat the prior expectation of "the
  preventive check absorbs everything"): the preventive check binds on *potential births* while the
  positive check binds on *already-living marginal mouths* — so both operate at once.

---

## 4. The money sub-arc — the spine of the project

The hardest and most revealing thread was money. Mengerian theory says a *medium of exchange* emerges
because some commodity is more *saleable* than others, letting agents trade indirectly when no direct
"double coincidence of wants" exists. We tried to make a neutral token (SALT) emerge as money from
real exchange — and the arc became a progressive isolation of *exactly what that requires*.

### 4.1 S8/S9 — Emergence under a scaffold

The strong-bar emergence milestone made SALT promote to money without a circular "medium want": SALT
had a real, heterogeneous direct *use* (the regression-theorem anchor), and it had to clear a genuine
*indirect-acceptance breadth* gate (accepted as a means to reach other goods, by enough distinct
agents). This passed — SALT emerged from real saleability, not a renamed medium want — **within that
provisioned ecology** (S12 below shows the provisioning was itself load-bearing; do not quote this
result without that scope).

### 4.2 S12 — The first deep finding: emergence rested on a *minted* scaffold

Trying to retire the colony's food *mints* (hearths that produced bread with no labor) exposed that
the S9 emergence was **not provision-autarkic**. A deeper analysis isolated *why*: the minted
demographic bread hearth was the load-bearing **supply** — the counterparty the SALT-holding consumers
circulated *against*. Removing it didn't restore bread demand; it removed the bread *seller*, and the
one-offer barter book turned "no bread seller" into a circulation choke. The honest sharpening:
*strong-bar SALT emergence is genuine within a **provisioned** bread economy, but not yet within a
fully **produced** subsistence economy.* This reframed the whole question and motivated S13–S20.

### 4.3 S16 — Produced bread supplies a market, but money doesn't emerge

S13–S15 built a genuinely produced economy (spatial population, forage carrying capacity, own-labor
cultivation). S16 let the *produced* bread be traded for SALT. The market formed and scaled — the
bread that traded was 100% produced (a stock-origin provenance ledger proved minted contribution was
zero) — **yet SALT never promoted**: it accrued *zero* indirect-exchange breadth. The reason: the
bread-for-SALT trades that formed were **direct final-good trades** (agents acquiring bread to eat),
which give the durable token no *indirect* (re-trade) breadth — and with the mint retired the
hunger-stressed colony directs its trading at food, not at building up a medium. (This is *not* a
claim that "food is the money"; it is that produced supply alone yields direct food trade, not a
monetized medium.) **Produced bread alone was not sufficient *in this S16 single-good setting*** —
though note the later reconciliation: S21d/e/f show that *supply generation* (a real pre-promotion
tradeable surplus) WAS in fact the missing piece for the open-survival path; S16's lesson is the
narrower one that a single produced good gives only *direct* trade, not a monetized medium.

### 4.4 S18 — A produced multi-good economy, perfect coincidence: the necessity beats the token

We added a second produced/gathered good (WOOD) and a real division of labor: bread cultivators ⇄
woodcutters. But this two-good economy has a *perfect* double coincidence of wants (each side wants
exactly what the other makes), so bread↔WOOD clears by **direct barter**. The abundant,
universally-wanted necessity (WOOD) dominated the saleability race (>10× SALT) **under the legacy
total-acceptance metric** — so SALT never even led. (S21b later reframes *why* that metric was too
crude: total acceptance conflates consumption with medium use; but at S18 the deeper point stands —
with perfect coincidence no medium is needed at all.) The finding: *money is not created by "two
produced goods" alone* — a medium is only needed to bridge
**absent** double coincidence (Menger/Jevons).

### 4.5 S19 — Imperfect double coincidence: the token finally *leads*, but exchange deadlocks

We built the canonical 3-good cycle with **no pairwise double coincidence** (A makes X needs Z; B
makes Y needs X; C makes Z needs Y), demand derived from production (not invented taste), survival
isolated off-market so the necessities don't flood the book. This worked *exactly as theory predicts*:
the cycle goods are bad direct media, so the neutral token **won the saleability-leader race** —
`saleability_leader() == Some(SALT)`, the step beyond S18. **But it still didn't promote.** Indirect
SALT offers were posted, yet *no indirect SALT trade cleared*: the **one-live-offer-per-agent** book,
plus an indirect-offer generator that *replaced* an agent's direct "spend SALT" offer with an indirect
"receive SALT" offer, left the book full of "give output → SALT" and missing the complementary "give
SALT → input" side. The arc had now isolated the remaining barrier all the way down: **not the want
structure, not the saleability race — the barter-clearing institution itself.**

### 4.6 S20 — The resolution: a two-lane bilateral order book

The fix was to enrich the *exchange institution*, not the money rule. A gated two-lane order book lets
each agent hold **both** a *spend* offer (`give SALT → input`, a bid) and a *sell-for-medium* offer
(`give output → SALT`, an ask) at once — exactly what a real order book permits and the one-offer book
artificially forbade. Ordinary **pairwise** matching then lets the seeded SALT round-trip the ring
bilaterally: A's "spend SALT for Z" matches C's "sell Z for SALT," C then spends that SALT on Y from
B, B on X from A. **SALT promoted.** It led first (as in S19), then cleared the *unchanged* strong-bar
gate; the medium genuinely round-trips (accepted *and* spent), and indirect breadth spans all three
cycle goods.

The authenticity guards held: the matcher stayed strictly **pairwise** (no central ring/clearing-house
that would clear the triangle *without* money — which would have disproven the thesis); `barter.rs` and
the clearing code were byte-for-byte unchanged; every pre-promotion cycle-input acquisition had SALT on
one side. And money was proven *load-bearing* by controls: with the same ecology but the two-lane flag
off, the **S19 deadlock returns**; remove the SALT seed, and nothing clears.

---

## 5. What we discovered

1. **In this model, money emergence had separable necessary conditions — and the "saleability" one
   split in two.** A token became money only when (a) it had **real direct-use demand** (a
   non-circular eligibility floor — the regression-theorem anchor), (b) it won the **medium-saleability**
   race — most accepted in *indirect/re-trade* exchange, *not* most consumed (S21a/S21b: the original
   single "saleability = total acceptance share" metric conflated consumption with medium use, and a
   universal necessity dominates consumption; splitting the metric is what let the durable token lead),
   *and* (c) the **clearing institution** let the medium be both *sold-for* and *spent* (an agent can
   hold both sides of the monetary strategy). The arc separated these: S18/S21a showed (b) fails under
   a conflated metric; S19 achieved the saleability lead but failed (c); S20 added (c) and money
   emerged; S21b/c sharpened (a)+(b) and confirmed the durable medium promotes over the necessity in a
   controlled scenario. No one condition sufficed. **Honest caveat:** this is a *model* finding,
   not a universal theorem — and condition (b) is partly a genuine economic insight (a market needs an
   institution expressive enough for monetary round-tripping; real economies have many) and partly the
   repair of a *self-imposed* modeling constraint (our one-offer-per-agent barter book artificially
   forbade holding a bid and an ask at once). The defensible statement is institutional, not
   mechanism-specific: *Mengerian money required both a saleability leader and an exchange institution
   capable of monetary round-tripping* — not "money needs a two-lane order book."

2. **A medium is only needed to bridge *absent* double coincidence.** Where wants coincide directly
   (S18's two-good perfect-coincidence economy), direct barter clears and the durable token is
   out-competed by the most-wanted necessity. This is the Menger/Jevons foundation, demonstrated
   negatively then positively.

3. **Apparent emergence can rest on a hidden scaffold.** S9's "money emerges" was real on its terms but
   depended on a minted bread *supply* (S12). Provenance ledgers and isolation controls — not headline
   volume — are what distinguish genuine emergence from a scaffolded artifact.

4. **Population dynamics decompose into Malthus's two checks, on two different populations.** The
   preventive check (fewer births) bounds the carrying capacity via the *potential* population (S14);
   the positive check (deaths) bounds it via the *already-living* marginal population (S17); both
   operate at once, producing a genuine oscillating band.

5. **Agricultural intensification is driven by scarcity, not taste (Boserup).** Cultivation — the more
   roundabout, more laborious path — is adopted *only* when foraging can no longer satisfy hunger, and
   it raises the carrying capacity. The chain's existence is endogenously motivated by population
   pressure, not a seeded preference.

6. **Negative findings were the most informative results.** S12, S16, S18, and S19 each *failed* to
   produce money — and each failure, honestly characterized, isolated the next variable. The arc's
   value is as much in the precisely-bounded "no"s as in the final "yes."

---

## 6. Honest scope and limitations

- **S20's money is in a produced *exchange cycle*, not a scaffold-free full colony.** Survival is still
  isolated off-market (fed by a hearth scaffold) and the production loop is closed (no terminal
  consumer) — these are deliberate S19 abstractions that isolate the money question. The earned claim
  is "endogenous token money in a produced exchange cycle," not "scaffold-free colony money."
- **SALT is shown load-bearing, not uniquely destined.** The no-SALT control proves a medium is
  required; it does not prove only SALT could ever monetize — another neutral commodity could under
  the same institution.
- **Several non-money mechanisms remain parameter-supported** (cold-start buffers, the SALT direct-use
  anchor density, the cultivation subsistence cap). These are disclosed, swept where they matter, and
  not tuned to force outcomes — but they are not themselves emergent.
- **The strong-bar gate's thresholds are configured**, not derived; they encode "what counts as
  monetary breadth." S20 left them unchanged precisely so the result attributes to the institution.

### Threats to validity (what a skeptic will attack first)

- **Configured strong-bar thresholds** — `min_indirect_acceptances`/`acceptor_agents`/`target_goods`
  encode "what counts as monetary breadth"; they are set, not derived.
- **Configured SALT direct-use anchor and producer SALT seed** — the regression-theorem seed and the
  bootstrap commodity balance are parameters set, not derived; the no-seed/no-anchor controls fail.
  Their *sizes* are swept in the robustness appendix below (promotion holds across the pinned seed-size
  and anchor-density bands), but the values remain configured, not emergent.
- **Closed input-loop, no terminal consumer** (S19/S20) — the cycle goods are wanted only as each
  other's inputs; there is no final consumption sink.
- **Survival off-market via a hearth scaffold** (S19/S20) — survival is deliberately isolated so the
  necessities don't dominate saleability; that hearth is itself a (disclosed) scaffold.
- **Saleability metric (refined, now open-colony-proven for this topology)** — the original
  "saleability = total acceptance share" was too crude (it conflated consumption with medium use);
  S21a added a durability/carrying-cost dimension and S21b split direct-use eligibility from
  medium-saleability leadership. This fix held first **in a controlled econ scenario** and then
  **in the full open colony with market-financed survival** (S21e seeded supply, S21f endogenous
  production) — so the two-layer metric is no longer merely controlled-scenario. The residual scope:
  it is proven for *this configured open-market topology* (a grain commons, a 3-role WOOD-poor
  cultivator/woodcutter/consumer split, the direct-use SALT anchor + thresholds), and mortality is
  still OFF.
- **S20 fixes a self-imposed artifact** — the one-offer book was our constraint; part of the S19→S20
  result is institutional insight, part is repairing a modeling limitation. Stated honestly, still a
  result; stated as a universal law, an overclaim.
- **Robustness — established for the in-cycle result (S20-R / S17-R).** The credibility gaps are now
  closed by a robustness appendix (test-only, goldens byte-identical): S20's promotion holds **across
  RNG seeds** {1, 7, 19, 23, 42}, **across producer-seed sizes** {12, 18, 24, 36, 48} (not a knife-edge
  at the shipped 12), and at the shipped **and denser anchor densities** (`salt_direct_use_period`
  ∈ {2, 3, 4}); the S17 Malthusian band **persists to a 10k-tick horizon** (no drift or collapse —
  late-window mean within ±40% of the early-window mean — both checks active, no extinction). Caveat:
  these sweeps confirm robustness *of the in-cycle result* (closed loop, off-market survival); they do
  not extend it to an open colony — that is the open-colony integration milestone, not a robustness gap.
  (Sparser anchors, like the off-path S19 sweep, can still fail the acceptor floor; the *clearing* fix
  is robust, the *saleability-lead* condition still needs a dense-enough anchor — consistent with §5.1.)

### The bounded headline

The single most defensible claim: **"Endogenous money in OIKOS required both a saleability leader and a
market institution capable of monetary round-tripping."** Anything broader (e.g. "money needs a
two-lane order book," or "scaffold-free colony money") overstates what the runs show.

The open-colony arc extends this one notch — *durable token money in an open mortal colony required
direct-use eligibility, medium-saleability leadership, bilateral monetary round-tripping, pre-money
produced supply, **and** demand-side survival through the bootstrap* — but the robustness appendix (§8)
bounds even that: the money+mortality coexistence is **MIXED / band-qualified**, seed-robust but
load-bearing on WOOD scarcity and SALT-anchor density. So the honest frame for the whole arc is
**condition decomposition** (which conditions are necessary, and how wide each one's window is), not a
claim of spontaneous open-colony order.

---

## 7. The open-colony arc (supply question closed; mortality-on resolved via a demand-side survival floor) and open directions

The capstone — embedding the working two-lane money into an *open* colony (on-market survival +
terminal consumption, removing the S19 abstractions) — was built as a slice arc S21c→S21h and **its
supply question is now closed** (S21f: endogenous pre-money production-for-barter monetizes SALT, no
seed/no mint, for this configured open-market topology), then stress-tested under the positive check
(S21g — a cold-start finding: mortality culls the non-cultivating demand side before the market forms),
and the finding **then resolved** (S21h — a produced demand-side survival floor lets money and mortality
coexist after a one-off cold-start cull; see below). The arc began with a deep finding that re-planned
the rest:

- **S21a — Marketability / carrying cost (a finding).** Two-lane clearing (S20) fixed the *round-trip*
  but not the *saleability race*; with on-market survival, S18's universal-necessity dominance would
  return. So S21a added a *physical* marketability lever (route b): per-good durability + carrying cost
  made visible to the indirect-acceptance decision, so an agent **declines a perishable or high-carry
  good *as a means*** (it can't carry to re-trade) — no taste, no change to the saleability metric. The
  lever *works* at the individual level (perishable food and high-carry WOOD are declined as media,
  durable SALT accepted; the SALT-also-bad-medium control flips it back). **But it is not enough for the
  token to lead**, and the reason is the deepest money insight of the arc: **the saleability metric —
  total acceptance share — conflates *consumption* acceptance with *medium* (re-trade) acceptance.** The
  lever correctly cuts the necessity's *indirect* (as-a-means) acceptance, but its sheer *direct
  consumption* acceptance still dominates the share, so it keeps the lead. Money emerges because a good
  is more marketable *in exchange*, not because it is eaten often — and total-acceptance-share, a useful
  early proxy, is too crude to express that.
- **S21b — Two-layer Mengerian saleability (the resolution of the S21a finding).** Saleability is
  split into two layers: (i) *direct-use saleability* — the count of **distinct agents who accept a
  good for itself** (`DirectWant`) — is the **non-circular eligibility floor** (the regression-theorem
  anchor: a good needs real non-monetary demand to be a candidate); (ii) *medium-saleability* —
  `indirect_acceptances / total_indirect_acceptances`, the observed `IndirectFor`/re-trade volume —
  drives *leadership and promotion*. The circularity trap ("money because money") is avoided because
  eligibility rests on pre-monetary direct demand while leadership rests on **observed pre-promotion
  indirect trades that are open to every eligible candidate** (a `SaleabilityContext::Candidates` set,
  not a single preselected leader; agents' own S21a holding-rule declines suppress bad media). **Result
  (controlled scenario):** with a perishable universal necessity present, the necessity keeps the
  *total*-acceptance lead but the durable commodity becomes the *medium* leader and **promotes to
  money** — the exact failure mode of S18/S21a, now inverted. A hand-built test proves the floor is a
  real gate (a medium leader is withheld from promotion until it clears the direct-use floor), so the
  separation is genuinely non-circular. *Honest scope (Codex review-of-results, PASS-with-caveats):*
  this is a controlled econ-level proof of the **metric**, on a deliberately permissive promotion
  scenario; it is **not** yet fully-open discovery in a rich colony — candidate-mode direct discovery
  is **path-dependent** (once the eligible candidate set is non-empty, a good that crosses the
  direct-use floor *late* can be starved of further direct offers). That path-dependence is a
  documented limitation to fix where it actually bites: open-colony integration.
- **The open-colony capstone (a 6-slice sub-arc — supply question closed at S21f, mortality-on a
  cold-start finding at S21g, resolved via a demand-side survival floor at S21h).** Embedding the
  money machinery into a rich *open* colony — where agents survive by **buying food on the market**
  (terminal consumption financed by production/sales, no off-market hearth mint, no own-labor forage)
  — was built S21c→S21f with **mortality off** to isolate the money/supply question, then S21g turned
  the positive check on (the capstone stress test). A direction review established that **two-layer saleability only
  *partly* dissolves the S12 collision**: it removes the *metric* collision (food can dominate
  consumption while the durable medium leads on medium use), but the retired bread mint was also a
  real *supply/counterparty* scaffold, and **produced bread alone is still direct exchange** — the
  open colony needs a *second produced/consumed good or input-demand loop* so the medium is accepted
  for ends other than food. The slices: **S21c — fix the open-discovery path-dependence** *(landed:
  a legacy direct-discovery lane lets a below-floor good still cross the floor late; a regression test
  confirmed non-vacuous — it fails without the fix; all 18 goldens byte-identical)*; then **S21d —
  open survival, mortality off** *(landed as a **Phase A finding**: see below)*; **S21e — finite
  seeded-surplus probe** *(landed as a **diagnostic Success**: a one-time finite tradeable bread
  supply IS sufficient — SALT promotes and production replaces the seed; see below)*; and **S21f —
  endogenous pre-money production-for-barter** *(landed as the **authentic-mechanism Success**: lineage
  households cultivate `SelfProduced` bread and barter the surplus pre-money, monetizing SALT with no
  seed/no mint; see below)*; and **S21g — mortality-on over the open-market colony** *(landed as a
  **cold-start finding**: the positive check culls the non-cultivating demand side before the market
  forms, so money fails under mortality — a spec pre-named outcome; see below)*; and **S21h — the
  demand-side survival bridge** *(landed as the **resolution Success**: a produced own-labor emergency
  survival floor keeps the demand side alive-and-hungry, so money and mortality coexist after a one-off
  cold-start cull; a seeded one-time cushion does NOT — the knife-edge finding; see below)*. Mortality went last so
  a monetary failure could not be masked by a demographic wipeout, and it was meaningful precisely
  because the colony finally had a working clearing market to survive in — which is exactly what the
  finding isolates: the *demand side* of that market cannot survive the positive check's cold-start. The
  bar throughout: market-sourced food *provenance* + medium promotion + real pre-promotion indirect
  breadth, under a full control matrix.
- **S21d — Open survival (mortality off): the supply-scaffold finding.** Compose the full money
  machinery (S20 + S21a/b/c) onto the strong co-emergent colony with the food hearths **retired**
  (an explicit `retire_food_mints` engine flag, not the forage hack) so survival is a *market* bread
  purchase. Add a runtime-only **acquisition-channel ledger** (per-agent FIFO over bread:
  bought/seeded-minted/self-produced/foraged, conserved across every outflow) and a **cross-tick
  bootstrap microtrace** (buy → eat → bid, localizing the Exp-9 gate). **Result: a clean Phase A
  deadlock — SALT never promotes because the pre-promotion barter market clears _zero trades_.**
  The pre-promotion *tradeable* bread supply **depended on the food scaffold**; with production
  post-promotion only and the mint gone, every agent holds its seed bread to *eat* (its only food,
  mortality off), the universal bread want has no market supply, and the book cannot clear — so SALT
  accrues no saleability. A mints-ON control (all else identical) restores the bread market (431
  trades), localizing the gate at the retired scaffold, not the money machinery; the collapse holds
  across seeds. This **confirms the direction-review's own hypothesis**: the retired bread mint was a
  real *supply/counterparty* scaffold for this monetization path, and two-layer saleability fixes the
  *metric* but not the *supply*. (Scoped claim: the strong/open-survival frontier path depended on the
  scaffold — not every money result in the arc; the controls show the bread *market* was
  mint-dependent.) The faithful next step is an institution that supplies a pre-promotion terminal
  good (a wage/firm or seeded producers selling into the barter window), not value-scale surgery. All
  engine pieces default-off; all 18 goldens byte-identical.
- **S21e — Finite seeded-surplus probe (mortality off): the supply-sufficiency Success.** The clean
  causal counterfactual the S21d direction review prescribed: *replace the retired recurring food
  mint with a one-time, finite, decaying bread **surplus*** — bread held *beyond* a class's own
  hunger want, so it is **offerable** (passes the barter preservation rule), not reserved food —
  seeded onto the exact seller classes a **mints-on provenance trace** pins (latent `Unassigned`
  bread-buffer holders + demographic household consumers), and made WOOD-poor (the disclosed *second*
  diagnostic axis: `wood_buffer` 48→12, household WOOD zeroed) so they post real
  `bread → SALT IndirectFor{WOOD}` lanes. All else identical to S21d (mints retired, mortality off,
  S20 + S21a/b/c, bread⇄WOOD topology). **Result: a finite real supply IS sufficient.** The seed lifts
  the S21d zero-trade collapse; a mandatory non-vacuity gate confirms ≥1 real seeded seller and a
  cleared `bread→SALT IndirectFor{WOOD}` lane; **SALT promotes (tick 37) as the medium-share leader
  with indirect breadth {WOOD, bread}, and ~99% of the bread/WOOD volume is SALT-mediated, not direct
  barter.** The seed's *offerable surplus* then exhausts (tick 44) — promotion precedes exhaustion,
  and a seed-size sweep (128–2048 all promote-and-exhaust; 32/64 exhaust without promoting, fixing
  the lower boundary) confirms no size is a hidden permanent mint — after which **endogenous
  production replaces it** (4755/4773 loaves produced *after* exhaustion; the post-exhaustion tail is
  consumed entirely `bought`/`self_produced`, zero `seeded_minted`). Robust across seeds 3/7/11/19/23.
  This localizes the S21d block squarely at supply **generation**: given a tradeable pre-promotion
  food supply, the S20/S21a/b/c topology monetizes SALT and the open colony survives on a finite
  (non-recurring) food endowment. **Attribution (a same-shape control isolates the seed):** the
  WOOD-poor adjustment *alone*, with the seed removed, clears only a trickle (~11 trades) and **never
  promotes** — so the finite seed is the load-bearing change, and the honest claim is "a finite
  surplus *on a WOOD-poor seller class* is sufficient." The control matrix *classifies, never tunes*:
  no-seed → the S21d zero-trade collapse; mints-on → the scaffolded positive control; two-layer /
  multi-offer / SALT-direct-use-anchor off, and *SALT-itself-perishable*, → no promotion. One honest
  nuance: turning the durability **holding rule** off (`durability_aware_acceptance=false`) still
  promotes — the per-good holding rule is *not* load-bearing here; what is, is SALT's own durability
  (SALT-perishable breaks it) plus two-layer leadership + the supply. *Honest scope:* it is a **bounded
  diagnostic scaffold, not the authentic mechanism** — the seed is a one-time scaffold proven *finite*
  by **offerable-surplus exhaustion** (target-independent: removable above the protected hunger floor,
  so the permanent ≤20/holder spoilage floor is never load-bearing); the authentic follow-up is
  **S21f (endogenous pre-money production-for-barter)**. The `seeded_surplus_bread` field defaults 0
  (canonicalized ON-only); the seller-provenance + seeded-surplus traces are runtime-only; all 18
  goldens byte-identical.
- **S21f — Endogenous pre-money household production-for-barter: the supply question CLOSED.** The
  authentic mechanism S21d→e pointed to, replacing S21e's *seed* with genuine production. Lineage
  households **cultivate** bread by their own labor (the S15 `Cultivate` grain→bread recipe), eat what
  they need, and barter the surplus — *before money exists* — so the pre-promotion tradeable supply is
  **endogenous (`SelfProduced`), with the food mints retired and every bread buffer zeroed (no
  `SeededMinted` bread ever enters)**. The one engine piece is a gated *cultivation-without-FORAGE
  activation seam* (`household_barter_cultivation`): it runs the cultivation steering on either the
  own-labor/forage path *or* this flag, guards the FORAGE-specific code so **no `known.subsistence`
  good is interned** (no S12 pollution), sets `cultivating` from sustained hunger for spatial lineage
  members, and leaves specialized chain production still money-gated (`run_role_choice` unchanged — this
  is *unspecialized* household production, the Mengerian pre-money kind). `Cultivate` stays post-market,
  so the surplus sells **cross-tick**. **Result (SUCCESS):** SALT promotes as the medium leader with
  `{WOOD, bread}` breadth, dominant SALT-mediated share, round-tripping; the pre-promotion bread sold
  for SALT is **100% `SelfProduced`, zero `SeededMinted`** — the open colony bootstraps money from
  pre-money production-for-barter, *no seed, no mint*. **Honest scope:** what promotion needs is a
  *sufficient cumulative grain supply* — a recurring grain commons, a pure regen flow (zero initial
  stock), or even a large-enough finite grain stock all promote, while a small/medium finite stock does
  not; in every case the supply is **grain-bounded** (`produced[bread] == consumed[grain]` in the
  cultivation-only regime, never a bread mint). Controls classify, never tune (cultivation off → the
  S21d collapse; buy/sell-split off → consumers self-feed → buy-side collapse; no WOOD target /
  two-layer off / multi-offer off → no promotion; S21e seeded surplus is the positive control). This
  **closes the supply question for this open-market topology**: a real pre-money *produced* supply is
  sufficient for endogenous money emergence. Remaining scope (disclosed every time): mortality OFF, a
  configured grain commons, a configured 3-role WOOD-poor cultivator/woodcutter/consumer split, and the
  SALT direct-use anchor + thresholds — so this is "supply solved *in this configured open colony*,"
  not "scaffold-free spontaneous colony money." All gated default-off; all 20 goldens byte-identical.
- **S21g — Mortality-on over the open-market colony: the cold-start cull finding.** Turn the S17
  positive check ON over the exact S21f money colony and ask the capstone question: does the working
  money/food market survive real positive-check pressure (a Malthusian band — births *and* starvation
  both binding, no extinction, no drift — *while SALT still circulates on `SelfProduced` bread*)? The
  scenario `frontier_open_colony_mortality` derives `frontier_household_barter` with **only two
  disclosed deltas (neither tuned):** `hunger_critical = need_max` (13→12, the *lab-default* positive
  check, the exact `frontier_mortality` flip) and `birth_hunger_ceiling = 8` (12→8, the *S17/S14 band
  value*, restoring the
  **preventive** arm *below* the positive one so the two checks bind at distinct hungers — the genuine
  Malthusian structure, not a degenerate positive-only band). No new engine code (the S17 mortality
  wiring and the S21f cultivation seam both already exist); reverting both deltas is byte-identical to
  `frontier_household_barter` (the additive proof). **Result: a cold-start FINDING — money fails under
  mortality pressure (a spec pre-named outcome), NOT the hoped-for band.** At seed 7 the colony starts 4
  lineage founders + 18 **non-self-provisioning** market roles (the SALT-rich buyers + the specialist
  woodcutters, who hold no food and do not cultivate). The positive check culls **all 18** of those
  roles in a **one-off cold-start cull** (~tick 7) — `starvation_deaths_total` plateaus at exactly 18
  and **never rises again over 10k+ ticks** (a single cull, *not* an ongoing band). The self-feeding
  cultivation lineage survives exactly as the spec's cold-start budget predicted: the runtime-only
  **`cold_start_timing_trace`** (Codex spec-review P2 — an explicit ordered timing trace, not just
  no-extinction) pins the seed-7 chain `(cultivate 3, grain-deposit 4, own-use-consume 4, hunger-drop
  5, critical 5, first-death 7)`, so `first_hunger_drop (5) < first_starvation_death (7)` with survivors
  — the founders eat their own first cultivated bread before the cull. **SALT never promotes**
  (`current_money_good() == None` forever), **no food is ever bought**, `pre_promotion_bread_for_salt`
  is `(0, 0)`; what remains is a quiescent **subsistence-cultivation commune** that feeds itself
  (`SelfProduced` only, zero `SeededMinted`) and churns through births + old age, but trades nothing.
  **Why (the economic content):** the pre-money bootstrap *requires the demand side to survive a
  prolonged hungry, foodless wait* for the market to form — in S21f (mortality off) the SALT-rich
  consumers sit pinned at `need_max` for ~40–70 ticks until SALT promotes, *then* buy. The positive
  check kills exactly that patience, so the market never forms. **Controls localize the cause, never
  tune:** the **mortality-off positive control** (= S21f) keeps all 18 roles alive and promotes SALT,
  so the cause is the positive check, not the scenario; the spec's two endorsed provenance-clean rescue
  levers (faster *first production*) **cannot rescue it — both now tested** (Codex result-review P1): a
  grain flow swept to 10× leaves money dead and the demand side culled, *and* faster `cultivate_*`
  timing (triggering at the validator-floor hunger with no patience) likewise fails — because the
  dying roles **do not cultivate** (faster bread helps only the cultivators, who already survive);
  seed bread is the spec's *forbidden* last resort (it would break the `seeded_minted == 0` provenance
  the milestone rests on). A
  degenerate `birth_hunger_ceiling = 12` control shows the *same* collapse (the cull is cold-start,
  independent of the preventive arm's position). This **localizes precisely where the working colony
  stops surviving the positive check:** the **non-cultivating demand side + specialists**, in the
  pre-money window — essentially, why subsistence redundancy must precede specialization. Robust across
  seeds {3, 7, 11, 19, 23}; a 10k-persistence smoke confirms no late die-off and money stays dead. All
  gated default-off; `starvation_deaths_total` stays out of `canonical_bytes`; all 20 goldens
  byte-identical (mirroring `frontier_mortality`).
- **S21h — Demand-side survival bridge: money and mortality coexist (the S21g resolution).** Keep the
  non-cultivating buyers/woodcutters alive long enough for the market to form under mortality, sliced
  like the supply arc (S21e seeded → S21f produced). Codex predicted the dilemma: a bridge *weak* enough
  to preserve demand may fail to keep buyers alive; one *strong* enough to keep them alive may sate them
  out of the bread market and kill money. **The result splits exactly along that dilemma.** *S21h.0 — the
  consumed-only cushion (the bounded diagnostic):* a finite starting bread cushion for the two culled
  roles (buyers' `consumer_staple_buffer`, woodcutters' new `gatherer_food_cushion`), eaten but never
  sold. **The knife-edge finding: no cushion size yields a *clean* demand-bridge success.** Too small →
  only 4–5 of 18 survive (too thin a demand hub to monetize SALT); too large → the cushion sates the
  buyers out of the bread market while it lasts, then runs out and the full cull lands anyway. On the
  equal-buffer diagonal SALT never promotes at all (across sizes and seeds); off the diagonal there is
  likewise no clean success — and the cells that *do* promote do so **only by selling seeded
  (`SeededMinted`) cushion bread for SALT**, the seeded-supply-*disqualified* path (the S21e/S21f trap),
  not an authentic demand bridge; the hard per-cell `SeededMinted`-sold-for-SALT==0 invariant is what
  classifies those cells as disqualified rather than as successes. A one-time stock cannot keep the
  demand side both *alive* and *hungry* through the pre-money wait. *S21h.1 — produced emergency
  self-provisioning (the authentic mechanism):* a **configured own-labor survival institution** — a
  produced, **no-grain-input**, low-yield, self-consumed own-labor bread floor (the engine's established
  own-labor subsistence tier, *not* ordinary grain→flour→bread production and *not* the removal of all
  survival scaffolding) that fires only near starvation and pulls hunger to one notch below the trigger
  — a recurring near-critical floor, immediately eaten, **no offerable remainder** (so it can never be
  sold for SALT or fake supply). **This threads the knife-edge:** it keeps 12 of the 18 non-lineage roles
  alive *and* hungry (so they still demand and buy bread), and **SALT promotes on the lineage's
  `SelfProduced` bread** (`seeded_minted == 0` entirely; the pre-promotion bread that monetizes SALT is
  `SelfProduced`, not minted or emergency). So the open colony finally has **money + mortality together —
  after a one-off cold-start cull** (6 of 18 non-lineage roles still die; starvation then *stops*: a
  partial bridged band, durable to 10k ticks, **not** full demand-side survival nor an ongoing
  positive-check band). A recurring produced floor sits in the window a one-time stock cannot: it keeps
  the role alive *without satiating it*. Robust across seeds {3,7,11,19,23} and the threshold sweep 7–11;
  every new field/flag defaults off, canonicalized ON-only with injective digest tags, conservation every
  tick; all 21 prior goldens byte-identical. *(Codex review-of-results: PASS-WITH-CAVEATS — no P0/P1
  result defect; the cushion negative is scoped to "no clean success in the tested sweep" and the
  coexistence claim to the partial one-off cull, per the wording above.)* **The robustness appendix
  (S21i, §8) later showed this coexistence is seed-robust but *band-qualified* (MIXED): load-bearing on
  WOOD scarcity (the lineage must be at the WOOD floor) and on the SALT-anchor density — not a broad
  result.**
- **S21i — the robustness appendix (done; see §8).** The S21f/g/h capstone is **MIXED**: seed-robust
  and grain-flow-robust, but load-bearing on WOOD scarcity (`lineage wood_provision`) and SALT-anchor
  density (`salt_direct_use_period`). The coexistence headline is real but **band-qualified**.
- **S22a — endogenize cultivation entry (done; see §9).** The first slice of role-topology
  endogenization: relaxing the lineage cultivation *privilege* to any spatial colonist under hunger
  pressure. Result = SUCCESS but **fluid/rotating participation**, not a stable occupational class.
- **Then / later:** occupational stickiness + profit-driven role drift (S22b+); endogenizing the
  clearing institution (the two-lane book is still configured); then the article (framed as *condition
  decomposition*, per §8's verdict). A follow-up **S21i-b** could decouple the emergency-floor
  target-pull depth (deferred from S21i as the one engine knob).

---

## 8. The robustness appendix (S21i): the capstone is MIXED — band-qualified, not broad

The whole S20→S21h arc demonstrated each regime at a **single shipped config** (mostly seed 7). Codex's
post-S21h evaluation named the matching credibility risk plainly: *a hostile reviewer will say you saved
the market by adding a configured no-input bread floor to the exact agents mortality killed.* S21i is
the honest answer — not hiding the floor, but measuring **how wide the window is** in which it works.
It sweeps the three open-colony scenarios across seeds and disclosed parameter bands and classifies
every cell with the **same** 5-tuple provenance/demand machinery the S21h suite uses (`survived`,
`demanded`, `promoted`, `bought_materially`, `provenance_clean`), under a verdict criterion designed to
be *auditable rather than tunable*: a CORE axis is **ROBUST** only with two SUCCESS steps on each side
of the shipped value (one step is gameable by coarse band spacing), every 1-D cell is classified across
three seeds, and the verdict test prints the bands + shipped index rather than asserting the answer.
The suite is purely test-additive (no engine change), so all prior goldens are byte-identical.

**Headline regimes are seed-robust.** Across 12 seeds `{3,7,11,19,23,29,31,37,41,43,47,53}` the three
regimes are stable: S21f SUCCESS, S21g CULL, S21h.1 SUCCESS — and the S21h.1 non-lineage survivor count
is **12 of 18 for every wide seed** (reported, not pinned). So the coexistence is not a seed-7 artifact.

**CORE axes (the capstone verdict):**

| Axis | Band (shipped\*) | Criterion | Note |
|------|------------------|-----------|------|
| `grain_regen` (pre-money food flow) | {12, 18, 24\*, 36, 48} | **ROBUST** | two SUCCESS steps each side |
| `emergency_hunger_threshold` | {7, 8, 9, 10, 11\*} | **BOUNDED-BY-AXIS** | shipped 11 = top validator bound (`< hunger_critical`); four SUCCESS steps on the low side |
| `lineage wood_provision` (WOOD scarcity) | {0\*, 1, 2, 3, 4} | **NARROW** | shipped 0 = the hard WOOD floor (low side bounded); **one notch (`=1`) flips every cross-seed cell to SURVIVED-NO-PROMOTE** — bread buying collapses ~6.6k → ~50 as the relaxed WOOD want stops driving the bread→SALT `IndirectFor{WOOD}` lane |
| `salt_direct_use_period` (anchor density) | {4, 6, 8\*, 12, 16} | **NARROW** | {4,6,8,16} SUCCESS but **period 12 is a non-monotonic SURVIVED-NO-PROMOTE hole** across all three cross-seeds (demand alive, provenance clean — SALT just fails to lead) |

**SENSITIVITY axes** (classified but excluded from the core verdict): strong-bar acceptors {1,2,3} all
SUCCESS; `min_indirect_target_goods=3` is infeasible in the two-target `{bread, WOOD}` topology
(skipped, logged — a failure there would be the topology, not S21h narrowness); role-count bands
(gatherers/consumers/founders) and mortality-timing bands (`birth_hunger_ceiling {8,10}`,
`death_window {2,3,4}`) all SUCCESS where feasible (`birth_hunger_ceiling=6` skipped infeasible). Both
interaction-map shipped cells (threshold×grain, WOOD-poor×anchor) are SUCCESS.

**Verdict: MIXED** — the headline is seed-stable and the CORE axes split (grain flow robust, emergency
threshold hard-bounded, but WOOD scarcity and anchor density narrow). The honest reading: **money and
mortality coexist in the open colony as an existence proof within a disclosed envelope, not as a broad
result.** It is *load-bearing on two conditions*: (i) the lineage sellers must be at the **WOOD floor**
— one unit of WOOD relief relaxes their unsatisfied WOOD want and the bread→SALT medium lane collapses
(answering the spec's own question, "how WOOD-poor must the colony be for SALT to lead?" — *maximally*);
and (ii) the regression-theorem direct-use **anchor density** has a non-monotonic hole (period 12 fails
where 8 and 16 succeed). This sharpens rather than retracts the capstone: the coexistence is real and
seed-robust, but it sits on a narrow ridge in WOOD-scarcity and anchor-density space — exactly the kind
of precondition a *condition-decomposition* account (not an "authentic spontaneous order" claim) should
state plainly.

---

## 9. Endogenizing the role topology (S22a): cultivation becomes a fluid survival behavior

Through S21, the open colony's **food-producing class was pinned** — a pre-identified cultivator
*lineage* supplied the `SelfProduced` bread; non-lineage buyers and woodcutters never cultivated. That
lineage privilege was the biggest remaining scaffold against "division of labor arises from *choice*,
not placement." S22a is the first slice of endogenizing it (Codex-scoped as the smallest meaningful
step): a default-off gate relaxes cultivation eligibility from "spatial household lineage member" to
**any spatial colonist under sustained hunger pressure**, reusing the *existing* S15/S21f
pressure/patience hysteresis — no profit optimizer, no new threshold; the opportunity cost is structural
(a cultivating tick cannot use the world-task slot). It is a steering-flag change (no vocation
mutation), additive and default-off, so all goldens stay byte-identical.

**Verdict: SUCCESS — but the honest result is *fluid/rotating participation*, not a stable
occupational class.** On the headline scenario (mortality on), across all five seeds: SALT promotes on a
clean (`seeded_minted==0`) supply, food is materially bought after promotion, a living non-cultivating
buyer cohort (7–10 of 18) persists, the WOOD↔SALT lane clears — **money and mortality survive the
relaxed producer identity.** But the cultivation is fluid: at any instant only ~5% cultivate (rolling
share settled), yet the membership rotates rapidly — churn ≈ 23–24 enter/exit transitions per
ever-cultivating non-lineage colonist over 1600 ticks, and *every* non-lineage role dips in at some
point. So the honest reading is *"everyone occasionally self-provisions under acute hunger, then returns
to buying,"* not *"a food-producing class self-forms."* S22a **dissolves the lineage privilege** —
cultivation is an endogenous survival behavior available to all under pressure — but it does **not**
demonstrate a stable, sticky division of labor (that is deferred to S22b+, along with profit-driven role
drift, specialized-producer entry, and a global role chooser). This endogenizes cultivation
*participation*, not the full vocation topology.

**Controls** (classify, not tune): the pinned-topology baseline still succeeds (the S21h 12/18);
money-machinery-off fails to promote; low/no grain-flow does not fake success (everyone cultivates,
nothing trades — a commune collapse); the mortality-off sanity variant succeeds. **Two control
findings** (Codex review-of-results, reported not forced): (i) the **no-hysteresis control creates no
distinct failure regime** — the headline already churns far above the oscillation limit, so removing
most of the hysteresis leaves aggregate stability intact while per-agent churn stays high in both; the
hysteresis is *not* load-bearing for aggregate stability here; (ii) the **no-emergency-floor control
does not reproduce the S21g cull** under endogenous entry — relaxing eligibility makes cultivation
itself a survival path, so the emergency floor is no longer the sole demand-side bridge. Both are honest
findings about how the relaxed topology changes the colony's survival structure. Codex review-of-results:
PASS-WITH-CAVEATS (no P1 code defect; the "stable class" framing was downgraded to fluid participation,
per the wording above).

---

## 10. Accumulated advantage alone does not produce occupation (S22b)

S22a showed cultivation is *fluid* participation, not an occupation. Codex's read was that hunger
pressure produces survival behavior, not specialization, and that the minimal **authentic** mechanism
for stickiness is **role-specific accumulated advantage** (capital/skill lock-in), not a generic
switching penalty. S22b tests the cleanest such mechanism: a default-off, per-agent **cultivation
skill** (born 0) that accumulates on *realized* cultivation output and slowly decays otherwise, and that
raises only the **grain hauled per cultivating trip** — the one conservation-safe lever (a bigger
debited draw on the conserved grain node, routed through a gated per-trip harvest-room override that
never mutates the agent's permanent carry capacity; the 1:1 grain→bread recipe is untouched). The whole
question hinges on the lever actually *biting*, so the suite carries a mandatory non-vacuity test.

**Verdict: `NoStickinessDespiteSkill` across all seeds — and it is a deep, well-isolated finding.** The
lever bites: the non-vacuity test passes on every seed (a max-skill cultivator harvests strictly more
grain — 144 vs 72, the 2× per-trip haul — and produces strictly more bread, ~124 vs ~72, than a skill-0
cultivator, under matched conditions over the same horizon). Money, mortality, provenance, and
conservation all survive. **But accumulated harvest-efficiency advantage does not change the
entry/exit dynamics:** under S22a's fluid hunger-driven participation, agents still rotate into and out
of cultivation on hunger regardless of skill, so per-capita churn stays at the matched-seed S22a
baseline (no fall toward the pre-registered 0.5× drop bar) and no persistent membership cohort forms.

The controls **isolate the mechanism rather than tune it**: even where skill *matures* —
`skill_gain=100` drives skill to ~995 (a mature cohort of 4–5 taking ~40% of harvested grain, a
diagnostic upper-bound), and the **no-decay** control ratchets skill to the cap (~39% grain share) — the
verdict is *still* `NoStickinessDespiteSkill`: no persistent cohort, churn unchanged, no monopolization.
So it is not that skill cannot accumulate; it is that **productivity-while-cultivating does not make an
agent decide to *stay* a cultivator** when hunger is what gates entry and exit. The boundary is named
precisely: occupational stickiness needs a mechanism that changes the *decision to stay* — heritable
skill, durable capital, or a profit-driven role chooser (S22c+) — or a participation regime that holds
an agent in cultivation long enough for advantage to matter. The robustness sweep maps the edges (a
starved grain node tips to oscillation; low/no grain-flow correctly classifies commune collapse, not
faked success). All goldens byte-identical; conservation preserved by construction. Codex
review-of-results: PASS-WITH-CAVEATS (no P1/P2 code-correctness defect — the over-carry path is
conserved; three P3 framing fixes folded in, incl. clarifying the churn metric).

This is the paper-strengthening outcome Codex predicted either way: a clean negative that **names the
next necessary condition** for an authentic division of labor.

---

## 11. A realized monetary stay-decision is not enough either (S22c)

S22b named the next condition: occupation needs a mechanism that changes the **decision to stay**, not
just productivity-while-in (the cultivation *exit* was hunger-only). S22c is the smallest authentic such
mechanism: a default-off **profit-driven retention** rule that, **only after money exists**, lets a
cultivating agent remain past the normal hunger-exit when its **recent realized cultivation-sale return
≥ its outside option**. Entry stays hunger-gated — *hunger discovers the role; money makes it
(potentially) persistent.* The signal is per-agent **cultivation-sale proceeds** attributed at sale-time
to the original producer (drawn from the seller's own `produced_lots`, ignoring resold/minted bread) over
a rolling 48-tick window, compared as a per-tick *rate* to the agent's realized outside rate (or a colony
reference). The hard anti-circularity guard: the rule is inert until `current_money_good() == Some(SALT)`
and the return windows fill only from post-promotion spot sales.

**Verdict: `NoStayDespiteProfit` across all seeds (skill-off headline and skill-on variant) — and,
critically, the signal genuinely BITES.** The mandatory non-vacuity test shows a real *counterfactual
exit flip* (a post-money agent past its hunger exit is retained where the matched flag-off run exits),
the cultivation-proceeds signal discriminates across ~20–24 agents, 4–7 agents are retained at any time,
and the retained cohort's grain share rises to 0.06–0.26 — all while SALT promotes on clean
`SelfProduced` bread, mortality is survived, and conservation holds. **But the realized monetary
stay-decision still does not produce occupation:** per-ever-cultivating churn falls only ~2.7 → ~2.4
(short of the pre-registered 0.5× drop bar) and *no persistent membership cohort forms*. A return-window
sweep (12/24/48/96) and a permissive sensitivity all stay `NoStayDespiteProfit`. The controls isolate
the mechanism cleanly: `signal-inert-pre-money` (every retention is post-money — anti-circularity holds);
`zero-returns` → SignalVacuous (the *signal*, not the rule's mere presence, drives any retention);
flag-off reproduces S22a; low-grain → SignalVacuous/commune. Codex review-of-results: PASS-WITH-CAVEATS
(no P1/P2 defect; the attribution, anti-circularity gate, and counterfactual flip all verified sound).

So the role-topology arc has a clean three-step shape: **hunger discovers the role (S22a, fluid) →
accumulated productivity doesn't change the exit (S22b, no stickiness) → even a realized profit *stay
incentive* retains only marginally (S22c, no-stay-despite-profit).** Each lever *bites* yet none yields a
durable cultivator class — the consistent signal is that occupation needs **durable lock-in** (heritable
craft across generations, or sunk role-specific capital that makes *leaving* costly), not a stronger
in-the-moment incentive. S22d then tested the durable-lock-in hypothesis itself.

---

## 12. Even sunk, owned capital does not produce occupation (S22d)

S22c named the candidate: durable lock-in (sunk, asset-specific capital). S22d builds it — a default-off,
buildable, **durable, agent-owned, role-specific cultivation tool** (a "plow"): a cultivator that
sustains realized output (a new tenure counter) invests a sunk WOOD+labor cost into a durable owned tool
(a dedicated good + `BuildCultivationTool` template + a separate pre-money build phase, never the
money-gated producer-capital path). The tool raises **only its owner's** grain-haul ceiling **while it
cultivates** (asset-specific, owner-exclusive, conservation-safe — a bigger debited node draw, the 1:1
recipe and `produced` accounting untouched), so the owner's durable comparative advantage flows through
the *unmodified* S22c profit-stay — no fiat flag, no exit edit.

**Verdict: `NoStickinessDespiteCapital` (4/5 seeds; `CapitalLeverInert` on the 5th where no tool
happened to form).** The lever bites *hardest* of the arc: the non-vacuity test passes every seed (a
tool owner harvests 7200 vs 2400 grain and bread under matched opportunity), and owners durably
out-produce — owner bread ≈6.4k vs ≈71 for the transient non-owners, owner grain share up to **0.71**.
Yet it still does not produce occupation: per-ever-cultivating churn falls only ~2.5→~2.3 (short of the
0.5× bar) and no persistent owner-cohort of four forms. **The WOOD-poverty confound is resolved by the
sweep:** the headline already uses a *cheap* tool (`tool_build_wood=1`, so capital forms), and across
`tool_build_wood ∈ {0,1,4,16}` × `haul_ceiling ∈ {1,2,3,6}` owner-share stays a tiny minority
(0.00–0.10) with no four-owner cohort even when owners take 41–71% of the grain — and at the highest
boost the buyer side collapses toward **monopolization** rather than a healthy split. The real boundary
is a **chicken-and-egg**: the lock-in asset can only be *earned by already sustaining* the fluid role, so
a rare one or two agents capitalize and dominate, never a class. Controls isolate it cleanly:
productivity-only (same boost to all, no owned asset) is not sticky; non-durable/rented (tool consumed
after one use) is not sticky; zero-build-input and the capital-alone (profit-stay-off) variant are
`CapitalLeverInert` across all seeds. Conservation, `bread_minted_max==0`, the tool-stock accounting
invariant (`built−destroyed==stock`), and a `plow_never_trades` guard all hold. Codex review-of-results:
PASS-WITH-CAVEATS (no P1; the negative is honest if **bounded** to *capital earned from within this
fluid, WOOD-poor regime* — it does not rule out pre-built/endowed, credit-financed, or
inheritance-heavy capital producing a class).

S22d named the remaining escape — capital that is *endowed/inherited* rather than earned from within —
and S22e tested it.

---

## 13. Even endowed, inherited capital does not produce occupation (S22e)

S22d's boundary was a chicken-and-egg: earned capital can't form a class because acquiring the lock-in
requires already sustaining the (un-sticky) role. S22e supplies the canonical escape — give the lock-in
**up front** and let it pass **down a lineage**. A default-off gate endows a minority of lineage
households with a durable plow at generation (deterministic hash selection, counted in the initial
conservation baseline) and adds a **plow estate-routing switch**: tools already inherit to the household
heir via the existing estate path, so the lever toggles whether plows keep that heir route (inheritance
on) or are forced to the commons (the falsifying control). Everything else is S22d/S22c unchanged — the
owner-exclusive haul boost, and stickiness only through the unmodified profit-stay (no exit edit, no fiat
flag). Endowment is restricted to lineage households (inheritance needs a household), so the question is
honestly about an endowed **dynastic/lineage** class, not a non-lineage occupation; the base is expanded
to `ROSTER_HOUSEHOLDS = 8` so the cohort bar (4 owner lineages) is reachable.

**Verdict: `NoStickinessDespiteEndowment` across all five seeds.** The lever bites *massively* — every
seed passes non-vacuity (the endowed owner out-produces a no-tool cultivator ~3×; **641–681 real
plow→living-heir inheritance transfers per run**, and those heirs cultivate; an owner enters the
retention signal) — and the precondition holds (the gate-off expanded base promotes SALT, sustains
mortality, keeps provenance clean, shows no cohort with high churn, buyers materially buy). Yet even
capital given **up front and inherited** does not retain: churn stays ~1× the matched baseline (not the
≤0.5× bar), cultivation share settles ~4%, and **no persistent owner-cultivator lineage cohort forms
(0/8)**. The result is genuine, not an unreachable bar (Codex verified the metric is feasible): across
the full `endowed_tool_count` sweep (1→2→4→8, owner-lineage share 0.12→0.25→0.50→**1.00**) the cohort is
**flat 0/8** and cultivation **flat ~4%** — and even at *universal* ownership (owner id-share 0.59, owner
grain share 0.79) owners do most of the cultivating but **no lineage persists** ≥50% of the final window;
they rotate. The binding constraint is the **hunger/profit exit**, which rotates owners out regardless of
whether the capital was earned, endowed, or inherited — not capital supply. Controls isolate it
(no-inheritance and productivity-only not sticky; too-many-tools → `UniversalOwnership`; no-endowment →
`EndowmentLeverInert`). Money + mortality + clean provenance + conservation + the tool-stock invariant
all hold. Codex review-of-results: **PASS-WITH-CAVEATS** (no P1/P2; bounded to *this endowed/inherited
plow institution in this configured WOOD-poor, mortality-on colony* — NOT a universal claim about capital
or inheritance).

**Through S22e the role-topology arc is a clean five-step negative** — hunger, accumulated skill, a profit
stay-incentive, sunk *earned* owned capital, and even *endowed + inherited* capital each *bite* but none
converts fluid participation into a durable division of labor. The decisive shift S22e adds: the boundary
is **not** the chicken-and-egg of *acquiring* capital (S22e removes that) — it is that the active
hunger/profit **exit regime rotates cultivation regardless of who owns the means**. The remaining named
condition is an explicit **role-choice / role-assignment institution** that overrides that exit — and
S22f tests exactly that.

---

## 14. An exit-overriding voluntary institution forms a stable occupational core — the arc's turn (S22f)

S22e named the boundary: not capital of any provenance, but the **exit** itself. S22f is the first lever to
touch it — a **voluntary fixed-term cultivation commitment** (Codex-scoped). Post-money, an eligible agent
whose own realized cultivation-return signal (a reusable predicate over the same S22c proceeds/outside data,
*not* the exit helper) clears its outside option may **choose** to commit to cultivation for a fixed term;
while committed, the hunger/profit exit **cannot** turn cultivation off; at expiry it re-decides from fresh
returns (a tracked renewal only if the signal still clears). It is the first and only exit edit in the arc,
gated entirely behind voluntary, signal-cleared, post-money entry; per-agent commitment state steers
`cultivating` (never `Vocation`), digest tag 12 ON-only; the headline runs on the expanded
`ROSTER_HOUSEHOLDS = 8` base with **no capital** (so any stickiness is the institution, not capital + a
contract).

**Formal verdict (by the predeclared aggregate-churn bar): `NoStickinessDespiteCommitment` 4/5 +
`TermTooShortFinding` 1/5 — a sixth classified negative.** But the formal label sits on top of the arc's
**first genuine positive sub-result**, and that is the real story. For the first time an institution
produces a **persistent, renewing, minority committed cultivator core with a working two-tier division of
labor**: 159–450 agents *voluntarily* commit per run (each traceable to its own cleared signal), ~1800–2100
eligible below-floor agents *decline*, 14–30 distinct committed ids cultivate ≥ ½ the final window (every
one has renewed from a fresh post-expiry signal — a bounded **minority**, commit-share 0.07–0.20), the
committed core takes 0.85–0.95 of grain, and a **fluid non-committed buyer majority survives and materially
buys** (17k–26k post-promotion). Money promotes, provenance is clean, mortality and conservation hold. The
**only** unmet success clause is aggregate per-ever-cultivating churn (2.67–2.75, not ≤ 0.5× baseline) —
and it fails *precisely because the model now has a two-tier structure*: a stable committed core plus a
fluid tier that still churns, and the aggregate (designed for the all-fluid S22a–e regimes) is dominated by
the fluid majority. Per classify-not-tune we keep the predeclared negative label rather than relabel it
`RoleStickySuccess` post hoc — but the honest scientific result is that **S22f is the arc's turn: the first
lever to stabilize an occupation at all.**

It is genuinely *not* a re-pin (Codex review-of-results: PASS-WITH-CAVEATS, no P0/P1): the `fiat_pin` control
classifies `RePinScaffold` (forced, signal=0, no fresh-signal renewals), `unprofitable_offer` gets zero
uptake (`CommitmentUnchosen`), `nonbinding_term` (=1) forms no persistence, and the voluntary headline has
~1800 below-floor decliners + a live fluid remainder. A separate composition observation: commitment **+**
capital (the earned/endowed secondary variants) tips into monopolization — the committed core takes all
grain and the lineage goes extinct — a cull regime, reported as its own finding, not the no-capital
headline. The honest frame for the whole arc: **five levers that leave the exit intact each fail to produce
a division of labor; the sixth, which overrides the exit by voluntary contract, finally produces a stable
occupational core and a two-tier market — though not a colony-wide fall in occupational churn.** Occupation,
in this model, needs an institution that changes the *exit*, and even then it stabilizes a *core*, not the
whole colony.

---

## 15. Private land tenure as an exit cost — a use-it-or-lose-it property rule *thrashes* (S23a)

S22f showed a *contract* (voluntary fixed-term commitment) can make the exit costly enough to stabilize a
core. S23 opens the **private-property arc** and asks whether the canonical real-world exit cost — **scarce,
excludable, losable land** — does the same. The whole S22 arc ran on a world where the means of production is
a *commons* (a `ResourceNode` has no owner; a lapsed farmer re-enters for free), so S23a switches on the
missing precondition: grain plots become **heterogeneous, excludable, claimed by money-free homesteading
labor, harvested owner-only, lost if left idle, inherited** — with the re-entry penalty made **spatial**
(abandon your good central plot and a nearer agent takes it; you can only re-homestead far, poor land), which
sidesteps the money-bootstrap trap. Only the ownership layer is new; the spatial substrate (heterogeneous
node quality, distance, pathfinding travel cost) already existed.

**The arc's first methodological lesson — a confound caught and corrected.** S23a take-1 returned
`HardBarrier` across the board, which would read as "private land closes entry." But the colony had ~48
agents and only ~12–24 plots, and the sweep never varied *total land* — so open entry was impossible *by
construction*, and the verdict was a **capacity artifact**, not an economic finding (caught in
review-of-results, not accepted). Take-2 added a **population-scaled total-land axis** (total plots
{12,24,48,96}); `HardBarrier` then **vanishes** once adequate viable marginal land exists, confirming the
take-1 result was an artifact. (A second catch: a verdict mislabel — the classifier had called the
churn-didn't-drop case `CommonsEquivalent`, but a regime with churn ~10× the commons baseline is the opposite
of "title inert"; corrected to `NoStickinessDespiteLand`.)

**Verdict (take-2, terminal): `NoStickinessDespiteLand` across {3,7,11,19,23}.** With adequate land and
genuinely open entry (viable marginal plots 6–10, observed non-owner claims, buyers survive and materially
buy, money promotes, conservation/provenance/registry guards hold, mechanism non-vacuous), private
owner-exclusive **use-it-or-lose-it** tenure still does **not** stabilize an occupation — it **thrashes**:
plots are claimed → lost-on-idle → reclaimed-by-another in rapid succession, so churn *explodes* to ~26–27
per ever-cultivator vs the matched commons baseline ~2.6 (~10×), owner share runs 0.75–0.80, and no
persistent bounded-minority cohort forms. No success window appears anywhere in the capacity grid. Controls
separate cleanly (`property_off`/`non_excludable_deed`/`free_reclaim`/`no_forfeit` → `TenureLeverInert`).
Codex review-of-results: PASS after the relabel.

**The lesson — the exit-cost institution's *design* matters.** S22f's *binding voluntary fixed-term*
commitment stabilized a core; S23a's *involuntary forfeiture* land rule **destabilizes** (thrash), even
though both make leaving costly. Making exit costly is necessary but not sufficient; the cost has to bind in
a way that doesn't itself churn. A non-forfeiting title, or a money land-market that capitalizes spatial rent
into a price (so land is *sold*, not lost-on-idle), is deferred to **S23b**.

---

## 16. A post-money land market goes *thin* over owner-dominance — the other property failure mode (S23b)

If S23a's forfeiture rule was too *harsh* (you lose land by not working it), S23b tests the canonical,
gentler property institution: **alienable, scarce, illiquid land priced *after money exists*.** Pre-money the
colony homesteads as before (idle-forfeiture off from tick 0, so SALT still bootstraps from `SelfProduced`
barter); **post-promotion**, plots become assets **bought and sold for SALT** at an **endogenous** price
(capitalized from each plot's realized grain yield + local sale history), holding a plot costs a disclosed
**carrying cost**, leaving means **selling** (not forfeiting), and re-entry means **re-buying** — so a lapsed
farmer who sold its land and spent the proceeds on food is **priced out** of comparable land. This *budget
hysteresis* is a genuinely new stabilizer: not S22f's contract, not S23a's forfeiture, but the everyday
illiquid-asset exit cost. The central methodological risk (and the bulk of the spec) was making the price
**endogenous** — capitalized rent, never a hardcoded "expensive enough to stick" constant, which would be a
fiat pin.

**Verdict: `LandMarketInert` across {3,7,11,19,23}.** The price *is* genuinely endogenous — good (high-regen)
plots trade ~86 SALT against marginal plots' ~1 (a rent-tracking gap), trades occur only post-promotion,
foreclosures fire, carrying costs accrue, priced-out traces exist, and conservation/registry/SALT-accounting
guards hold every tick. But the market is **too thin to be load-bearing**: only **5–7 title trades per seed**
(below the predeclared non-vacuity floor of 8), churn stays ~20 against the matched no-market baseline's ~21
(no fall), and **no stable owner-cultivator cohort forms** anywhere in the price-cap/carrying-cost sweep. At a
zero price (free land) trades jump into the hundreds but the rent signal vanishes (no hysteresis) — also
inert. So neither extreme stabilizes.

**The honest caveat — and what it reveals.** This is *not* a clean test of "land markets in a functioning
two-tier colony": the matched no-market baseline on this population-scaled S23a base is **already
owner-dominant and buyer-thin** (one food-buyer, owners taking ~95% of grain) — because S23a's private tenure
*already* collapsed the buyer side. S23b therefore tests whether an alienable market can *rescue an
already-collapsed private-tenure regime*, and the answer is no: it trades too thinly to rebuild a buyer
economy that private property dissolved. That narrower reading is itself the finding. Taken with S23a, the
**S23 property arc** delivers a clean pair of negatives: **private land institutions, in both forms tested,
fail to stabilize an occupation — forfeiture *thrashes*, an alienable market goes *thin* over the
owner-dominance that private tenure produces** — in pointed contrast to S22f, where a *voluntary contract*
preserved a working two-tier market. A land market over a deliberately *non-collapsed* two-tier base is
clearly-scoped future work, not a re-run of S23b. (Process note: the rb-lite review panel was misconfigured
this milestone — it carried a stale reviewer checklist from an earlier milestone — so the result was gated on
independent verification plus an adversarial review-of-results instead; goldens remained byte-identical and the
verdict reproduced deterministically.)

---

## 17. Can an institution *spread*? Endogenous commitment-norm propagation — a mixed result (S24a)

Every institution to this point — the exchange rule, the SALT anchor, S22f's commitment contract, the S23
property regimes — was *supplied*: switched on globally by a flag the experimenter set. The natural final
question is whether the institutional layer itself can **emerge**: can a *working* institution stop being
experimenter-universal and **spread through the population on its own**? S24a opens the **institution-selection
arc** with the cleanest version: take S22f's commitment contract unchanged, but gate its availability behind a
per-agent `adopts_commitment_norm` bit; seed a small deterministic minority; and let the norm spread by
**generic local imitation of observed success** — periodically a non-adopter copies a nearby agent's norm bit
if that neighbour is doing better on a *generic* survival score (alive / low hunger / recently fed),
**never** on "is a committer" or "commitment pays." The hard part, and most of the spec, was keeping that
non-circular: if the score read commitment identity or profit it would be a disguised fitness oracle, so the
score is normalized over generic observables only, a score-purity invariant forbids reading institution
fields, and a `random_imitation` null (copy an outcome-*blind* random neighbour) must fail to reproduce the
result.

**Verdict: a mixed finding, honestly `{3 UniversalCommitmentRePin, 1 DriftNotSelection, 1
InstitutionSpreadSuccess}` across the five seeds.** The norm genuinely spreads — a ~12-agent seed grows to
~50 adopters, non-seed agents enter real commitments and renew, a committed core forms, every copy is driven
by a generic observable (SALT contributed to zero copies), and money/mortality/provenance/conservation hold.
But the spread is *not reliably clean*: in three seeds adoption over-shoots 60% and the fluid buyer tier
collapses (`UniversalCommitmentRePin` — effectively re-imposing S22f-for-all); in one seed the **outcome-blind
random null reproduces the same core**, so the spread there is drift, not selection (`DriftNotSelection`); only
one seed shows the target — bounded adoption (57%), surviving buyers, and a core that beats its own random null
(`InstitutionSpreadSuccess`). So a working institution *can* propagate by genuine local selection, but under
**sticky (never-abandoned) adoption** it usually over-spreads or cannot be separated from drift.

**Two honesty notes that the rigor surfaced.** First, the rb-lite build died in its first iteration (the
orchestrator process was swept on the shared machine and the implementer orphaned and hung *after* the suite
passed), so there was no review panel; the result was gated entirely on independent re-verification plus an
adversarial review-of-results, which returned **FAIL as originally classified**. The original classifier used
an *aggregate* drift test (random must reproduce the core on *all* seeds to count as drift) that masked the
single drift-contaminated success; the fix made the drift comparison **per-seed**, which correctly demoted that
seed. Second, the `unprofitable_seed` control (a non-binding `commitment_term=1`) still *spreads the bit* —
because even a one-tick commitment lets an adopter cultivate and eat once, conferring a transient generic food
advantage — yet forms no core, which is its own small finding: spread of the *practice* is not the same as
emergence of the *occupation*. The clean positive test — **non-sticky / abandonable adoption**, which should
make the drift null clean and let adoption settle below saturation — is the clearly-scoped next slice (S24b).

---

## 18. Abandonable adoption *dissolves* the institution — a tragedy of imitation (S24b)

S24a's mixed result had a single named cause: *sticky* adoption, a bit that once set never clears, so
outcome-blind copying ratchets it toward saturation. S24b removes the confound in the cleanest way — adoption
becomes **abandonable**: each imitation step is now *bidirectional*, copying the better-off observed
neighbour's norm bit whether that neighbour is an adopter or not, on the same generic welfare score (a
committer who is not doing better simply drops the norm; abandonment inside a binding commitment term is staged
and applied at expiry, so no term breaks mid-way). The hypothesis was that this turns an outcome-blind null
from a ratchet into a random walk and lets the genuine signal settle at a bounded equilibrium — the arc's
potential first *clean* positive.

**Verdict: `NormDiesBack` 5/5 — and the way it fails is the finding.** With abandonment on, the norm dies back
**completely**: final adopters reach zero on every seed, and the only norm-flips recorded are abandonments
(`adopt = 0`, `abandon = 7–10`). No non-adopter ever imitates *into* the committed role, and the seed adopters
drop it at expiry. The reason is economically pointed, and visible in the metrics: **on a generic
individual-welfare score the committed cultivators are not better off than the well-fed fluid buyers** (buyers
run 37–48 alive with 15k–32k units bought — they eat plentifully by *buying*, while the cultivators carry the
production burden). So welfare-imitation flows *away* from the productive role: everyone imitates the
comfortable buyer, and the role that *sustains* the division of labor is the one no one wants to copy. S24a's
institution only ever spread because sticky adoption **ratcheted** it (seed adopters could not leave); remove
the ratchet and generic-welfare selection dissolves it.

**The insight — a tragedy of imitation.** *Generic individual-welfare imitation does not preserve a
division-of-labor institution when the producers who sustain it are not individually better off than the
buyers they feed.* Taken together, S24a (sticky → over-spread, indistinguishable from drift) and S24b
(abandonable → die-back) show that generic-imitation institution selection is a **knife-edge**: neither the
never-abandon nor the freely-abandon extreme yields a clean, bounded, selection-driven equilibrium. This is
not a failure of the test but a result about *selection*: an institution can be collectively productive and
still lose under individual-welfare imitation, because the payoff to *joining* the productive role is not what
imitation rewards. (Verified independently — the null *does* adopt and the sticky reference *does* form cores,
so the result is genuine, not a dead copy path; rb-lite converged clean in three rounds, and Codex
review-of-results confirmed the label and the reading.) The clean positive now requires a genuinely different
mechanism — **role-crediting / group-payoff imitation** (imitate what the *productive* agents do, or what
groups that contain them achieve) or **explicit adopt/abandon hysteresis** — which is the next slice (S24c),
not a re-run.

---

## 19. Group-payoff imitation also dissolves it — closing the institution-selection arc (S24c)

S24b's diagnosis was that *individual*-welfare imitation rewards the comfortable buyer, not the committed
producer. The natural repair is to change the **unit** success is measured over: if agents imitate the
practice of the better-off *neighbourhood* rather than the better-off *individual*, a group that internalizes
the producers' contribution — they feed the group — might carry the norm. S24c keeps S24b's abandonable
adoption but scores imitation on **local group welfare**: an agent selects the best-off nearby group by
generic welfare aggregates (alive share, hunger relief, food — never any commitment field), then copies toward
that group's **adopter-share gradient** (adopt if the better-fed group has materially more adopters than its
own, abandon if fewer). The score never reads institution identity — the group is chosen on welfare; only the
copy *direction* follows the visible norm distribution.

**This milestone earned its result through two review catches, both the kind the discipline exists to force.**
First, the mechanism was *mechanically dead*: the base colony's non-hauling majority shares one exchange tile,
so every "group" collapsed to the whole population and **zero** group-copy events fired — a spatial-degeneracy
artifact the reviewers caught by instrumenting the run, not a finding. Keying group membership on each
colonist's stable economic anchor (its home node) restored genuine distinct neighbourhoods, and the mechanism
then fired for real (ten group-copy events per seed, ~5000 covariance samples). Second, the first verdict was
*mislabeled* `GroupSignalVacuous` — but a run with positive group-copy advantages every seed and a positive
welfare↔adopter-share covariance in four of five seeds is not "no signal"; a signal that fires and selects
*away* is `NormDiesBack`. The adversarial result review corrected the label.

**Verdict: `NormDiesBack` 5/5.** The group mechanism fires and the group signal is present — adopter-heavy
neighbourhoods even tend to eat *slightly* better (positive covariance in four of five seeds) — yet every copy
is an **abandonment** (`adoptions=0, abandonments=10`), because the **best-welfare group is buyer-heavy**: the
best-fed neighbourhood is dominated by buyers who eat plentifully by purchasing, so the adopter-share gradient
points away from adoption everywhere and even the seeded adopters drop the norm. Group-welfare imitation does
**not** rescue the institution. (Scope, disclosed: the mechanism fires cleanly for the anchored agents; a
synthetic anchor for the tile-sharing majority was tried and rejected because it broke the null and
unprofitable controls, so S24c tests group-payoff as far as this base's spatial structure allows — a fully
spatially-dispersed colony is future work.)

**This closes the S24 institution-selection arc as a clean triad of negatives.** A working institution, made
available behind an adopted-norm bit and left to spread by *local welfare imitation*, does not stably emerge:
**sticky** adoption spreads it but is indistinguishable from drift and over-shoots (S24a); **individual
abandonable** welfare imitation dissolves it (S24b); **group** welfare imitation also dissolves it (S24c). The
unifying reason is structural: the value of a division-of-labor institution is **non-local** — it is realized
through *exchange*, flowing from producers to buyers across the market — so no purely *local* welfare
observable, individual or group, ever makes the producer role look best, and imitation-of-success drifts away
from the very role that sustains the institution. Selecting such an institution would require a signal that
sees past local welfare — a market-mediated or global payoff, explicit contribution accounting, or
group-level reproduction/selection — each a genuinely new mechanism, and the honest boundary at which this
study leaves the question: **the institutional layer can be *supplied* and can even be made to *spread* by
ratchet, but under non-circular local welfare-imitation it does not *select*.**

---

## 20. Revisiting private property with mortality and inheritance — two honest nulls (S23c, S23d)

The property arc (§15–16) left an unanswered objection. S23a's use-it-or-lose-it tenure *thrashed*, but was that the
fault of private property or of **insecurity** — a title you lose the moment you stop working it? And the whole
property arc ran on a world where the people who *owned* land and the people who *died and had children* were
different populations, so the one mechanism most economists would reach for — **inheritance** — never even
engaged. This short coda returns to property with a generational lens, and produces two honest nulls that sharpen
the boundary rather than crossing it. Neither is merged; both are preserved on branches as findings.

**S23c — secure, heritable title: the engine works, but the base makes it vacuous.** S23c builds the honest
counterfactual to S23a: a **secure** (never-forfeited) title plus a full **universal-heir inheritance engine**
(every dying owner has a determinable heir by a pinned deterministic order — live child, then nearest kin, then
household successor, then colony next-of-kin, else revert unowned) and a **partible** regime that splits a plot
into conserved fractional shares among co-heirs. The engine is correct — probe-verified by forced mortality, with
exactly-one-successor and no-dead-owner-plot conservation invariants — but the study is **`DisqualifiedNoInheritance`**:
on the shipped base it *never fires*. The reason is structural and worth stating plainly, because it had been
implicit in the whole arc: OIKOS runs **two disjoint populations**. The persistent cultivator-owners are drawn from
an **immortal** standalone roster (they cultivate every tick, so under homesteading they win and keep the plots) —
and they never age or reproduce. The agents who *do* die and bear children are the mortal lineage households, who
are hearth-fed consumers and rarely hold a plot at death. Owners ∩ reproducers ≈ ∅, so land is never bequeathed —
zero inheritance events across three hundred death traces. The heir engine is a working answer to a question the
base never asks.

**S23d — make the owners mortal and reproducing: the vacuity is solved, but the base is subsistence-bound.** S23d
is not a lever test; it is a **base-building** milestone whose only job is to make the disjoint populations one, so
that a later re-run of S23c would be non-vacuous. It composes already-verified seams — household production-for-
barter (S21f), hunger-driven cultivation entry (S22a), the own-labor emergency survival floor (S21h), homesteading
claims (S23a), and S23c's secure ownership substrate with forfeiture off — so that the **mortal, reproducing lineage
households are themselves the persistent cultivator-owners**. A strict owner-identity invariant guards against the
obvious cheat: an owner must be a lineage *reproductive actor* (in the birth/kinship graph), not merely something
with a finite lifespan. And it works, on its own terms: owners are genuinely mortal lineage reproducers (no immortal
and no non-lineage owner residue for a single tick), they die of old age, born-in-sim children grow up and take
plots, money promotes on self-produced bread — and **inheritance fires endogenously**, twenty-plus eligible owner
deaths with living heirs and real heir transfers, in normal play with no forced mortality. **The S23c vacuity is
genuinely removed.**

But the composed colony is **`DemographyBaseUnviable`** across every seed, and the reason is the deeper finding.
The economy is **subsidy-bound**: in the final window *all* consumption comes from the own-labor emergency floor and
non-owner buyers purchase *nothing* through money. When every agent can feed itself by its own labor, the owners'
cultivated grain is never worth buying — there is no gain from trade, so no producer/buyer money economy forms.
This is not a wiring artifact (the floor runs *after* market clearing and nets out what the market already supplied;
it does not pre-empt a purchase anyone wanted to make), and it should not be dressed up: money *promotes* here, but
without sustained exchange that is monetary classification, not a two-tier market. It echoes the oldest result in
the project — S21g's lesson that **subsistence redundancy must precede specialization**; a division of labor needs
self-provision to be *worse* than specialize-and-exchange, and here it isn't.

**The honest boundary, and one risk we have not retired.** Making landowners mortal-and-reproducing dissolves the
inheritance vacuity but reveals that *this* base — with an unlimited own-labor survival floor — is subsistence-bound,
so the generational tenure study still has no viable ground to run on. A second caution rides underneath: adult
lifespans here are short (a mean on the order of tens of ticks), and while S23d proves mortality no longer blocks
*inheritance*, it does **not** prove that short-lived owners can accumulate and trade a marketable *surplus* before
they die — the metrics show frequent turnover and real replacement, but also a lineage-continuity count that touches
zero, so surplus formation under mortality is an open structural question, not a solved one. The disciplined next
step is therefore **not** to tune the floor downward until a market appears — that is the exact knob-turning the
"classify-not-tune" rule forbids — but to introduce an independently-justified scarcity of the *outside option* (a
finite, regenerating rival commons in place of the unlimited floor), with controls that make it fail where it
should, and with new instrumentation for owner tenure, surplus-sold-before-death, and inherited capital. Until such
a base is shown viable on its own terms, the S23c generational study stays deferred. Two clean nulls: the
inheritance engine works but the old base couldn't exercise it; the fixed base exercises it but cannot yet sustain
the market that would give tenure something to bite on.

---

## 21. Scarcity of the outside option does not force the market — the missing piece is buyer income (S23e)

S23d's diagnosis pointed at one lever: the base was subsistence-bound because the own-labor survival floor was
*unlimited*, so self-provision was always adequate and no one needed to trade. The disciplined repair is to make
the outside option **scarce** — but by an independently-justified mechanism, not by turning the floor's knob down
until a market appears. S23e does exactly that: it replaces the unlimited floor with a **finite, regenerating,
non-excludable rival subsistence commons**, so subsistence access becomes *rivalrous* and private land finally has
a reason to be bought. The anti-tuning guard is load-bearing here and it held: the scarcity is a single fraction
`φ` of a **measured** baseline throughput `D0` (`r = φ·D0`; `D0 = 12768` is pinned to the S23d flag-off emergency
draw and guarded by a live-measurement test), and `φ` is **swept** across abundant, marginal, and scarce rather
than searched — so the result cannot be an artifact of a fitted parameter.

**No level of scarcity forms a market.** Abundant (`φ = 1.25`) reproduces the S23d subsidy-bound null (the control
behaves, survival ≈ 0.69). Scarce (`φ = 0.25`) is too harsh in the other direction — it collapses the money
bootstrap before any market can form (survival ≈ 0.17, money never promotes), a starvation-pressure regime rather
than the economic point. The informative cell is **marginal** (`φ = 0.5`): money *does* promote, the commons *is*
scarce, and the owners *do* produce and sell a surplus — and yet the living non-owner buyers buy **nothing**
(`buyer_bought = 0`, the whole diet still comes from the commons). Scarcity plus owner surplus, together, are not
sufficient.

**The finding names the true constraint — and it is neither scarcity, surplus, nor mortality.** An adversarial
result review confirmed with code evidence that this is not a wiring confound (the "hungry non-owner buys owner
bread to eat" path is real and reachable — it is simply not taken) and not the short-lifespan wall (owners
demonstrably accumulate and sell surplus). What is missing is a **demand-side income loop**: the non-owner buyers
have no sustained purchasing power — a one-time money endowment that depletes, with no wage, rent, or payment
stream to renew it — so when the commons runs short they cannot buy the owners' bread; they simply go hungry. On
this base, *replacing the unlimited outside option with a scarce one does not force a producer/buyer market,
because the demand side has no way to earn.* The property arc's generational strand has now walked its constraint
down to a single load-bearing joint: S23c (inheritance inert on disjoint populations) → S23d (populations fixed,
inheritance fires, but the base is subsidy-bound) → S23e (scarcity does not rescue it — the missing piece is buyer
income). The honest next step is not another property or scarcity lever but a **buyer-income / money-circulation
mechanism** (a labor market, or a wage/rent/payment loop) that gives non-owners recurring purchasing power; until
the demand side can earn, land tenure has no market to bite on. (Process note: this milestone's automated review
degraded — one of the two reviewers failed to launch — so the result rests on independent re-verification and the
second-model result review rather than the build panel; it is preserved as a branch-only null, not merged.)

---

## 22. The buyer-income lever, built — voluntary wage labor does not bootstrap the circular flow (C1)

S23e named the missing joint precisely: a **buyer-income / money-circulation mechanism**, a labor market or a
wage/rent/payment loop that gives non-owners recurring earnings. C1 builds exactly that — the first milestone of a
**civilization-core arc** (a C1–C10 roadmap; see `docs/spec-civ-core-roadmap.md`) — and takes it as far as a
voluntary wage market goes. On the S23e **marginal** rival-commons mortal-landowner base (φ = 0.5, the informative
cell: money promotes, owners hold a sellable surplus, buyers buy nothing), an owner may hire a hungry non-owner for a
money **wage paid *now* from the owner's own prior sale earnings** (an anti-subsidy retained-earnings ledger credited
only by realized bread sales). The worker's ask is the ordinal least wage that provisions a money want ranked above
Leisure; the employer's bid is a new **own-money** appraisal — the wage debited from present gold against the output's
expected sale proceeds as a dated receivable, with **no credit created** — imputed from the *last realized bread spot
price the poor buyers actually pay*. Everything is conserved (a dedicated money/escrow invariant beside the per-good
identity), post-money, byte-identical off-path.

The result, across all five seeds and the whole φ sweep, is a third, sharper null: **`WageMarketVacuous` — no
voluntary owner–worker wage contract clears at all.** Not `CircularFlowForms` (the hoped-for success), and not even
`WageInertDemandStillDead` (wages clear but demand stays dead): the wage market never opens, because the owner's
own-money willingness-to-pay sits *below* the worker's reservation ask. And the null is **economic, not a wiring
artifact** — a `FiatWage` control that *forces* hiring clears eight hires (with mortality and conserved escrow),
proving the matching and escrow machinery is fully reachable; the voluntary market simply does not cross. Nothing is
tuned: `circular_flow_forms = 0/5` at *every* swept threshold (the loosest — one hire, a 5 % wage-financed buy share,
any positive velocity) and at every φ (scarce collapses before money even promotes; abundant reproduces the null).
The two scaffold controls separate cleanly (`FiatWage`/`SubsidisedWage` → `WageScaffoldOnly`), and the no-wage control
reproduces the S23e null.

The reading is that the demand-side deficit is **self-reinforcing**, and voluntary bilateral wage contracting cannot
break it from the inside: an owner cannot pay a living wage because it cannot sell bread for enough SALT, because the
buyers are poor, because there are no wages — a bid–ask gap that will not close by itself. This is the employer-side
chicken-and-egg made concrete. A second-model result review confirmed it with code evidence (the employer bid is
genuinely own-money and grounded in the real realized price; ask and bid are commensurate total-wage bundles; no
smuggled credit; conservation and provenance faithful) and classified it **ACCEPT-AS-HONEST-NULL** with no
confound.

The scoping matters, and Austrian capital theory supplies it. C1 ruled out exactly **one** voluntary institution —
post-money **money-wage** contracts — on a base with no accumulated monetary savings. That is what the wages-fund
doctrine predicts (Böhm-Bawerk, Strigl): a wage is an advance of *present goods out of prior saving*, so where no
subsistence fund has accumulated, no money-wage market should form. Read correctly, the null **confirms the Austrian
sequencing** — capital accumulation precedes wage labor — rather than indicting voluntary exchange. The levers the
finding actually points to, untested and first in line, are therefore **voluntary**: **in-kind (natural) wages** —
the owner pays the worker in *bread*, collapsing what C1 measured as a *money* bid–ask gap, exactly how thin-capital
economies historically paid labor (the spec's "wages are a monetary phenomenon" gate was a modeling choice, and this
result suggests too restrictive a one); **share contracts / tenancy** — the worker works the owner's land for a
share of the output, requiring *no wage advance at all*, the institution that historically dominates precisely where
capital is too thin for advances (the C4 shape); and the **accumulation horizon** — whether a wages-fund can form
endogenously once lifespans and trade allow, after which money-wage labor has its Austrian preconditions. A state
that hires and spends first (a fiscal circuit atop the M21 result), or a credit advance against future output,
remain **interesting interventionist comparisons** — in the game the state is exactly that, an *optional
intervention the player can try*, never a requirement for the economy to live — but they are experiments beside the
voluntary levers, not the implied fix. C1 is preserved as a branch-only null (`feat/wage-labor-impl-rb`), not
merged — its spec merges only on `CircularFlowForms`, which it did not reach.

---

## 23. The no-advance contract clears — voluntary share tenancy opens, as transient scarcity relief (C1R)

The replan's first milestone (`docs/review-and-replan-2026-07.md` P1) built the labor institution that
needs no wages-fund at all: a **voluntary output-share tenancy**. A landless worker (the class the S23d
owner-identity design structurally excludes from homesteading — a disclosed scope condition) works an
owner's plot for a pinned, swept share of the realized bread. The owner side is honest by construction:
only **at-cap plots** may be shared — where further regen is literally being destroyed — with the
worker's draw bounded to the regen rate, so the owner's share is harvested deadweight, never a drawdown
of stock it could have used later (`share_stock_drawdown = 0` held everywhere). Both acceptances are
ordinal; no money is required (the phase is not promotion-gated — share tenancy is praxeologically
prior to monetary wages); nothing is advanced by anyone.

**The contract clears.** Across all five seeds at the marginal commons, 31–54 voluntary share contracts
per run form and move real bread — 600–6,250 loaves of worker share income per run, split at exactly the
pinned ratios across the share sweep — making this **the first voluntary labor institution ever to open
on a mortal base**, and doing so *pre-money-capable* and advance-free. The same-seed comparative cell
prints the money-wage result beside it: `WageMarketVacuous` on the identical base and seed. The C1
reading is thereby demonstrated, not just argued: the wage failure was an *advance/money* gap, not a
labor-exchange gap. Voluntariness shows twice — under an **abundant** commons uptake is exactly zero
(contracting is a genuine scarcity phenomenon, switched off by the worker's own outside option), and a
forced-share control separates as scaffold.

**But it clears only as transient relief — the honest other half.** No voluntary contract is ever
renewed, and none exists in the final window, so no survival lift over the no-contract control forms:
the classified verdict is **`ShareClearsButNoLift`** (clears, but does not renew or lift). The result
review traced the no-renewal to **economics, not wiring** (forced-share renewals prove the machinery
reachable): the binding margin is the worker's own outside-option gate — **the contract feeds the worker
out of the hungry eligibility pool by term end**, the same demand-preserving hunger cycle the base is
built on — and share bread **substitutes one-for-one for commons draws** up to immediate need *(corrected
by measurement in §24: substitution is real but small — see the correction note at the end of this
section)*, so consumption is re-sourced rather than raised. Labor demand on this base is *episodic by construction*:
workers cycle in when hungry, out when share-fed, back in when hunger returns (~2 contracts per worker
per run), and no persistent tenancy relationship forms. Disclosed caveat: the worker-side bread
acceptance is exercised but never binds once a worker is in the hungry pool; the observed binding
margins are the outside-option gate and owner at-cap availability.

The finding, scoped: *on this base the no-advance share contract does clear voluntarily and moves real
bread — but only as transient scarcity relief; hunger-gated eligibility plus immediate commons
substitution prevent persistent tenancy and survival lift.* Preserved as a branch finding
(`feat/share-tenancy-impl-rb`), not merged — its spec merges only on the full `ShareTenancyClears`. Two
follow-ons fall straight out of the traces: a **forward-provisioning persistence probe** (can a worker
*anticipate* returning hunger — an ordinal future want — so renewal is chosen *before* eligibility
lapses?), and **in-kind wages from the owner's bread fund** — because the share contracts have done
something quietly important: **owners now end runs holding a positive produced bread fund**, which is
precisely the wages-fund whose absence made the C1 money-wage market vacuous.

**Correction (P1.5, 2026-07-06).** Two statements above are revised by §24's measured telemetry.
(1) *Substitution:* share income does **not** substitute one-for-one for commons draws — the per-agent
attribution built in P1.5 measures cohort substitution at roughly **3–37%**; most share income was net
new consumption. C1R's missing lift is therefore explained by **income magnitude** (tens of contracts
moving small shares against a much larger commons flow), with crowd-out a minor contributor — the
fed-out mechanism above stands (now measured at ~100% of renewal fates), but the substitution half was
overweighted. (2) *A latent settlement bug:* C1R settled a dead party's pending contract grain only on
the **starvation** death path; an owner dying of **old age** mid-contract left the worker the full
pending grain instead of the estate's `(1 − s)` share. Fixed in P1.5 with a regression; C1R's verdict
and contract-clearing scale are unaffected (the forward-off control cells reproduce
`ShareClearsButNoLift`/`ShareVacuous` post-fix), but pre-fix worker-stock magnitudes carried a small
windfall bias, disclosed here.

---

## 24. The forward-looking worker rotates instead of renewing — provisioning for the future reshapes the institution it was meant to perpetuate (P1.5)

The persistence probe asked one question of C1R's no-renewal wall: is it **myopia**? The worker's
outside-option gate evaluated only *this tick* — a share-fed worker is briefly sated at expiry, exits
the eligible pool, and hunger's return finds the pairing dissolved. Since this engine's need law is
closed-form deterministic, the honest extension was available without smuggling anything: replace the
instantaneous question with a **term-horizon forecast of the worker's own need** — a pure integer
function of already-digested state (the hunger law, held-bread-first depletion, the engine-exact
commons recurrence over the eligibility roster), applied symmetrically to new contracts and renewals,
with a real ordinal leisure guard and no realized-history input. Alongside it, the milestone shipped
the telemetry C1R's review asked for: a per-cause **renewal-fate map** and per-agent **commons
attribution** (both slices behind `share_forward_provisioning`, digest tag 24, byte-inert off).

**The telemetry first — C1R's null decomposed into measured fact.** Every renewal hint's fate is now
classified; across all cells and both modes, **`renewal_fed_out` is ~100% of fates** (post-fix aggregate
5,495 of 5,537). And the substitution measurement *revised* C1R's story: crowd-out is 3–37%, not 1:1
(§23 correction). The C1R null stands, but its mechanism is now: episodic eligibility plus small
episodic income — measured, not inferred.

**The headline: the forward gate does not produce contiguous tenure — it produces rotation.** The
answer to "is it myopia?" is **no, and the proof is that removing the myopia does not create renewal**:
the fed-out fate *survives* the forward gate, because a worker ending a term holds its share income as
bread, and the term forecast honestly reports it covered for the coming term. **One term of work buys
one term of provisioned living — so contiguous renewal is never the chosen act, *rationally*.** What
the gate does instead is transform the institution's scale and shape: eligibility extends by tens of
thousands of worker-ticks (`forward_only` 2k–36k per run), contract volume rises 4–10× (54 → 460
typical), participation becomes near-universal (32 of 32 landless workers), worker share income rises
~10×, and worker consumption roughly doubles. The verdict distribution across all fifty forward cells:
**44 `RenewalStillDeclined`, 5 `ForwardGateInert`** (abundant commons — the gate honestly never fires
where the commons covers the term), **1 `StandingTenancyLifts`**. The emergent institution is a
**standing rotational labor market** — continuously re-contracting, rotating pairs — not standing
tenancies. Provisioning for the future, given to the worker as a decision faculty, reshaped the
institution rather than perpetuating its pairings: the praxeological texture of seasonal and rotational
labor, not of tenure.

**The second wall the probe exposed: tenure is mortality-bounded.** A renewal decision requires both
parties alive at expiry — and on this base they rarely are. In the long-term cells most contracts end
at the **death seam**, not the term boundary (term=24, seed 3: 1,172 contracts, only 55 live-live
expiries — owners die of old age mid-term). Even a worker who *wanted* contiguous renewal mostly has no
counterparty left to renew with. Contiguous tenure on a mortal base needs something no individual
contract can supply: **succession** — the heir assuming the relationship — which is exactly the shape
of the follow-on this names.

**The threshold-marginal positive, scoped precisely.** One cell — term=24, seed 3 — crosses the
pre-declared bar: `renewals_total = 1`, 19 standing final-window contracts, and **survival lift +8**
(32 non-lineage survivors vs 24 in the matched no-contract run). The bars (`MIN_RENEWALS = 1`,
`MIN_FINAL_OPEN_CONTRACTS = 1`, `MIN_SURVIVAL_LIFT = 1`) were set before any run, so the
`StandingTenancyLifts` label is honest — but it is a **threshold-marginal crossing inside a dominantly
rotational regime**, reported as such and not as robust standing tenancy. The lift itself appears in
two further cells (`survival_lift = 8` at seed 19, φ=marginal) and is real welfare: net-new production
from at-cap regen that the rotational volume mobilizes — eight colonists alive who starve in the
control.

**Build note (the pipeline working as designed).** The result review's first round REJECTED the
landing on a P1 it found in the *C1R base*: the old-age death path never settled a dead party's pending
contract grain (only starvation deaths did), a worker windfall that P1.5's death-dominated volume made
load-bearing. Fixed at the seam with a regression test; all traces re-derived post-fix; the
confirmation round accepted with no P0/P1. The classifier's honest-null routes did their job twice —
a mid-build `StandingTenancyLifts` headline was re-classified to `RenewalStillDeclined` by the *stricter*
final classifier, and the post-fix rerun then produced the single genuine bar-crossing.

The finding, scoped: *giving the worker a pure term-horizon forecast of its own need — provisioning for
the future, derived not configured — does not create contiguous tenancy on this base: it creates a
standing rotational labor market (near-universal participation, 4–10× volume, ~10× worker income, real
survival lift in pockets), because one term's share rationally covers the next term's need, and because
mortal counterparties rarely survive to a renewal decision. Contiguous tenure now has two named
preconditions this base lacks: a reason to prefer the same pair (none exists — plots and workers are
interchangeable here), and succession across owner death.* Preserved on
`feat/forward-provisioning-impl-rb`. The follow-ons fall straight out: **C1N in-kind wages** on this
richer base (owners now hold large bread funds — `owner_grain_settled` alone reaches ~70k in the
term=24 cells), and a **tenure-succession probe** (does the heir assuming the estate's live contract
turn rotation into tenure?).

---

## 25. The advance clears where money could not — in-kind wages confirm the wages-fund doctrine, scarcity-dependently (C1N)

C1's money-wage market was vacuous, and §22 scoped that to the Austrian **wages-fund doctrine**: a wage is
an advance of present goods out of *prior saving*, and the C1 base had no monetary fund (the money fund
exists only after SALT promotes and the owner *sells* bread). C1R then built a fund of a different kind —
owners came to hold produced **bread**. C1N asks the doctrine's question in its cleanest form: pay the
wage **in kind**, out of that real bread fund, and see whether the advance-based contract clears where the
*money* wage cleared zero. Mechanically C1N is the **fixed-wage twin of C1R sharecropping**: the same
cap-waste plot substrate, but instead of an output share the owner advances a fixed bread wage **up front**
(its floor is P1.5's own term-need forecast — the bread the worker needs to survive the term, since it is
fed only by the advance), the worker cultivates the reserved plot, and **100% of the product** goes to the
owner. Two plain conserved transfers, no escrow. Built on the decomposed base, reusing the isolated
`share_tenancy.rs` contract machinery and P1.5's forecast — the prior two milestones' seams composing
directly.

**The advance clears — and money's does not.** On the identical base and seed, the same-seed money-wage
comparative cleared **zero** hires (`WageMarketVacuous`, C1's null reproduced), while the in-kind advance
cleared **3–47 contracts per seed** at the marginal commons, moving real bread — the owner advancing its
own `SelfProduced` surplus (never minted, never endowment: `endowment_funded_hires = 0` everywhere), the
worker cultivating and surviving the term on the advance (`term_starvations = 0`), the owner capturing the
product. This is the wages-fund advance/money-gap reading **demonstrated a third time** (after C1's null
and C1R's share), now in its sharpest form: *the same labor exchange that cannot clear for money clears in
kind, because the in-kind fund exists and the money fund does not.* And the binding margin is the fund
itself: the dominant decline is `owner_insufficient_fund` (the productivity gate `Q>W` essentially never
binds) — **the wages-fund constraint biting exactly as the doctrine predicts**, the advance bounded by the
size of prior saving.

**Whether it *persists* is scarcity-dependent — the honest headline.** The classified verdict keys on the
final window (does hiring *sustain* into the last 400 ticks), and by that measure the marginal-commons
cells read `InKindWageVacuous` — but that is a **sustain** label, not a "no contract ever cleared" null
(47 contracts cleared mid-run in the very cells so labelled). The φ-sweep tells the real story: at the
**scarce** commons, 2 of 5 seeds land `InKindWageClearsAndLifts` — hiring **sustains** into the final
window (12–13 final hires) **and raises survival** (+2–3 non-lineage survivors over the matched same-φ
no-contract baseline: net-new bread from mobilized at-cap regen keeping colonists alive who otherwise
starve). At the **marginal** commons it clears transiently then fades; at the **abundant** commons no
contract forms at all (no scarcity, no advance demanded). So the honest statement is *not* "vacuous": **the
in-kind advance clears and confirms the wages-fund mechanism; it sustains and lifts survival where scarcity
is sharp enough, clears transiently where it is milder, and vanishes under plenty.** As with C1R and P1.5,
continuity then collapses — the same fund-exhaustion and death-seam attrition that fades the share form
fades the wage form — which is why the arc's next question is the death-seam/tenure wall, not another
contract variant.

**Wage vs share, honestly bounded.** Run beside the share contract on matched marginal cells, both
voluntary forms clear under scarcity (in-kind 3–47 hires, share 33–74 contracts) and both fade; the
scarce-φ sustain+lift is measured for the wage form but the suite does not pair it with a scarce-φ share
cell, so this is **not** a dominance claim. The honest reading: *both the fixed-advance and the
output-share form of voluntary labor clear on this base under scarcity; neither is shown to dominate the
other from this suite.* The Cheung contract-choice question — which form each side prefers — is reported as
matched-cell accounting, not adjudicated.

The finding, scoped: *paying the wage in kind out of the owner's real prior saving makes the advance-based
labor contract clear where the money wage — lacking a money fund — cleared zero, confirming the wages-fund
doctrine a third time; its persistence is scarcity-dependent (sustained with a survival lift at the scarce
commons, transient at the marginal, absent at the abundant), and the binding margin is the size of the
fund, exactly as the doctrine predicts.* Preserved on `feat/in-kind-wage-impl-rb` (built on the decomposed
`feat/settlement-decomp`). All guards hold (conservation, the bread-provenance identity, money invariant,
registry/owner-identity, the anti-scaffold `endowment_funded_hires = 0`, term-survival); goldens
byte-identical off; four xhigh spec-review rounds (two P0s caught before any build), rb-lite clean in 5,
result-review ACCEPT-AS-HONEST-FINDING with the framing correction folded here. The next probe the traces
name: the **succession / death-seam** wall — *why* the fund and the final-window continuity collapse, and
whether an heir assuming the estate's live contract turns transient clearing into standing tenure.

---

## 26. Succession removes the death wall — and standing tenure still does not form: the arc closes on the worker exit (C1S)

Four voluntary labor institutions now clear and then fade — the output-share contract (C1R), its
forward-looking variant (P1.5), the fixed in-kind wage (C1N) — and P1.5 had *measured* the dominant reason
they fade: contracts die at the **owner-death seam** before ever reaching a renewal decision (at term=24,
1,172 contracts against only 55 live-live expiries). C1S is the direct test of that wall. On a mortal
owner's death, instead of the live share contract dissolving, the **heir who inherits the plot assumes the
owner side of it** — a single in-place rewrite of the contract's owner (dead → heir) — provided the heir
re-consents (the plot is still at-cap wasted regen it would rather share than work) and the worker
re-consents (the same bread-ordinal acceptance). A voluntary re-formation at the death seam, not a forced
pin; conservation is a no-op (the contract's grain stays with the continuing relationship); it reuses the
now-decomposed `share_tenancy.rs` machinery and rides tag 23's already-digested owner field, so tag 26
carries only a flag byte.

**The mechanism works — heirs genuinely inherit the going concern.** Across all five seeds at both the
scarce and marginal commons, succession engages robustly: 1–76 contracts per run survive an owner's death
into heir ownership (not the disqualifying `SuccessionInert`), the reservation is re-established so the
worker keeps harvesting the plot, and every conservation, registry, and owner-identity invariant holds.
The two re-consent gates both bite and are genuinely voluntary: heirs decline 1–9 times a run (preferring
to work the inheritance themselves rather than rent it out — the honest "reason to prefer working it"), and
workers decline re-consent 5–138 times a run.

**And standing tenure still does not form.** On *every* succession cell — both φ, all seeds — **no
succeeded relationship reaches the final window** (`final_open_succeeded = 0`; `post_succession_renewals =
0`), so the classified verdict is uniformly the pre-named first-class null **`SuccessionButStillTransient`**.
The reason is written plainly in the renewal-fate ledger: `renewal_fed_out == renewal_hints` in every cell
— **100% of expiring contracts fed the worker out of the eligible pool**, exactly the satiation exit P1.5
first isolated. Removing the mortality bound changed the *cause of dissolution* (contracts now survive
owner death) but not the *outcome* (they still fade at the next term boundary, because the worker no longer
needs the contract). **The owner-death seam was never the binding constraint; the worker's satiation exit
is.** A survival lift of +4 appears at the scarce commons — but it is the same transient scarcity relief
C1N and P1.5 give, measured against the matched no-contract baseline, and the succession-specific
classifier correctly refuses to call it standing tenure: it keys on succeeded relationships persisting or
renewing (`final_open_succeeded`), not on colony-global open-contract counts, so a seed with 137 open
contracts and a lift of 8 is still, correctly, `SuccessionButStillTransient`.

**The arc closes.** This is the fifth and decisive elimination in a single sustained inquiry into what a
*persistent* voluntary economic institution requires on this base. The occupation strand (S22) ruled out
every **incentive and capital** lever — hunger, skill, realized profit, sunk owned capital, endowed and
inherited capital — because each left the hunger/profit **exit** intact. The contract strand then ruled
out, one at a time, the candidate fixes for the exit itself: an output share clears but the worker is fed
out (C1R); extending the worker's horizon to a *term* forecast does not change that, it only rotates the
market faster (P1.5, ruling out **myopia**); paying a fixed advance in kind clears where money cannot but
fades identically (C1N); and letting the relationship **survive the owner's death** — ruling out
**mortality** — does not rescue it either (C1S). Every lever that leaves the worker free to exit when its
present need is met yields the same result: the institution *clears* (the exchange is real — the money-wage
nulls were a fund gap, not a labor-exchange gap) but does not *persist*. **The single binding constraint on
a standing occupational institution here is the worker's satiation exit** — the freedom to stop
contracting once fed. What would override it is, by construction, something that removes that freedom
(coercion, debt-lock, or an exogenous standing obligation) — which the study will not smuggle in under the
voluntary banner; naming that boundary precisely is the arc's result.

The finding, scoped: *succession makes a share contract genuinely survive its owner's death into the heir's
ownership — the mechanism engages robustly and conserves — yet produces no standing tenure, because the
worker-satiation renewal exit binds regardless of who owns the plot; mortality is thereby ruled out as the
persistence constraint, after myopia (P1.5) and the incentive/capital levers (S22), leaving the worker's
voluntary exit as the located, single binding constraint for this arc's institutions.* Preserved on
`feat/succession-impl-rb`. All guards hold; goldens byte-identical off; two xhigh spec-review rounds (a
same-tick death-race guard and a succession-specific classifier folded in), rb-lite clean in 2 rounds,
result-review ACCEPT-AS-HONEST-FINDING. Two disclosed P3s (a conservative same-batch heir-recompute that
can only under-count successions; an unexercised renewal-threading path — the primary signal is exercised).
The arc's forward door is no longer another owner-side contract lever: it is either an explicitly
exit-overriding institution (which must be framed as coercion/lock-in, not voluntary) or the pivot the
whole program was built toward — **C3R, mortal chain-producers** — now unblocked, since the wage/share
question it depended on is answered.

---

> **The C3R keystone arc (§§27–32, §§36–39) is consolidated as one argument in
> [`c3r-keystone.md`](c3r-keystone.md)** — *does production survive the producer?* The sections below remain
> the incremental, per-milestone record and the source of every number in that write-up.

## 27. The production chain dies with its producers — the keystone's first slice, an honest collapse (C3R.a)

The whole voluntary-labor arc (§§22–26) ran on a base with one quiet exemption: the grain→flour→bread
producers — the miller and baker who own the mill and oven — were **immortal**. They were generated as
non-lineage roster colonists with `lifespan: None`, skipped every tick by the old-age reaper. So the
economy that emerged, and the wage/share institutions probed on top of it, all rested on producers who
never died. C3R is the pivot the program was built toward: make the chain **mortal** and ask whether a
division of labor in *production* — the thing that makes an economy more than subsistence — can survive its
practitioners dying. C3R.a is its first, minimal slice: introduce producer mortality and *nothing else* —
no succession, no inheritance — and observe.

The design is deliberately one-variable. Under flag `mortal_chain_producers` (tag 27, flag byte only) the
seeded chain producers become **lifespan-only** mortals (they draw a lifespan from the demography's own
distribution; they keep `household: None` and their subsistence cushion, so no hearth coupling and no
digest change beyond the flag). The one companion change closes a confound the spec-review process
hammered through four rounds: producer *formation* — building a mill/oven, or adopting the miller/baker
role — is gated to **mortal agents only**, on both capital-build paths and role adoption. Without that
gate, the ~68 immortal gatherers and consumers of `frontier_capital` could quietly rebuild the chain and
*fake* a self-repair; with it, `immortal_producer_count` is provably zero, so any repair that happens is
genuinely mortal. The surrounding economy (immortal gatherers supplying grain, consumers buying bread) is
held fixed as a stable backdrop, isolating producer mortality as the single varied factor.

The result is uniform across all five seeds and unambiguous: **`ChainCollapsesOnProducerDeath`.** Producers
die of old age abundantly (130–174 deaths per run); the milling and baking stages cannot stay jointly
staffed and dwindle to a single surviving producer; bread output falls toward the floor. What makes the
finding *honest* rather than an artifact is the instrumentation around it. It is not a hidden immortal
reservoir (`immortal_producer_count` max = 0 everywhere). It is not a thin-population artifact (the mortal
builder/adopter pool stays healthy at 5–6, so the pre-declared `CollapseFromThinMortalPool` label is
correctly *not* triggered). It is not apathy — agents re-adopt the vacated role **125–171 times per run**,
frantically. And it is not a blanket investment freeze — mortal builders do complete the 16-cycle-payback
mill 2–3 times per run. The chain churns through re-adoption and the occasional rebuild but never
*stabilizes*: a producer dies before its capital pays back, each dead producer's mill sinks to the commons
(where no one can use it), and the next mortal must start the roundabout investment from scratch. Two to
three builds against ~150 deaths is the payback horizon biting exactly as Böhm-Bawerk would predict —
capital under mortality is only rational if it can be carried across the gap between generations, and here
it cannot.

One phrasing precision, per the result-review: on this designated-money base the *era rung* sits at Forager
throughout even when the chain is healthy (a known property of `frontier_capital`'s rung thresholds), so
the collapse is read off the **Capital-stage staffing** signal (both stages continuously manned) dropping,
not off an era regression — the classifier reads the stage trigger directly and the write-up says so.

This is the keystone's motivating null, and it names its own next two slices precisely. The chain cannot
persist because (a) the *role* is refilled only by frantic ad-hoc re-adoption, never smooth transfer —
**C3R.b, role succession** — and (b) the *capital* sinks to the commons on every death instead of passing
to a successor, destroying the payback horizon — **C3R.c, capital inheritance**. The satiation exit that
closed the voluntary-labor arc (§26) does *not* govern here: a chain producer is profitability-locked, not
satiation-gated, so the constraint C3R exposes is genuinely new — mortality and the payback horizon, not
the freedom to stop once fed. Spec impl-62, SPEC-READY after four xhigh spec-review rounds (each *removing*
mechanism until the minimal experiment remained), built over six rb-lite rounds, result-review
ACCEPT-AS-HONEST-FINDING with no P0/P1. Preserved on `feat/mortal-producers-impl-rb`.

---

## 28. Inheritance preserves the chain's structure but the subsidy it rides caps the flow — capital continuity is not productive use (C3R.b)

C3R.a's diagnosis was that the chain dies because a dead producer's mill sinks to the commons — capital
destruction. C3R.b closes exactly that channel with the cheapest faithful mechanism: give the mortal
producers reproducing households so a dead producer's mill routes to a live **heir** through the *existing*
estate seam, and the heir — now holding the mill — re-adopts the role through the *existing* mortal-gated S7
tool-holder path. No new succession code; the research confirmed the estate and re-adopt machinery already
compose, the only missing piece being that C3R.a's producers had no household for `heir_for` to resolve.

The first build of C3R.b was **rejected by result-review** — and the rejection is itself the lesson. The
mechanism worked perfectly (every mill inherited, every heir adopted) yet the chain produced zero bread, so
"inheritance is insufficient" looked true. But the response variable was *floored by the precondition*: the
producer-household **hearth mints free food, and at the pinned subsidy that mint floods bread demand and
kills the market before inheritance can be evaluated.** Pinning that subsidy was a classify-not-tune
violation. The revision sweeps it — the producer-house hearth `food_provision ∈ {0,1,2,3}` and the
producer-house cap `∈ {1,2,3}` — and the confound becomes the finding.

Across the sweep (SEEDS=[3,7,11,19,23], 1,600 ticks; conservation, registry, money, and
`immortal_producer_count = 0` all hold; the older bases stay byte-identical): at high subsidy
(`food_provision ≥ 2`) the hearth mint floods and *every* cell dies (`SubsidyFloodsChainDies`, bread 0, the
hearth-mint scaling 36k→55k tracking the collapse). At the un-subsidised end (`food_provision = 0`)
reproduction is too thin to supply heirs and the structure fails. In one **narrow viable window**
(`food_provision = 1`, `cap = 2`), in **4 of 5 seeds**, capital inheritance does something the chain has
never done on mortal producers: it keeps **both the milling and baking stages jointly staffed** for ~1,500
of 1,600 ticks — the keystone's first *structural* positive. The split verdict names it precisely:
`StructurePersistsUnderInheritance` (a staffing claim that deliberately does **not** require output),
orthogonal to a `FlowVerdict`. And on flow the verdict is unanimous: every persisting seed is
**`FlowCapped`** — bread ≈ 9, bread-per-staffed-tick ≈ 0.006. The stages are manned continuously and produce
almost nothing.

The mechanism of the inversion is measured, not asserted, and it is an *intrinsic bind*. Inheritance
sustains the chain's structure only because it keeps the producer households populated, and populated
households reproduce — 357 births in the viable cell versus 16 in the inheritance-denied control. But that
reproduction is exactly what carries the hearth subsidy that floods bread demand (the producer-house
hearth-mint telemetry, scoped to producer households, rises with the sustained population; the market
counters show a floored bread price and thin trade). The matched control makes the trade-off legible as a
clean contrast rather than a disqualifier: deny tool inheritance and the producer households die back, so
the chain runs on constant *re-building* instead — which produces real bread (≈ 1,869) but cannot hold the
stages continuously staffed (`StructureDoesNotPersist`). And the `cap = 1` no-reproduction control seals the
necessity: with no room for a child-heir there are no heirs, and inheritance cannot preserve structure at
all. So the two ways to run a mortal chain are in tension — **inheritance buys continuous structure at the
cost of flow; re-building buys flow at the cost of structure** — and inheritance's structural success is
inseparable from the demographic subsidy that suppresses its output.

This is the Böhm-Bawerkian point made mechanical from the other side: *having* capital continuously (the
tool and the role never lapse) is not the same as *using* it productively. Capital destruction was
necessary but not sufficient; fixing it exposes a demand-side wall. The finding is a **narrow, honestly
reported positive** — one subsidy point, 4/5 seeds, flow-capped throughout — not a broad claim, and it
redirects the keystone: the binding next constraint is not role succession (inherited tools already reach
heirs and re-adopt in the viable cell) but the **demand side** — breaking the coupling by which the
reproduction that supplies heirs also floods the market. Spec impl-63, v2 after the result-review reject
(the v1 mechanism was SPEC-READY in one round; the confound was a scientific-inference gap the *result*
review caught, and the v2 sweep-and-split revision passed a focused confirmation round); rb-lite clean in 2
rounds; result-review ACCEPT-AS-HONEST-FINDING. Preserved on `feat/mortal-producer-inheritance-v2-impl-rb`.

---

## 29. Income feeds the living but never funds reproduction — the prior-saving problem relocates to the family provisioning fund (C3R.c)

C3R.b left the keystone facing its demand-side bind: the reproduction that supplies heirs rides a hearth
subsidy that floods the market. C3R.c attacked it with the cheapest faithful circular flow — retire both
producer-side mints and provision the producer households from the producer's **externally-earned** bread
revenue. The design carried the plan review's P0 as a structural rule: an `external_earned_revenue` ledger
credited only by cross-household sales and split by buyer class, with **genuine** external revenue defined
as consumers + gatherers + lineage (producer-class recirculation tracked but excluded — so a circular-flow
*illusion* over the producers' own finite gold was pre-named `AccountingLoopOnly`, not success). The
provisioning loop itself was deliberately modest and un-smuggled: on a member's own *unprovided* bread want,
the producer transfers conserved gold to fund one loaf at the last realized price, and the member bids
through its own unmodified machinery. No pool, no bid override, no demand nudge; the cold start allowed to
bite.

The preregistered classifier returned **`EarnedIncomeInsufficient` in every headline cell** — but the
result-review required, correctly, that the formal label be kept distinct from the causal finding, which is
sharper and stranger. **Nobody starves.** With both mints retired, adults feed themselves at the floored
bread price out of their birth-gift gold — the headline transfer mechanism executed **zero times in all
fifteen eligible runs**. It is mechanically reachable (the branch is live by inspection; with a 16-gold
birth gift against a price of 1, the funding gap is simply never positive) — an economy that never demands
the mechanism built for it, the same shape as C1's unclearable wage. And it is also a revealed design
mismatch: reactive consumption finance could never have addressed the wall that actually binds, because
**what fails is reproduction**. Births collapse from 357 (hearth-on) to 1–5: the birth gate debits four
*saved* food units from the parent's stock, and present-hunger buying feeds but never *saves* — agents buy
a loaf when hungry and eat it; no one accumulates the four-loaf child-rearing stock, so no children are
born, no heirs exist, and the chain's structure dies exactly as C3R.b's no-hearth bracket did. The
prior-saving problem that C1 located in the wages-fund (a wage is an advance out of prior saving) relocates
here to its most elemental form: **a mortal economy whose agents demand only against present need cannot
fund its own reproduction.** Meanwhile the price hypothesis resolves negatively in both directions: with
the lineage surround mint present the market stays floored-but-active; with it reduced, the late-window
market dies outright — though producer extinction truncates supply first, so the ultimate
recurring-vs-depleting demand question remains open. Two genuinely positive fragments: flood retirement
*did* lift output while the chain was staffed (42 vs the mint-on reference's 9), and the observation-first
ledger slice answered a standing question — the **gatherers**, the one class with recurring earned income,
are the dominant genuine external buyers (87% of genuine revenue in the reference), not the depleting
consumers.

Disclosed limits (per the result-review): zero transfers cannot by themselves distinguish "gap never
positive" from "producer unfunded" (the affordability explanation is arithmetic-supported, not per-member
measured); the vocation-aggregated buyer-gold series is not clean external-consumer-depletion evidence;
`members_fed_by_purchase` counts purchase events, not distinct dependents; and a dormant ledger provenance
gap (same-household purchases skip without reattaching earned provenance) must be repaired before any
future *positive* provisioning run is trusted. The finding names its own next slice precisely — and it is a
*behavioral* one, the first the keystone has needed: **individual saving ahead of need** — a parent-facing
future-bread motive that purchases and retains the four loaves through the existing market (purchased stock
already passes the birth gate; nothing structural is missing). Spec impl-64, SPEC-READY after three xhigh
rounds; rb-lite clean in 2 rounds (codex + claude); result-review ACCEPT-AS-HONEST-FINDING with the
reframed headline. Preserved on `feat/earned-provisioning-impl-rb`.

---

## 30. Saving works as built and the trap holds — the keystone closes into a bootstrap/allocation trap (C3R.d)

> **⚠ PARTIALLY CORRECTED — see §40 (2026-07-29).** The measured null stands: the saving motive
> engaged and did not restore continuity. What is retracted is the *causal* attribution — "the stock
> unassembled for want of **winnable** bread" and "the saving bids almost never win" over-attribute,
> because the instrument behind them counted already-provisioned bidders as losers. **This section's
> own precise sentence is the closest survivor** — though read it as *too little* reaches saving to
> restore continuity, not *none*: the same record reports 3–7 attributable saving purchases and 0–3
> target assemblies. *"No uncommitted surplus reaches saving" is the
> precise statement — not, literally, that nothing exists to save.*

C3R.c named the missing behavior; C3R.d built it, as minimally as the engine allows. While a producer
household can still grow, its members carry the full four-unit `Next`-horizon bread want block — the same
scale-extension shape as a producer's input buffer: a real market bid through the member's own machinery,
plus reservation of the held stock against both the consume path and the ask ladder (without which a fed
parent's saved loaves would be auto-listed to feed the standing gold-savings want). No new parameter
anywhere: the count is the birth gate's own `child_food_endowment`, the trigger its own size cap. A
**sufficiency control** injects the four loaves directly — a conserved move of existing bread from the
richest out-of-household holder, rolled back on failure, mode-exclusive with the motive — to test whether
the birth gate is really the sole demographic blocker.

**The control's answer is emphatic, within its bounds.** At 690–730 otherwise-eligible opportunities per
run, possession of four loaves was the final missing birth condition every single time
(`failed_injected_births = 0`; the endowment block vanishes and the household size cap becomes the binder;
births rise from ~2 to 702–730 as cap-limited replacement throughput — *not* unbounded growth). The claim
is deliberately bounded: this is recurring out-of-household *redistribution*, not endogenous stock
formation — it proves the gate is locally sufficient, not that the market can produce or allocate the
stock, and the donors' class was not recorded.

**The motive, meanwhile, works as built and still cannot restore continuity.** It emits 384–540 wants per
run; only **3–7 attributable purchases** clear (attribution pinned to a pre-market snapshot so hunger
purchases cannot masquerade as saving); the stock reaches four 0–3 times; births never materially exceed
the no-motive reference. The four evidentiary seeds walk three different rungs of the pre-named ladder —
births resume but the structure still dies (seed 3), the race is lost outright (seed 11), the stock
assembles but births stay blocked (seeds 19, 23) — while the fifth (seed 7) is excluded by a pinned
precondition (its mint-on reference never persisted in the landed C3R.b either; a disclosed loss of one
seed, per the preregistered guard). The honest diagnosis is a **bootstrap/allocation trap**: final-window
chain production is dead, and the hearth bread that does survive in the economy does not become
reproductive stock in producer households — but the present telemetry cannot yet separate *insufficient
offerable surplus* from *priority loss to hungry buyers* (the market still trades ~590 loaves a run at the
floored price while the saving bids almost never win). "No uncommitted surplus reaches saving" is the
precise statement — not, literally, that nothing exists to save. Either way the circle holds: the chain is
dead for want of heirs, heirs absent for want of birth stock, the stock unassembled for want of winnable
bread, and bread unmade for want of a chain. **An individual saving behavior alone does not escape a
low-level equilibrium this deep.**

Process disclosures (required by the result-review): the build's review panel ended in a **consensus
failure** after seven rounds over one finding — the implementer had extended the earned-ledger to credit
cross-household *non-bread* sales (fixing a real C3R.c gap: a Miller's entire income is flour, and the
landed ledger never credited it), which the reviewer objected changed the preregistered bread-only
contract and could let producer-to-producer flour revenue bypass the accounting-loop guard. The
orchestrator adjudicated: the credit stands (income is income) but is now **class-tracked and disclosed**
as a post-preregistration, measurement-only ledger amendment — and the disclosed values settle the concern
empirically (producer-class non-bread revenue is 0–14 gold per run against 510–881 external; the bypass was
real in principle, negligible in practice). The `AccountingLoopOnly` verdict itself remains bread-only as
preregistered. The round-7 claude panel reviewer degraded to noise, so the gate ran on the codex review,
the orchestrator's independent verification, and this result-review. Known follow-up debt (verified,
non-blocking): assertions for the new counters, donor-class telemetry, a synthetic classifier table, and
ask/bid-loss telemetry to resolve the offer-scarcity-vs-allocation diagnosis.

The finding names its next lever precisely, and for the first time in the keystone it is **not another
individual behavior**: instrument the allocation contest (offerable bread, seller class, losing
birth-stock bids, competing `Now` demand), then test a coordination or transition institution — a household
or collective granary, a priority set-aside, the C3R.b hearth subsidy re-read as a *trap-escape*
intervention withdrawn after ignition to test hysteresis, or a finite initial stock bridge (which the
recurring control does *not* already prove sufficient). Spec impl-65, SPEC-READY after two xhigh rounds;
built via rb-lite over seven rounds ending consensus-failure, adjudicated and independently verified;
result-review ACCEPT-AS-HONEST-FINDING conditional on this narrowed framing. Preserved on
`feat/birth-stock-saving-impl-rb` (tip `45a922e`).

---

## 31. Why the saving bid loses — the trap is economic, correlated, and survives its sharpest challenge (C3R.e-obs)

> **⚠ CORRECTED — see §40 (2026-07-29).** The `GoldBind` family this section reads as a *loss* cause is
> not one: its dominant member is a bidder whose staple target was **already provisioned**, so no bid
> was warranted (**dominance measured on C3R.m's substrate, which restores the producer mint; it does not transfer to C3R.d's producer-food-mint-free base — the *defect* is substrate-independent, the *share* is not**). The instrument admitted already-satisfied members into its opportunity domain
> (`mod.rs:10015-10028`) — a validity defect, not a matter of interpretation. The raw shares and the
> `MixedDiagnosis` verdicts stand as measured; "every **failed** opportunity," the "three-way split of
> **economic causes**," and "correlated economic bottlenecks, microstructure minor" are retracted as
> stated. **The loss-renormalized split on this substrate is OPEN**, so the "no family reaches a
> majority" conclusion does not survive here. **[MEASURED 2026-08-03 — see §41: the split is
> `MIXED_NO_MAJORITY`, qualified by the impl-81 leaf defect.]** Text below left unrewritten as
> the record of what was claimed.

Before building any trap-escape, the program did what both the C3R.d result-review and the second-opinion
review demanded: it *instrumented the allocation contest*. A pure-observation slice — provably inert twice
over (the canonical digest with observation ON equals OFF plus a single two-byte tag emission, and a pinned
oracle re-runs the full C3R.d four-cell classification under observation and asserts the landed verdicts
and metrics reproduce exactly) — assigns every failed saving quote-opportunity exactly one cause, by pinned
precedence, from a four-record allocation trace of the market's own quote pass.

The diagnosis, on every seed, is a **three-way split of economic causes with the microstructure share
negligible**: roughly a third of failures are `NoBidPosted` under the bidder's own reservation/posting
logic (the GoldBind family — *not* proven literal gold scarcity; the reason sub-counts are not retained), a
third lose the price contest to higher-limit hungry bidders (AllocationPriority), and a fifth to two-fifths
find no purchasable offer (OfferScarcity — which includes priced-out asks, not only empty windows). The
family built to *disconfirm* the economic reading — arrival-order artifacts of the deterministic
double-auction queue — explains only **2–7%**. No family reaches the preregistered majority on any seed, so
the formal classification is `MixedDiagnosis` five times, honestly. The endorsed conclusion, verbatim from
the result-review: **"correlated economic bottlenecks, microstructure minor, direct provision as the
maximin next intervention."** The three families are mutually-exclusive *proximate* failure states, not
proven independent walls — near-zero upstream chain output could jointly generate all three — which is
exactly why the selected next lever is the one that bypasses all three at once (direct stock provision,
already gate-proven by the C3R.d sufficiency control) rather than a bet on any single margin, tested as
*ignition with a withdrawal/hysteresis bar* rather than assumed sufficient.

The slice also earned its keep procedurally. The first submission was **rejected** by the result-review for
a false-green hard guard — the five-seed oracle printed its expected verdict labels instead of computing
them (three pinned metrics underdetermine a four-cell classifier). The repair extracted the real C3R.d
classifier into a shared test module and asserts its computed verdicts, added table-driven tests for every
outcome branch including the payload-selection rule, and cross-checks the opportunity denominator with an
independent per-tick recount — all with the diagnosis shares byte-identical before and after, as pure guard
repair must be. Spec impl-66, SPEC-READY after three xhigh rounds (each catching a way the diagnosis could
have been *confidently wrong* — a temporally impossible taxonomy for an immediate-crossing market, a window
that would misfile the queue-loss signal, an eligibility filter that disagreed with the fills); rb-lite
clean in 5 rounds + a 2-round repair run; result-review REJECT → repair → ACCEPT-AS-HONEST-FINDING.
Preserved on `feat/saving-allocation-obs-impl-rb` (tip `06e3180`).

---

## 32. The escape experiment runs — and the demand horizon closes it before the question can be asked (C3R.e)

The keystone's endgame put the diagnosis-selected lever to the strictest test the program has
preregistered: three finite interventions — a one-shot conserved redistribution of twenty-four loaves at
tick 50, a generation-time additive endowment of the same size, and the landed C3R.b staple support pair
withdrawn whole at tick 400 — on two disclosed regimes, against a six-criterion hysteresis bar with a
launder-proof intervention-origin flag (surviving even market resale), global exhaustion with
estate-to-commons as terminal disposal, drawn-lot birth-funding attribution, the landed structure and flow
bars with an all-goods revenue leg, live external demand per window, and a matched no-ignition twin
compared over identical absolute intervals. Only `HysteresisHolds` — five consecutive six-lifetime windows
with all criteria met — was permitted the language of multiple equilibria. The stated honest default was
relapse.

**Neither happened. The ladder returned undetermined-class verdicts across the grid, and that refusal is
the finding.** No relapse was proven, and no claim that the trap is unescapable is licensed. What the
thirty-five runs establish: the redistribution failed its pinned dose precondition on every seed — not one
loaf moved, and the result-review's deterministic re-derivation found the deeper reason: **every original
producer founder is dead by tick 36**, so the tick-50 intervention arrived at households of heirs or
extinct lines (the exact split among empty households, gate blocks, and donor scarcity was not
instrumented — disclosed). Most durable-regime results were voided by the preregistered guard because
**permanent support itself failed structure on four of five seeds** — the composite durable regime (the
producer warmth expense plus doubled gatherers) was markedly less robust than the landed economy, with the
producer expense the leading mechanism though not a proven sole cause. And in **every eligible measurement
window that any cell reached, on either regime, external demand was dead** (`ExternalDemandDiedFirst` at
window 560 in most cells, at 160 in one; criterion v is not degenerately wired — it passes in seed 19's
early observation window before demand dies). The two remaining current-regime seeds never formed
structure inside the early observation grid at all (`IgnitionNeverIgnites` — a stricter early-window lens
than the landed C3R.b final-window bar, and one of the two seeds never persisted in C3R.b either). The
matched references stayed trapped ten out of ten.

The keystone therefore closes not with an answer to the hysteresis question but with the measured
demonstration that **the question cannot yet be posed in this economy**: the demand base dies before any
escape can be evaluated, every path in — support, redistribution, endowment — is intercepted by the same
mortality-and-demand arithmetic that built the trap, and the regime engineered to supply durable demand
undermined the producers it was meant to serve. The program's oldest wall — no demand survives; the S23e
finding, the C1 finding, the C3R.c finding — is now also, precisely and demonstrably, the wall in front of
the trap's exit. Disclosures: the A1 gate decomposition is unresolved verification debt; A2's first-window
inventory (12 of 24) reflects post-tick-0 sampling of deliberately front-loaded lots, source-rederived; a
result-neutral eligibility-boundary mismatch (A2 `start > 0` vs the spec's `≥ 0`) must be fixed before the
oracle is reused. Spec impl-67, SPEC-READY after three xhigh rounds; rb-lite clean in one round;
result-review ACCEPT-AS-HONEST-FINDING with the corrected framing. Preserved on
`feat/ignition-withdrawal-impl-rb` (tip `f6d68a4`).

---

## 33. The closed circulation — structure dies before the closure question can be posed (DH.a)

The demand-horizon frontier opened with a subtraction, not a construction. Three research probes had
established that the machinery of a closed multi-class circulation already existed and mostly already ran
in the durable regime: a good-generic order book, a live WOOD market, producer input purchases on the real
book, and an immortal buyer class (the gatherers) with recurring earned income — already ~87% of genuine
external bread revenue. What violated closure was the endowed, non-producing surround: the forty-four
chain consumers (a one-time purse and a finite wood battery, no earning stream) and the two legacy lineage
households with per-tick hearth provisions. DH.a's regime (impl-68, tag 34) is the durable stack minus
exactly that surround — consumers zero, the lineage households removed, and nothing else: no new
mechanism, no tuned parameter, the seven-field identity test asserting the constructor equals the durable
stack plus the preregistered edit list.

The closure claim was made exact and adversarially instrumented. An observation-only, all-population
provenance ledger tracks gold in earned/endowed buckets AND physical inventory in
endowed/acquired/own-produced origin buckets (the physical shadow exists because monetary provenance alone
is launderable: selling a construction-endowed loaf yields "earned" gold without any production — the
spec-review rounds killed that false green, and its cousins, seven rounds deep). A raw event tape emitted
at the committed mutation seams feeds two independent reducers — the production ledger and a
test-local reference that byte-matches every sale split, every window-boundary origin inventory, and
every debit family on a preregistered seed. Closure itself is a pure classifier over post-bootstrap
160-tick windows: CC0 (every required class alive all window), CC1 (own-production sale consideration and
market spending both positive), CC2 (zero endowed drawdown, monetary and physical), CC3 (zero drains into
the two write-only commons pools). Window [0,160) is excluded by a two-case proof — the economy's first
positive-consideration purchase must spend endowed gold, and a window without one fails the spend leg —
so the exclusion is forced, not chosen. A per-tick force-disable comparison proves the whole apparatus
observation-inert; the existing thirty-five-cell grid reproduces byte-for-byte against a golden captured
from the unmodified base (the reviewer authenticated it by rebuilding the archived base commit and
byte-matching its projection).

The verdict, on every seed, identically: **`ClosureStructureAbsent { first_window: 160, class: Miller }`.**
The class payload is the lowest-ordinal tie-break — BOTH producer classes have no living member by the
first classified window. The A1 gate decomposition on the closed regime reads `extinct=6`, exactly as on
the durable regime: all six producer households are gone by tick 50. The ladder beneath is subordinate and
unsurprising — A1 `IgnitionShortfall` ×5 with dose 0; B and A2 voided by `SupportOnControlFails` on four
seeds; on the one seed whose support-on control holds structure anywhere, `ExternalDemandDiedFirst` at
windows 560 and 160.

What the S-row permits, and no more: this closed regime cannot maintain its own class structure — the
producer lineages are extinct before the closure question can be posed. The contrast with the durable
regime is unpaired by design (removing the surround also removed 2,880 gold, forty-eight mouths, and
their RNG draws), so no causal claim about the removal is available. But the program-level synthesis
sharpens decisively: the wall in front of the trap's exit is not demand durability. Earned income
(C3R.c), the saving motive (C3R.d), finite ignition (C3R.e), and now a demand base that cannot
structurally die (DH.a) all fail at the same point — **no producer lineage survives to carry the
structure**. Reproduction, not demand, is the binding constraint. The frontier this selects: producer
succession and heir continuity first; estate recirculation and hoard carrying costs answer leak and drain
diagnoses that were never reached.

Disclosures: the run was rejected once at the results gate on three instrumentation findings (a
snapshot-inferred event tape, a recount sharing production helpers, a pipeline test exercising
duplicates) and repaired with the verdict grid byte-stable and a disclosed diagnostic delta of NONE;
the 60-run suite costs ~95s, with the inertness and recount checks separately disclosed at ~2s and ~1s.
Spec impl-68, SPEC-READY after seven xhigh rounds; build clean in five rb-lite rounds plus a two-round
repair; final RoR re-check ACCEPT with zero findings at every severity.

## 34. The reproductive-burden audit — the sampled wall persists at one loaf, not only four (DH.b)

DH.a ended on one exogenous number: the four-loaf birth-provisioning burden
(`child_food_endowment`), which simultaneously gates a birth, debits the parent, and endows the
newborn. The preregistered question was narrow and honest: is producer-lineage extinction on the
exact closed base robust to that configured burden, or is the "reproduction wall" substantially an
artifact of requiring one parent to hold and transfer four loaves at once? Sweeping imposed natural
data is not an institution, and the canonical value stays canonical regardless of outcome — a
passing lower value would be a sensitivity boundary, not permission to change the default.

The audit runs sixty cells on the exact closed base: burden q ∈ {0,1,2,3,4,8} × the two-field
saving arm {(false, Off), (true, Motive)} × the landed seeds [3,7,11,19,23], serial, seeds
outermost, q ascending, Off-then-On, 1600 ticks each, with the (q=4, Off) cell asserted
config-byte-identical to the landed `frontier_closed_circulation()`. Scoring is a NEW
succession-survival oracle: W=36-tick windows (the actual maximum producer lifespan), M=5
consecutive windows, per-seed start = 36×ceil((last_founder_death+1)/36), founders pinned to the
generation-time closure-registry snapshot of the six initial Miller/Baker ids. Four criteria build
the nested common-streak sets C ⊇ S ⊇ F ⊇ E — nonfounder continuity, causal succession (the real
seams' `ToolInherited`/`InheritedToolRoleAdopted` events joined on the same born-in-simulation
(class, heir, tool) with stage correspondence Miller↔mill↔`Vocation::Miller`+`RecipeId::Mill` and
Baker↔oven↔`Vocation::Baker`+`RecipeId::Bake`, evaluated once per streak with the successor's
execution inside it), staffed flow, and economically-funded births — classified highest-to-lowest
into a seven-rung ladder whose payloads name exactly what failed (per-class `SuccessionBits`,
ordered class sets, a `FundingBits` reason bitset). Birth funding rides a new provenance layer over
the DH.a machinery: every settled trade records the earned/endowed gold split at event time, food
lots gain a purchase identity (resale-overwritten) and an orthogonal
ultimate-construction-endowment taint (construction-set, never cleared, preserved through split,
inheritance, birth, and the market retag), and per-birth funding records join by identity only —
with buyer/good/aggregate-quantity validated at the purchase-credit seam and every corruption
condition a suite-failing hard guard. q=0 is capped: a costless cell that would reach rung 6/7
returns `CostlessReplacement` and carries no economic rank.

The grid is stark and uniform. At q=4 — and at q=8 AND q=3 — every seed, both arms: `NoBirth`.
Zero qualifying births in 1600 ticks; the endowment gate never clears once, three loaves as
absolutely as eight. At q ∈ {1,2} the demography restarts — 6–14 births per run — but
every cell lands `BirthsButLineageExtinct` with `MissingPrivateStreaks{Miller, Baker}`: neither
class ever holds even a PRIVATE five-window nonfounder-continuity streak, let alone a common one.
Only at q=0, the costless-birth reachability control, does the machine turn over: 702–720 births
per run, real inheritance→adoption→execution chains at the live seams, and on four of five seeds
the cells reach rung 5: seed 7 reports `FunctionalSuccessionFlowAbsent { classes: [Miller, Baker] }`,
while seeds 11, 19, and 23 report `FunctionalSuccessionFlowAbsent { classes: [Baker] }`. Continuity
and causal succession hold for both classes, but flow gaps remain in every candidate streak. On seed 3 all
of criteria 1–3 hold on a common streak and the cell caps at `CostlessReplacement`. The synthesis
row is therefore `CostlessOnlyReplacement`: among the tested burdens, replacement is mechanically
possible exactly when provisioning costs nothing, and every tested positive burden — including a
single loaf — is at rungs 2–3.
The `motive_effect` payload is empty in BOTH directions, which is a **rung-level null only**: the
saving arm changed no matched cell's verdict rung anywhere on the grid. It is not a behavioral
null. The On arm mechanically engages — its q-matched `Next` wants are emitted — and births differ
in two matched cells, both at q=1: seed 19 falls 13→12 and seed 23 falls 11→8. The suite now prints
the full paired table below (deltas are On−Off, seeds in the landed order [3,7,11,19,23]) and binds
every birth count together with its verdict in a committed 60-row golden:

| q | Off births | On births | paired Δ |
|---:|---|---|---|
| 0 | [707,705,702,720,717] | [707,705,702,720,717] | [0,0,0,0,0] |
| 1 | [10,14,13,13,11] | [10,14,13,12,8] | [0,0,0,−1,−3] |
| 2 | [6,6,6,6,6] | [6,6,6,6,6] | [0,0,0,0,0] |
| 3 | [0,0,0,0,0] | [0,0,0,0,0] | [0,0,0,0,0] |
| 4 | [0,0,0,0,0] | [0,0,0,0,0] | [0,0,0,0,0] |
| 8 | [0,0,0,0,0] | [0,0,0,0,0] | [0,0,0,0,0] |

The `nonmonotone` payload is empty. The DH.c gate is NOT authorized — no q=4 arm at rung 6+/7 on
5/5 seeds — so no grand-oracle rerun is licensed.

The answer to the preregistered question: across the sampled lattice, the wall is robust and sharper
than the canonical constant. Producer-lineage extinction is not an artifact of the number four —
the tested transition sits between q=0 and q=1. Every tested positive provisioning transfer
(q∈{1,2,3,4,8}) prevents sustained producer-lineage replacement in this closed colony: at tested
q∈{3,4,8} the gate never opens; at one or two loaves the children arrive into households that
cannot hold a lineage through even one 180-tick streak; among the tested burdens, only literal
costlessness yields mechanical replacement, and there the economically-funded question is mooted by
construction. The q=0 arm doubles as the oracle's reachability proof: continuity, real-seam
succession, and (on one seed) staffed flow are all attainable states of this base, so the tested
q>0 cells are failures of the economy, not of the instrument. The reproduction frontier's next
slice inherits a tightened target: not merely "lower the burden" (no tested positive relaxation
passes, and the constant is imposed natural data) but the retained institutional option —
pooled-heir succession — now facing a wall demonstrated at one loaf of provisioning.

Disclosures: founder death ticks span 5–35; the start=36×ceil((last_founder_death+1)/36) formula is
unchanged. The 60-row verdict+births golden is suite-ASSERTED — a deliberate post-outcome exception
to the spec's print-only rule (§3/§6): it was committed after the scientific outcome landed, so it
can exert no tuning pressure; it only turns future drift of the published figures into a loud test
failure. The 60-cell suite costs ~105s wall (≈1.8s/run against the spec's ~1.6s estimate; the
per-tick guard sampling and lot audits ride the run). The succession events' tick stamp is
phase-coarse — within one econ tick the real seams run estate → role-choice → production in a
fixed order, so an heir genuinely inherits, adopts, and first executes on the SAME tick; ordering
is therefore enforced on the (tick, seam-phase) pair, with synthetic strictly-earlier-tick
reversals still failing. The acquisition-channel lot ledger activates under `closure_active()`
(the identical predicate DH.a's force-disable control flips) so the canonical cell needs no config
flag: the DH.a per-tick inertness comparison and the committed ignition-withdrawal golden re-run
UNCHANGED with the telemetry compiled in. No digest tag: the twelve arm configurations are
pairwise distinguished by existing canonical state (q rides the demography bytes; the motive emits
tag 31), asserted directly. Hard guards all green across the grid: conservation and money
conservation every tick, the closure-registry invariant, zero immortal producers, zero
intervention/support-origin stock, two-stream birth completeness with multiplicity one, drawn
quantities summing exactly to q, and a clean purchase-credit seam on every cell. Spec impl-69,
SPEC-READY after five xhigh rounds.

## 35. Where the loaves never assemble — the wall is income, not atomicity (DH.b-obs)

DH.b left one measurable question behind its headline. The reproduction wall is not the four-loaf
constant — no birth ever occurs at three loaves or more, and the birth gate is an atomic,
single-member hold: one household member must hold q FREE loaves of the staple simultaneously at
the end-of-tick births phase, and that staple is the same bread every member eats each tick, on a
base with no bread mint. So the whole wall reduces to a decomposition: WHY does no producer-household
member ever hold q≥3 free loaves at the gate, and is the failure production/income starvation
(the household never assembles the stock), intra-household atomicity (the household holds q spread
across members but no single member does), or a drain-before-gate (a member reaches q and loses it
to consumption or sale before the check)? These are distinguishable, and the answer selects the
next lever.

The diagnostic is pure observation on the exact DH.b 60-cell grid, run once under observation, on
the C3R.e-obs template. Because consumption and every settled trade happen inside the market step,
phase-seam sampling cannot see the intra-tick peak; the observer instead records a Society-owned
ordered tape of atomic LOGICAL staple-stock events — consumption (emitted after the market's
reservation strip is restored), a settled trade as one two-member group (so a same-household
transfer produces no phantom seller-dip or buyer-peak), and standalone ask changes (including the
scale-regeneration cancellations) — each carrying the post-event physical/reserved/free split for
the affected producer-household members. A per-tick window runs from a `WindowStart` baseline
(snapshotted right after the death/estate phase, so an inherited loaf is in the baseline, not a
mid-window event) to a cursor captured immediately before the births-phase gate read; a pure
classifier replays that window and assigns each endowment-gate failure exactly one outcome by the
LAST ≥q→<q crossing event — `MemberDrainedBeforeGate`, `SplitAtGate`, `HouseholdDrainedBeforeGate`,
or `NeverReachedQ` — with a `GateDecisionMismatch` guard (asserted zero) catching any observer/gate
disagreement. Everything is digest-inert (tag 35 keyed on a "configured" predicate so the closure
force-disable twins carry the identical tag while one records nothing), the DH.b verdict grid
reproduces byte-identically under observation through a shared harness both suites call, and the
shares are printed, never asserted — every share forced through the single classifier by one typed
reducer, with a live-emitter battery proving the atomic emission against the real market seams so a
missed rise-and-fall cannot inflate any outcome.

The decomposition is stark and uniform. Across the whole grid there are 4,023 endowment-gate
failures; **3,920 of them — and every one of the 444 at canonical q=4 in the no-saving arm — are
`NeverReachedQ`: the producer household never assembles q free loaves at any point in the tick.**
`SplitAtGate` is **zero on every cell**, and so is `HouseholdDrainedBeforeGate`: the loaves are not
held spread across members, and the household total does not reach q and then fall. The household
free-bread PEAK over each failing tick is 0 in 3,506 of the 4,023 failures — **in roughly seven of
every eight failures the household does not hold even one free loaf** — with a thin tail reaching 2
(326), 3 (97), or 4 (92), those higher peaks being the single-member cases. The one non-`NeverReachedQ`
mode is small: a `MemberDrainedBeforeGate` tail of 103 cases grid-wide (all consumption-attributed),
a member that briefly reaches q and then eats the reserved loaf — because the C3R.d birth-stock
reservation is subordinate to present hunger, survival strictly outranks saving, and the loaf is
consumed before the gate. This tail is **not** an artifact of the saving motive: roughly a third of
it (38 of the 103) falls in the no-saving Off arm — at q=1 (Off Baker 0.038) and q=3 (Off Miller
0.077, Off Baker 0.060), where the two arms are in fact identical. It is only at q=4 that the tail
becomes saving-arm-only (Off 0.000, On ~6–8%), and there for a mechanical reason: in the q=4 Off arm
the household never reaches four free loaves at all (`NeverReachedQ`=1.000), so no member is ever
holding the loaf to drain it. At one and two loaves the picture is the same (0.96–1.00 `NeverReachedQ`); at zero cost
every otherwise-eligible opportunity PASSES (the instrument's own reachability proof — continuity,
the real inheritance/adoption/execution seams, and the gate are all attainable states of this base,
so the q>0 failures are failures of the economy, not the measure).

The answer to the decomposition question: **the wall is income, not atomicity.** The producer
household does not fail to concentrate its stock in one member's hands; it fails to have the stock
at all — it holds no free bread to hold at the gate, usually not even one loaf. What this slice does
NOT establish is WHY the household nets nothing: whether bakers fail to bake (flour- or
tool-starved), bake but dispose of the output (a bake application yields three loaves against a
member's roughly two-thirds-loaf-equivalent per-tick need, so a baker that bakes is not
consumption-limited — the naive "produces one, eats one" reading is contradicted by the recipe
yield), or something else; and whether millers, who bake no bread and must buy it, fail on income,
on offer scarcity, or on the allocation contest. Those are distinct submechanisms, plausibly
different for the two producer classes, and measuring them is the next slice, not this one. The
consequence that IS evidence-based here: the decomposition **deselects pooling as the
canonical-burden lever** — pooled-heir succession, within-household aggregation, any same-tick
gate-instant pooling — because with `SplitAtGate` identically zero there is no dispersed stock to
pool. It **selects the income/supply side**: the producer-household bread budget, measured per class
before any treatment. A stronger reservation or a distinct non-eaten birth good remains a secondary
lever, but only
for the small consumption-drained tail — not the dominant failure. For the first time in the arc the
next lever is chosen by measurement rather than intuition.

Disclosures: the diagnostic reproduces byte-for-byte across independent reruns (the full
decomposition block is SHA-256-pinned); the acceptance contract is deliberately strict and was
tightened at the results gate (the live-emitter battery from "at least one event" to exact event
vectors, the plumbing false-green guard to mutating a real tape event, the oracle to the full
per-type recount + paired-table + `gate_phase == post_production` binding, and the identity test to
the single constructor the grid runs) with the decomposition unchanged — the guards were
strengthened, not the measurement, and no phantom event surfaced. The `MemberDrainedBeforeGate` tail
is consumption-attributed via the crossing event; `HouseholdDrainedBeforeGate`, being zero, is
untriggered. The 60-cell suite costs ~105s and is executed ONCE, the diagnosis riding the same
execution as the DH.b oracle. Spec impl-70, SPEC-READY after four xhigh rounds; rb-lite clean in
three rounds; RoR REJECT on four test-rigor findings (the science reproduced) → repair (decomposition
byte-identical) → ACCEPT with zero findings at every severity.

## 36. The chain functions once the appraisal reads a live price — the mortal wall is a flour re-ignition deadlock, not lifespan (C3R.f–h)

§35 localized the reproduction wall to income. The keystone's other half — whether the *production
chain itself* survives its producers — turned on a defect one layer below any of the economic levers
the C3R arc had tried. A baker-role diagnostic (C3R.g) attributed the baker stage's collapse not to
mortality, capital, or demand but to the role-choice recipe-profit test *rejecting* baking on an
input cost of 12 while fresh flour cleared at ~1. The cause was mechanical, not economic:
`realized_price` returns the **last trade's price, persisted forever** (no recency gate), and the
appraisal read it raw — so once flour stopped trading, the baker appraised every recipe against a
**phantom** price frozen from an early boom. The wall the whole arc had read as income/atomicity/
demand was, at the baker stage, a stale-price appraisal.

The fix (C3R.h cut 1, `stale_input_price_fix`) is six lines: value the recipe input at the minimum
non-self *holder reservation ask* — a pure function of already-serialized state, so determinism and
every golden are untouched — and decline explicitly when no holder exists (never a free input). On
the immortal-producer base it lights the chain up: the stale-price rejection collapses from ~8,400
appraisals to 0 and the baker stage sustains on **all five seeds** (0 → 9 bakers; ~400 → ~12,300
loaves). Cut 2 measured it rigorously and corrected a metric error the review process itself walked
into: bread is the *eaten staple*, so a functioning chain's output is consumed, not sold for gold —
measuring gold-sales made every arm look like a null. Scored on the right lens (feeds the colony +
stays solvent, verified to a 4,000-tick gold *floor*), the result is **`EITHER_SUFFICES` with a
negative interaction**: fixing the stale price (L2) *or* retiring the food-floor mints (L1) each
sustains a solvent chain, but doing both collapses it — a reminder, echoing the arc's composition
lesson, that isolated wins can reverse when stacked.

The immortal chain works; the **mortal** chain — the actual keystone — does not, and a Codex+Fable
dual review (one reviewer *ran* the sweep) closed the obvious next lever: **lifespan is not it.** On
the mortal base with the fix and full succession machinery firing (165–202 heir-adoptions/run),
final-window bread stays 0 across a **16× lifespan range**. The baker stage dies at the *first*
founder die-off and enters an absorbing state: no baker ⇒ millers under working-capital discipline
stop producing flour ⇒ no holder ⇒ the fix's own no-holder-decline rejects every heir's appraisal as
`InputPriceAbsent` (83–93% of rejections). The mortal wall is a **flour-market re-ignition
deadlock** — the exact sibling of the stale-price wall, on the supply side: cut 1 fixed a phantom
*presence* (a frozen price), and what remains is a phantom *absence* (no price because no holder).
Succession is not the problem (estate and tools transfer before same-tick role choice; heirless
deaths are 3–5); the market cannot re-price a de-staffed chain.

Methodological note, because it is the load-bearing part. Localizing this wall required correcting
**a run of consecutive price over-reads** — realized prices read as live, reconstructed order-book
*intent* read as executable liquidity, global bread trades read as baker-origin sales, cumulative
production read as clearing, and gold-sales of an eaten staple read as function. Each was a *proxy*
mistaken for ground truth; each was caught by verifying against the decision-path code and
trade-level (not realized-price) evidence, and the recurring trap is pinned in the repository
glossary (`CONTEXT.md`, "Realized price"). The honest state of the keystone: *production survives the
producer* is now one **named, localized** seam away (C3R.i, post-death flour re-ignition), not
achieved — and the discipline that got here is to keep measuring the mechanism, never the proxy.

## 37. The flour is *there* — the mortal wall is a no-seller-ask deadlock, not stock-absence (C3R.i census)

§36 named the wall a "flour re-ignition deadlock" and the natural next move was an intervention that
*supplies* flour to a de-staffed chain (call it R2, a bounded producer restock). Before building it, a
one-seed, stop-at-first-failure **census** measured the actual failing decision. It fires at the first
post-founder-death Bake appraisal that declines with `InputPriceAbsent` (seed 3, the mortal producer
base), and classifies that decline from **measured holder state, not the reason code** — living
non-self flour holders and their reservation asks, commons flour, and the living millers — into one of
four buckets: zero-holder, holder-without-ask, commons-locked, or miller-side production failure.

The result overturns the framing. At the first post-death decline (society tick 23, after four
producer old-age deaths) the classification is **holder-without-ask**: two Millers hold 33 flour each
and a Consumer *heir* holds a further 33 — over a hundred units of flour physically present — yet
**every** living non-self holder's `reservation_ask_for_money(flour)` is `None`. The wall is not that
flour is gone; it is that no holder posts a computable price for it. The mechanism is faithful, not a
bug: the holders are gold-rich (76–176), so selling a unit of flour would improve no provisioning on
their value scale — the ordinal reservation rule therefore yields *no reservation price at all*, and
the heir's pre-adoption appraisal, which reads exactly that reservation, sees no input price and
declines. Once the bakers who bought flour die, flour loses its bid; millers, already satiated in
money, stop pricing it; and the successor cannot appraise a market that has gone quiet — a bilateral
bootstrap deadlock about **ask-absence**, the sibling of the stale-price wall (§36) that was about a
phantom *price*, now a phantom *seller*.

What the census legitimately settles: the pre-registered stock-adding intervention is
**INTERVENTION-INVALID before it was built** — its dose is gated to holders at or below one output
batch and its offer leg needs a computable ask, and the measured holders sit far above that gate with
no ask, so it would engage nothing. The census pre-empted a *ninth* over-read (building R2 against a
wall that is not stock-absence). What the census does **not** license, and an adversarial dual-review
caught as an incipient *tenth*: it does not show that stock-adding *in general* is inert (flour handed
to a poor, unmet-want colonist would likely produce a real ask), that the chain is *deadlocked* or the
wall *persists* (a single-tick, single-seed snapshot), that the holders' refusal is a *defect* rather
than faithful satiation, or even that the declining candidate is an inheriting *heir* rather than a
surviving founder — the diagnostic records neither the candidate's vocation nor its oven provenance.
The honest claim is the narrow one the measurement supports: *at this appraisal there is abundant
flour and no seller-ask*.

Methodological note. This closes a run of price/proxy over-reads at **nine** confirmed near-misses,
and the discipline had to extend one layer further: the ninth (zero-holder read off an
`InputPriceAbsent` *count*) was caught by the census refusing to infer holder-state from the reason
code, and a tenth — reading one reservation-proxy failure as *persistent seller withdrawal* and *proof
the intervention is futile* — was caught only when a fresh adversarial review held the **conclusion**,
not just the telemetry, against what the code licenses. The rule generalizes: measure the mechanism,
never the proxy — and audit the interpretation with the same suspicion as the data. The next seam is
decomposing *why* the holders have no reservation price (expected: money-want satiation) and choosing
among applying the live-price fix symmetrically to the producer's own restock imputation, changing the
seller's motive, or a genuinely speculative adoption — measured across seeds, with persistence and
heir-identity pinned, not assumed.

## 38. The wall is actor-independent — a demand-side satiation wall that flour holders won't price (C3R.j Cut 1)

§37 measured *that* the mortal wall is holders-without-ask, and named money-want satiation as the
expected reason. C3R.j Cut 1 decomposed it: a diagnostic that captures the first post-Baker-death Bake
`InputPriceAbsent` decline across the five canonical seeds and classifies it from measured axes — the
holder's `None`-branch, the candidate's oven provenance, and whether the wall resolves in a 200-tick
window. The result is uniform across all five seeds, and it is **not** the "heir fails to re-ignite the
chain" story the succession framing invited.

The reason is money satiation, and stronger than expected: every flour holder's gold already provisions
*every* money want on its **entire** value scale (the sale's `lost_rank` equals the scale length, so the
scan runs the whole scale and finds no want a sale would newly fund), so the ordinal ask rule yields no
reservation price and the holder posts no ask — the flour is genuinely unpriced to any money buyer. The
sharpest form of the finding: because `lost_rank` is the scale end, parting with the unit drops *no
current-period provisioning allocation* — the flour is **costless to give up in that sense** (this says
nothing of future, option, or transaction cost), and the holder still will not price it. Precise: the
constraint is not physical supply or capacity (both ruled out — the flour is present) but **satiated
money-demand surfacing as seller-side ask withdrawal** — the holder wants no additional money a sale
would provide, so no quote is originated. A follow-up probe sharpens it further and is the hinge for the
successor: at each decline tick the executable bread price supports a flour price of ~1, so a *buyer*
would pay — the wall is a satiated seller declining to originate a quote a willing buyer would accept,
not absent buyer demand. (That two-sided reading, and the actor-independence below, rest on probes, not
yet on durable assertions in the merged diagnostic — the successor is where they are pinned.)

The actor, though, is where the honest version diverges from the tempting one — and an adversarial check
of the claim caught the divergence before it was written. The *first captured* decliner is, in every
seed, a surviving **seeded-latent** oven holder (an original founder, not recorded as inheriting its oven
through the estate seam) — which invites "the heir framing measured the wrong actor." But that
over-identifies. Probing the same runs shows the oven-inheritor registry **is** populated — a living,
oven-holding recorded heir is present at each decline tick — and recorded heirs appraise Bake on the same
ticks (tool-acquisition eligibility is on); in two of the five seeds a recorded heir had *already adopted
the Baker vocation* before the wall de-adopted it. Heir re-ignition is not absent — it **happens and is
then walled**, exactly as the surviving latent is. So the wall is **actor-independent**: it blocks
surviving founders and inheriting heirs alike, and the succession framing did not mis-locate the actor so
much as it distracted from an actor-independent cause. No Bake adoption is accepted anywhere in the
200-tick window on any seed.

This is C3R.j's methodological entry in the price/proxy ledger, and it is an eleventh near-miss caught at
the *interpretation* layer rather than the telemetry: the diagnostic's own output was clean, but the
first-draft claim ("wrong actor / not an heir-re-ignition failure") read the *first captured* actor's
identity as the phenomenon's, when a probe showed heirs present, appraising, and equally walled. The
recorded claim narrows to what the measurement licenses: an actor-independent demand-side satiation wall.
What Cut 1 does **not** establish — deferred, not assumed — is the ultimate cause of the chain's death
beyond this wall, or any behaviour on the non-money (barter) channel it never measured. The lever choice
(does one make a satiated holder price surplus, or is the re-ignition genuinely a governance question)
belongs to a successor, chosen by this measured wall rather than by the succession intuition it retired.

## 39. The lever crosses the wall — and the re-ignition does not persist (C3R.k, the arc's one tested lever)

§38 measured the mortal wall (money-satiated flour holders won't originate a quote) and left one
pre-registered lever milestone in the C3R cap: post a marginal `Price(1)` ask on a holder's *costless*
surplus and see whether pricing the flour re-coordinates the chain. C3R.k built it as a controlled
intervention — a flour-scoped, digested, activation-tick flag (`Price(1)` at the satiated `NoMoneyGain`
exit), a paired OFF/ON design that activates exactly at the measured wall tick `W` with a byte-identical
`[0, W)` prefix, order-sequence attribution telemetry, and a pre-registered four-way outcome tree. The
result was adversarially checked twice; the recorded version is the narrowed one (the first draft
overreached — the *fourteenth* near-miss in the price/proxy ledger, again at the interpretation layer).

**What is causally established.** The lever crosses the wall. Across all five seeds a gate-only flour ask
— one that exists *only* because the flag turned a `None` reservation into `Price(1)` — posts, fills, and
is bought by an oven-inheriting heir on that heir's own Baker-adoption tick (9–17 heirs per seed, joined
by exact order sequence). Settlement-wide flour consumed as recipe input is 116–293 units ON versus
**0 OFF** under an identical seeded state. So the C3R.j seller-satiation refusal was a *real, causal
blocker* of flour-quote delivery and heir adoption — not a mere accounting artifact. The buyer side is
willing at `W` on every seed. This is the milestone's positive result: **pricing the costless surplus
does re-open the flour market and restart baking.**

**What it does not achieve.** Re-ignition is transient and the chain does not survive. All five seeds
land in the pre-registered `DOWNSTREAM_NULL` bucket: zero bread produced in the final 160 ticks and zero
living Bakers at the 1600-tick horizon, with the lever still active throughout. So re-coordination
*succeeds* (the wall is crossed) but *persistence* fails — which is exactly what `DOWNSTREAM_NULL` was
pre-registered to mean; it is not a "null" for whether the ask works. **The collapse mechanism is not
starvation.** A first draft of this section said it was — the fourteenth price/proxy over-read of the
arc, and the first to reach a committed draft, corrected by checking the claim against the base's own
config: starvation death is *disabled* here (`hunger_critical = need_max + 1`, so hunger never reaches
the lethal ceiling — the only removal channel is old age), and active/latent producers are fed to a
staple floor before the market (`producer_subsistence = 4`, inherited), so `food_provision = 0` — an
explicit override of the constructor's default 3, the arc's deliberate no-subsidy regime — does **not**
starve a re-entering baker. What the collapse *is* splits into a test-backed part and a probe-indicated
part. **Test-backed** (durable exit-attribution assertions in the committed harness, five seeds): the
run records **zero** starvation deaths and hundreds of old-age deaths, and **every** gate-fired
heir-adopter that leaves does so by **death, not de-adoption** (14/14, 9/9, 17/17, 14/14, 17/17 across
the seeds; zero de-adoptions) — so "the re-ignited bakers die of old age, not starvation and not
re-satiation" now rests on a test, not a probe. **Probe-indicated** (a paired `food_provision ∈ {0,3}` ×
lever probe, not a durable assertion): `food_provision = 0` kills producer-house **reproduction** — the
birth-endowment gate needs a household member holding `child_food_endowment = 4` staple, so the producer
houses stop birthing and the heir stream that would replace the dying adopters dries up. Restoring the
hearth (`food_provision = 3`)
*does* restore births and adoptions — yet flour baked stays **0 even with the lever on**, because the
staple mint destroys the bake margin the lever needs (the §28 subsidy-cap and §36 composition-reversal
findings, replayed); and a conserved `subsistence_advance` is byte-inert on the collapsed chain, which
has no bread fund to advance from. So *both* cheap subsistence remedies fail, in opposite directions.
Two further tempting readings the run also does *not* license: it is not a gold-distribution seizure
(endpoint Baker gold is a vacuous zero — no Bakers are alive to sum — and the surviving Miller's
~2500–3400 gold is the pool the OFF control and a *functioning* chain both hold, the opposite signature
to Experiment-7); and pricing was *not* irrelevant "at root" — it was a demonstrated causal blocker, just
not the only one.

**The blast-radius control.** The same rule applied to *all* goods (not just flour) fails the calibrated
immortal-chain solvency lens on every seed — via Baker-class *insolvency* (Baker gold driven to zero),
not a production collapse (window output stays above the floor). Flour-scoping was therefore necessary to
*attribute* the causal effect cleanly; the run does not prove flour-scope is a *safe* intervention on the
immortal base (no flour-vs-all-goods immortal comparison was run).

**Where this leaves the C3R arc — the keystone closes.** The one-milestone cap is spent, and it bought a
clean, tested answer: the satiation wall is genuine, a minimal money-demand correction *does* cross it
and restart baking, and that is *insufficient* — production does not durably survive producer turnover on
this base. That answers the keystone ("does production survive the producer?") in the negative, with the
causal role of the pricing wall demonstrated rather than assumed. And the failure is not a new problem:
the probed mechanism — old-age producers adopt on a late succession clock, die before a chain can
re-establish, and `food_provision = 0` has stopped the producer houses from birthing the heirs that would
replace them — relocates the terminal wall onto the arc's **most-established result, seen from a third
side**: income feeds the living but never funds reproduction (§29), the saving trap holds (§30), the wall
is income not atomicity (§34–35), and an advance can come only out of a prior fund a dead chain does not
have (§25). Both cheap subsistence remedies were probed and fail — the staple mint destroys the bake
margin, the conserved advance is inert for want of a fund — so "subsistence during re-entry" is not an
open lever but that same wall wearing a new mask. Continuing would be the arc refusing to end after a
clean null; the genuinely new question it exposes — *endogenous financing of producer reproduction
across re-entry, conserved, from within the chain* — is a different research arc deserving its own
pre-registered cap, not an extension of this one. **Recommendation: stop and write up C3R a–k.** (The
one durable strengthening worth committing first, if the mechanism claim is to rest on a test rather than
a probe, is the exit-attribution split — per gate-fired heir-adopter: exits-while-alive vs
`age == lifespan` vs a starvation counter, with `producer_subsistence`/`hunger_critical` asserted — using
only existing accessors.)

## 40. CORRECTION (2026-07-29) — the saving-loss instrument counted full shelves as losses (C3R.m)

**This corrects §§30–31 and the C3R.e-obs material in `docs/c3r-keystone.md` and
`docs/article-conditions-for-emergence.md`. Those sections are left standing above, unrewritten, with
pointers here — what was claimed is itself part of the record.**

### The defect, and why it is not merely a matter of interpretation

impl-78 / C3R.m made `Agent::reservation_bid_for_money` a thin `Some/None` projection of a total
`reservation_bid_outcome` (`econ/src/agent.rs`, mirroring the landed `reservation_ask_outcome`), then
split the `GoldBind` / `no_bid_posted` family with the engine's own bid rule. Behaviour-preserving:
every golden byte-identical, including the M-series.

The split shows the family is **not a failure family**. Its dominant member is `NoUnprovidedTarget` —
the bidder's staple stock already covered every `Now`/`Next` staple want, so **no bid was warranted**.
Good-wants are provisioned from physical stock only (`econ/src/agent.rs:1139-1148`).

This is a **validity defect of the instrument, not a re-reading of its output**, and it is
substrate-independent. The C3R.e-obs opportunity domain (`sim/src/settlement/mod.rs:10015-10028`)
excludes a member with an *unprovided Now* bread want, then admits any member whose scale merely
**contains** a `Next` staple want — with **no check that the want is unprovisioned**. Such a member is
counted as a failed opportunity and lands in `NoBidPosted`, which *is* `gold_bind()` (`mod.rs:5178`).
The instrument counted people with a full shelf as losers of a contest.

The mislabel's origin is `docs/archive/impl-saving-allocation-obs.md`, which *defined* `GoldBind` as the bid
never being posted "because higher-ranked wants reserved the gold" — a hypothesis name that hardened
into a family name. C3R.m measures that reading false as a general account of the bucket.

### What is corrected

- **§31's framing.** "Every **failed** saving quote-opportunity," the "**three-way split of economic
  causes**," and the endorsed "correlated economic bottlenecks, microstructure minor" are **retracted
  as stated**. The raw outcome shares and the formal `MixedDiagnosis` verdicts stand as measured; their
  interpretation as three economic *loss* causes does not. Honest restatement: **two diagnosed loss
  families, one unresolved no-live-bid state, minor measured microstructure.**
- **§31's stability.** The `MixedDiagnosis` result is **unstable**, not merely re-shaded. Removing
  non-losses from the denominator lifts AllocationPriority (~⅓) toward a majority and widens
  OfferScarcity (⅕–⅖) substantially. **The loss-renormalized split on C3R.d's own substrate is OPEN**
  — never measured — so "no family reaches a majority" does not survive on that base.
  **[Measured 2026-08-03 — §41. It returns `MIXED_NO_MAJORITY`, qualified by impl-81.]**
- **§30's causal clause.** "The stock unassembled for want of **winnable** bread" and "the saving bids
  almost never win" over-attribute. §30's own precise sentence survives and is the diagnosis to read:
  **"No uncommitted surplus reaches saving" is the closest surviving statement — not, literally, that
  nothing exists to save.** Read it as *too little reaches saving to restore continuity*, not *none*:
  C3R.d itself reports 3–7 attributable saving purchases and 0–3 target assemblies, so the categorical
  reading is contradicted by its own raw numbers.
- **The keystone's terminal argument.** "nor an individual saving motive (**which loses the allocation
  contest**)" is corrected to *which did not restore continuity*. The terminal claim itself is
  unaffected — it never routed through this bucket, resting on C3R.c (the transfer fires zero, births
  collapse), C3R.d's outcome metrics, and C3R.k.

### What is NOT claimed

- **No number here transfers to C3R.d.** C3R.m ran on impl-77's substrate with the producer mint
  restored; C3R.d's base (`frontier_mortal_producers_saving()`) retires both producer food mints
  (`producer_subsistence = 0`). The measured shares — `NoUnprovidedTarget` 65–100%, destitution 0–5%,
  `ReservationConflict` exactly 0, `MoneyExhausts` 18–30% — are **bound to the C3R.m substrate**.
  Destitution on C3R.d's poorer base is **unmeasured, not disproven**.
- **Not "satisfied savers."** On the C3R.m substrate `producer_subsistence == child_food_endowment == 4`,
  so a member at target may be a saver *or* a producer held at the subsistence line by the mint. The
  licensed phrase is **"target already provisioned."** The exact `<4 → 4` crossing is unrun.
- **The direction is nonetheless supported by the published record with no new run:** C3R.d reported
  that on seeds 19/23 the stock assembles while births stay blocked (§30). An agent parked at its
  target with the birth gate closed generates an already-provisioned opportunity every money-priced
  tick. Only the magnitude is open.
- **No mechanism is authorised by this correction.** `MoneyExhausts` — a buyer-side protected-balance
  state — is a real, measured minority channel (18–30% on four seeds, 0 on the fifth) and is **not**
  evidence for the seller-side non-satiated-money-demand proposal.

### The one measurement that would close it

Re-run the C3R.d cells under observation on their **own** producer-food-mint-free substrate; the instrument is
already engine-side and obs-gated, so it needs no new mechanism. **Not run here** — the statements
above are bounded accordingly.

*Related: impl-77 / C3R.l returned `GRID-INVALID` on its own instrument defect and is archived off
master at the tag `archive/c3rl-grid-invalid`; its post-hoc `PARTIAL_LIFT` is adopted nowhere.*

## 41. The loss-renormalized split, measured — and the leaf defect that qualifies it (C3R.n, impl-80/81)

**This closes the measurement §40 left open, and immediately qualifies it.** §§30–31 and §40's own
"loss-renormalized split is OPEN" statements are left standing above, unrewritten, with pointers
here — what was claimed is part of the record.

### What was measured

impl-80 (C3R.n) re-read C3R.d's own producer-food-mint-free substrate — `frontier_mortal_producers_saving()`,
seeds {3,7,11,19,23}, 1 600 ticks, observation-only, no engine change — removing the
already-provisioned mass from the denominator and partitioning the remainder into eight families
that must sum to it exactly.

| Pre-registered verdict | Result |
|---|---|
| §5.3 corpus bucket | **`MIXED_NO_MAJORITY`** — ballots: AllocationPriority ×2 (seeds 3, 23), OfferScarcity ×2 (7, 19), one abstention (11). Triggers plan §8 part 2 — **conditionally**: authorized only if impl-81 §5a returns `C3RN_BUCKET_CONFIRMED`. |
| §5.4 correction | **`CORRECTION_ABSENT`** — `N*2 ≤ U` on 5/5 seeds, as registered. **This does not bear on §40's generality**: it is a test over `unfilled()`, while §40's shares are over `no_bid_posted`. See the corrected reading below. |

**Two negative findings, both pre-registered as hypothesis-killing:**

- **§40's correction applies here, and its dominance REPRODUCES.** On §40's own denominator —
  `NoUnprovidedTarget / no_bid_posted`, which is how C3R.m's shares were computed
  (`saving_loss_microscope.rs:422`, `mass = no_bid_posted`) — this run gives **85.7–100%**
  (18/18, 18/18, 18/21, 18/19, 18/18), squarely inside the 65–100% band §40 reported. The
  already-provisioned mass **dominates on this substrate too**.

  > **⚠ This bullet originally claimed the opposite** — that the dominance failed to reproduce,
  > citing 24–38% against 65–100%. That was a **denominator error, caught in review before merge**.
  > The 24–38% figure is `N / unfilled()`, and `unfilled()` also contains ask scarcity and
  > competitive losses; §40's figure is over `no_bid_posted` alone. The two are not comparable, and
  > the corrected comparison reverses the reading. Recorded rather than deleted because the error
  > is instructive: it is the same *class* as the substrate-transfer §5.1 forbids — a share moved
  > between incompatible bases — committed while citing §5.1 as the lesson.
- **Destitution is zero on all five seeds.** `cashless_at_attempt = 0` everywhere. The income wall
  the producer-food-mint-free prior predicted is **absent at the quote attempt**.

The renormalized mass sits in **OfferScarcity and AllocationPriority**, with no majority. Note
what that does *not* say: `OfferScarcity` bundles `no_executable_ask_in_window` with
`all_asks_above_limit`, and the second is only an ask/limit gap — equally consistent with low
buyer reservations or thin tender as with sellers withholding. **It does not identify a
seller-side cause**, and impl-81 §5d splits the two before the re-read for exactly that reason. **Neither mechanism plan §8 was choosing between is supported
here**, and the measurement selects none.

### The qualification (impl-81, `docs/impl-81-nogold-masks-provisioned.md`)

Post-measurement review found `Agent::reservation_bid_outcome` tests destitution **before** it tests
whether the want is already provisioned (`econ/src/agent.rs:488` vs `:493`). A bidder that is *both*
cashless and already provisioned is therefore recorded as a **loss**. **This is the §40 defect one
level down** — §40 removed already-provisioned agents from the contest losers; they remain inside
the destitution leaves. The engine's early return destroys the distinction, so no reader can
recover it, and impl-80's file lock could not have fixed it.

`N` is therefore a **lower bound**, `L` an upper bound, and the destitution families are
contaminated. The masked mass is bounded per seed by `cashless_at_attempt + reservation_conflict`
(0, 0, 3, 1, 0) — small, but seed 11 abstains only just, and the rule is strict: reclassifying
**two** of its three masked opportunities carries it. Enough to matter.

**Neither verdict above is retracted, and they are not equally exposed.**

**§5.4 `CORRECTION_ABSENT` is robust as a fact about its own denominator, and answers a different
question than §40 posed.** The masked mass is the only thing that can move `N` under a
behaviour-preserving relabel, and absorbing all of it still leaves `2N ≤ 42` against `U ≥ 48` on
every seed — so `CORRECTION_REPRODUCES` is unreachable, 0 of 5, closest margin seed 23 at 36 vs
48. What that settles is narrow: **the already-provisioned mass is not a majority of *unfilled***.
It says nothing about §40's claim, which is a share of `no_bid_posted` — and on that denominator
the mass **does** dominate here (85.7–100%). The pre-registration chose a denominator whose
verdict does not test the hypothesis its own gloss named; that is a design flaw in impl-80 §5.4,
recorded here and carried into impl-81 rather than silently reinterpreted.

**§5.3's bucket is the exposed one.** It has no such bound: reclassification moves `L` as well as
the family counts, so the corpus bucket is not monotone in the masked mass, and **endpoint
sampling cannot establish which way it goes** — an interior split can produce a bucket neither
endpoint produces (worked counterexample in impl-81 §2). impl-81 refines the leaf on the
recording path — leaving the quote hot path untouched — and re-runs the corpus
unchanged. **Only the §5.3 bucket is pre-registered for re-read** —
`C3RN_BUCKET_{CONFIRMED,OVERTURNED,INDETERMINATE}`. §5.4 is deliberately **not** re-registered:
its bound already settles it, and registering an outcome for a verdict that cannot move would be
a check whose result is fixed before the run.

**Also still open:** `no_unprovided_target` is exactly 18 on all five seeds while `U` (48–75),
`reservation_none` and `spot_ticks` all vary. A seed-invariant count in a stochastic corpus is
unexplained, and is its own spec.

## Appendix — milestone index

| Sxx | Title | Outcome |
|-----|-------|---------|
| S5/S6 | Specialized chain + provisioning at scale | mechanism |
| S7 | Producible capital | mechanism |
| S8/S9 | Money emergence (strong-bar, scaffolded) | mechanism (scaffold-dependent, per S12) |
| S10 | Originary interest / intertemporal choice | mechanism |
| S11 | Entrepreneurial error, profit/loss selection | mechanism |
| S12 | Retire the food mint | finding: emergence rested on a minted bread *supply* scaffold |
| S13 | Spatial households | structural prerequisite |
| S14 | Forage carrying capacity | mechanism: endogenous plateau (preventive check) |
| S15 | Pre-money cultivation | mechanism: Boserup intensification |
| S16 | Money from produced bread | finding: produced supply ≠ money (zero indirect breadth) |
| S17 | Mortality | mechanism: the full Malthusian band (positive check) |
| S18 | Produced multi-good money | finding: perfect coincidence → necessity beats the token |
| S19 | Imperfect-double-coincidence cycle | finding: token *leads* but clearing deadlocks |
| S20 | Two-lane bilateral order book | **resolution: endogenous token money emerges** |
| S21a | Marketability / carrying cost (open-colony slice) | finding: lever cuts *as-a-means* acceptance, but total-saleability conflates consumption with medium use → two-layer metric needed |
| S21b | Two-layer Mengerian saleability | **resolution: direct-use eligibility floor + medium-saleability leadership → the durable medium promotes; non-circular (controlled scenario)** |
| S21c | Open-discovery lane (capstone slice 1) | fix: a legacy direct-discovery lane lets a below-floor good cross the direct-use floor late (the open-colony prerequisite); all goldens byte-identical |
| S21d | Open survival, mortality off (capstone slice 2) | finding (Phase A): retiring the food scaffold collapses the pre-promotion barter market to zero trades — production is post-promotion only, so there is no pre-promotion food supply for the medium to circulate against; two-layer fixes the metric, not the supply; all goldens byte-identical |
| S21e | Finite seeded-surplus probe, mortality off (capstone slice 3) | finding (Success): a one-time finite tradeable bread supply is sufficient — SALT promotes (tick 37) as medium leader with {WOOD,bread} breadth before the seed's offerable surplus exhausts (tick 44), then production replaces it (zero seeded_minted in the tail); localizes the S21d block at supply *generation*; bounded diagnostic scaffold (S21f is the authentic mechanism); all goldens byte-identical |
| S21f | Endogenous pre-money household production-for-barter (capstone slice 4) | **SUCCESS — the supply question closed: lineage households cultivate bread (`SelfProduced`, zero `SeededMinted`) and barter the surplus pre-money; SALT promotes on it — money bootstraps from genuine pre-money production-for-barter, no seed/no mint** (gated cultivation-without-FORAGE seam; grain-bounded; mortality off); all goldens byte-identical |
| S21g | Mortality-on over the open-market colony (capstone, the positive check) | finding (money fails under mortality, a spec pre-named outcome): turning the S17 positive check ON (`hunger_critical=need_max`, `birth_hunger_ceiling=8`, the S17 deltas) over the S21f money colony culls all 18 non-self-provisioning market roles (SALT-rich buyers + woodcutters) in a one-off cold-start cull (~tick 7) before any market forms — SALT never promotes, no food is ever bought; the self-feeding cultivation lineage survives (cold-start timing trace: `first_hunger_drop 5 < first_starvation_death 7`) into a quiescent subsistence commune. Mortality-off control = S21f money works; neither endorsed rescue lever (grain-flow nor cultivate-timing) can rescue (the dying roles don't cultivate); robust across seeds; all goldens byte-identical |
| S21h | Demand-side survival bridge (capstone slice 6, the S21g resolution) | **SUCCESS — money and mortality coexist:** a produced no-grain-input own-labor emergency survival floor (a configured subsistence institution) keeps 12 of 18 non-lineage roles alive *and* hungry, so SALT promotes on the lineage's `SelfProduced` bread (`seeded_minted == 0`) under the positive check — after a one-off cold-start cull (6/18 still die, then starvation stops: a partial bridged band, durable to 10k). The bounded diagnostic (a finite *seeded* consumed-only cushion, S21h.0) is the **knife-edge finding**: no cushion size threads it cleanly — too small culls, too large sates out of the market; the diagonal never promotes, off-diagonal promotions are seeded-supply-disqualified. Robust across seeds + threshold sweep; all goldens byte-identical (Codex review-of-results: PASS-WITH-CAVEATS, no P0/P1) |
| S21i | Robustness appendix — does the S21f/g/h capstone survive the parameter space? | **MIXED (band-qualified):** sweeps the three scenarios across 12 seeds + parameter bands, classifying every cell with the same 5-tuple machinery (test-additive, all goldens byte-identical). Headline regimes seed-robust (S21f SUCCESS / S21g CULL / S21h.1 SUCCESS; 12/18 survivors every wide seed). CORE axes: `grain_regen` ROBUST; `emergency_hunger_threshold` BOUNDED-BY-AXIS (shipped = top validator bound); `lineage wood_provision` NARROW (shipped 0 = WOOD floor — one notch of WOOD relief collapses the bread→SALT lane); `salt_direct_use_period` NARROW (non-monotonic period-12 promotion hole). So money+mortality coexistence is real and seed-robust but **load-bearing on WOOD scarcity and SALT-anchor density** — an existence proof within a disclosed envelope, not a broad result (Codex review-of-results: PASS-WITH-CAVEATS, no P1) |
| S22a | Endogenize cultivation entry (role-topology slice 1) | **SUCCESS, fluid participation:** a default-off gate relaxes cultivation eligibility from "lineage member" to "any spatial colonist under sustained hunger pressure" (reusing the existing pressure/patience hysteresis, steering-flag only, all goldens byte-identical). Money + mortality survive the relaxed producer identity — SALT promotes on clean `SelfProduced` bread, a living buyer cohort persists. But it is **fluid/rotating participation, not a stable class**: ~5% cultivate at any instant (settled) yet all 18 non-lineage roles rotate through (churn ~23/agent) — "everyone occasionally self-provisions under hunger, then buys." Dissolves the lineage *privilege*, not a sticky division of labor (S22b+). Control findings: the hysteresis is not load-bearing for aggregate stability; the emergency floor is no longer the sole survival bridge (Codex review-of-results: PASS-WITH-CAVEATS, no P1) |
| S22b | Occupational stickiness via cultivation skill (role-topology slice 2) | **FINDING — accumulated advantage alone does NOT produce occupation:** a default-off bounded per-agent cultivation skill (born 0, accumulates on realized output, decays otherwise) raises only grain-haul capacity per cultivating trip (conservation-safe per-trip room override; goldens byte-identical). The lever BITES (non-vacuity passes: max-skill cultivator harvests 2× grain + more bread vs skill-0, every seed) and money/mortality/provenance/conservation survive — but skill does not change the hunger-gated entry/exit, so churn stays at the matched-seed S22a baseline and no persistent membership cohort forms. Even where skill matures (no-decay / high-gain → ~40% grain share) it is STILL no-stickiness. Names the next condition: occupation needs a mechanism that changes the decision to STAY (heritable skill / durable capital / profit-driven chooser, S22c+) (Codex review-of-results: PASS-WITH-CAVEATS, no P1/P2) |
| S22c | Profit-driven cultivation retention (role-topology slice 3) | **FINDING — a realized monetary stay-decision bites but does NOT produce occupation:** a default-off rule lets a post-money cultivator stay past the hunger-exit when its recent realized cultivation-sale return ≥ its outside option (per-agent proceeds attributed at sale-time to the original producer via `produced_lots`; rolling 48-tick rate; inert pre-money). The signal is genuinely non-vacuous — a real counterfactual exit-flip fires, it discriminates across ~20-24 agents, 4-7 are retained, grain share rises to 0.06-0.26 — and money/mortality/provenance/conservation all survive. But churn falls only ~2.7→~2.4 (short of the 0.5× bar) and no persistent membership cohort forms; a window sweep + permissive sensitivity stay NoStay. Controls: signal-inert-pre-money (anti-circularity), zero-returns→SignalVacuous, flag-off→S22a. Completes the 3-step arc (hunger discovers → skill doesn't change exit → profit-stay retains only marginally) → occupation needs durable lock-in, not an in-the-moment incentive (S22d+) (Codex review-of-results: PASS-WITH-CAVEATS, no P1/P2) |
| S22d | Durable role-specific cultivation capital (role-topology slice 4) | **FINDING — even sunk, owned capital does NOT produce occupation:** a default-off durable agent-owned cultivation tool ("plow"; new good + `BuildCultivationTool` template + separate pre-money build phase) raises only its owner's grain-haul ceiling while cultivating, flowing through the unmodified S22c profit-stay (owner-exclusive, conservation-safe, no fiat flag). Verdict NoStickinessDespiteCapital (4/5; CapitalLeverInert on the 5th). The lever bites hardest of the arc (owner 7200 vs 2400 grain matched; owner grain share up to 0.71) but churn falls only ~2.5→~2.3 and no 4-owner cohort forms. WOOD-poverty confound resolved by the sweep (cheap wood + big boost still no cohort; high boost → buyers collapse toward monopolization). The boundary is chicken-and-egg: the lock-in can only be EARNED by already sustaining the fluid role, so a rare 1-2 capitalize and dominate, never a class. Controls: productivity-only + non-durable not sticky; zero-build + capital-alone CapitalLeverInert. Completes a clean 4-step negative → occupation needs an explicit role-choice/assignment institution (or endowed/inherited capital), not a lever earned from within. (Codex review-of-results: PASS-WITH-CAVEATS, no P1; bounded to earned-from-within capital) |
| S22e | Endowed + inherited cultivation capital (role-topology slice 5) | **FINDING — even capital given UP FRONT and inherited does NOT produce occupation:** a default-off gate endows a minority of lineage households with a plow at generation (hash selection, conservation-baseline counted) + a plow estate-routing SWITCH (tools already inherit to the household heir; the lever toggles heir-route vs forced-commons), flowing through the unmodified S22c profit-stay (no exit edit). Verdict NoStickinessDespiteEndowment ×5. Lever bites massively (owner out-produces ~3×; 641–681 plow→living-heir transfers/run, heirs cultivate) but churn stays ~1× baseline, cultivation ~4%, cohort 0/8. Genuine, not an unreachable bar (Codex-verified): across the endowed_tool_count sweep (share 0.12→1.00) the cohort is flat 0/8 — even at universal ownership (owner id-share 0.59) no lineage persists ≥50%; they rotate. The binding constraint is the hunger/profit EXIT, not capital supply or provenance. Controls: no-inheritance + productivity-only not sticky; too-many-tools → UniversalOwnership; no-endowment → EndowmentLeverInert. Completes a clean 5-step negative → occupation needs an explicit role-choice/assignment institution that overrides the exit, not capital of any provenance. (Codex review-of-results: PASS-WITH-CAVEATS, no P1/P2; bounded to this endowed/inherited plow institution in this configured colony) |
| S22f | Voluntary fixed-term cultivation commitment (role-topology slice 6 — the TURN) | **FORMAL: NoStickinessDespiteCommitment 4/5 + TermTooShortFinding 1/5 (predeclared aggregate-churn bar). REAL RESULT: the arc's first stable occupational core.** A default-off gate lets a post-money eligible agent VOLUNTARILY commit to cultivation for a fixed term when its own realized cultivation-return signal (a reusable S22c-data predicate, not the exit helper) clears its outside option; while committed the hunger/profit exit can't turn cultivation off; at expiry it re-decides from fresh returns (renewal only if the signal still clears). Per-agent commitment state steers cultivating (not Vocation), digest tag 12 ON-only; headline on the expanded base with NO capital. For the FIRST time the lever forms a persistent, renewing, MINORITY committed cultivator core (14–30 ids ≥½ final window, commit-share 0.07–0.20, all renewed) + a working TWO-TIER division of labor (core takes 0.85–0.95 grain; fluid buyer majority survives + materially buys 17k–26k); money promotes, provenance clean, mortality+conservation hold. The ONLY unmet clause is aggregate churn (2.67–2.75 vs ≤0.5× bar) — it fails because the model now has a stable core + a still-churning fluid tier. Genuinely NOT a re-pin: fiat_pin → RePinScaffold (signal=0, no renewals), unprofitable_offer → CommitmentUnchosen (0 uptake), nonbinding_term(=1) → no persistence, ~1800 eligible decline; the commitment_term sweep {12,24,48,96} is outcome-driving. Separate observation: commitment + capital (secondary variants) → grain monopoly + lineage extinction (cull). Per classify-not-tune the predeclared negative label stands; the stable core is reported as the first positive sub-result, not relabeled SUCCESS. (Codex review-of-results: PASS-WITH-CAVEATS, no P0/P1; "the arc's turn — the first lever to stabilize an occupation"; rb-lite ended review_panel_failed on reviewer-infra timeouts, result independently verified) |
| S23a | Private land tenure (private-property arc, slice 1) | **FINDING — scarce excludable use-it-or-lose-it land does NOT stabilize occupation; it THRASHES.** Grain plots become excludable, heterogeneous (good-near/poor-far), claimed by money-free homesteading, harvested owner-only, lost-if-idle, inherited; re-entry penalty is spatial (lose your place → re-homestead far/poor land); sim-side gated plot registry + pre-world.tick single-targeter reservation + carried_grain_source; digest tag 13 ON-only; goldens byte-identical off. TWO methodological catches in review (not rubber-stamped): take-1's HardBarrier was a CAPACITY ARTIFACT (~48 agents vs ~12-24 plots; the sweep never varied total land) — take-2's population-scaled total-land axis {12,24,48,96} makes HardBarrier VANISH once adequate viable land exists, confirming the artifact; and a verdict mislabel (churn-didn't-drop → CommonsEquivalent) corrected to NoStickinessDespiteLand. Verdict NoStickinessDespiteLand ×5 {3,7,11,19,23}: with adequate land + open entry (viable margin 6-10, buyers survive+buy, money promotes, non-vacuous, guards hold) owner-exclusive lost-if-idle tenure THRASHES — claim→lost-on-idle→reclaimed-by-other → churn ~26-27 vs commons ~2.6 (~10x), owner share 0.75-0.80, no persistent cohort; no success window anywhere. Controls separate (property_off/non_excludable_deed/free_reclaim/no_forfeit → TenureLeverInert). Lesson: the exit-cost INSTITUTION'S DESIGN matters — S22f's binding voluntary contract stabilizes a core; this involuntary forfeiture rule destabilizes. Non-forfeiting title / money land-market deferred to S23b. (Codex review-of-results: PASS after the relabel; take-1 rb-lite run externally killed mid-round-2, cause unconfirmed, landed diff verified independently) |
| S23b | Post-money alienable land market (private-property arc, slice 2) | **FINDING — a post-money alienable land market goes THIN over owner-dominance; does NOT stabilize occupation.** Pre-money homesteading unchanged (idle-forfeiture off from tick 0, SALT bootstraps); POST-promotion plots become alienable assets bought/sold for SALT at an ENDOGENOUS capitalized-rent price (good plots ~86 SALT vs marginal ~1, gap_bps=850000 — strongly rent-tracking, NOT a constant); deterministic listing/bidding/matching (single sorted pairwise sweep, clear at ask); carrying cost + foreclosure as conserved transfers via an explicit land_fee_pool_salt sink; budget hysteresis (sold + spent → priced out of re-buying). Composes on S23a; digest tag 14 ON-only; goldens byte-identical off. Verdict LandMarketInert ×5 {3,7,11,19,23}: the market is physically real (prices track rent, foreclosures fire, priced-out traces exist, post-money-only, guards hold) but TOO THIN to be load-bearing — only 5-7 title trades/seed (< MIN_LAND_TRADES=8), churn ~20 ~ the matched no-market baseline ~21 (no drop), no owner-cultivator cohort, no success anywhere in the cap{0,1,2,3}/carrying sweep (free land → 100s of trades but rent signal vanishes → also inert). CONFOUND (disclosed, honest): the no-market baseline on this population-scaled S23a base is ALREADY owner-dominant + buyer-thin (buyers~1, owners~95% grain), so S23b tests whether a market can rescue an already owner-collapsed private-tenure regime (it cannot) — narrower than "land markets fail generally"; buyers=0/owner_grain~98% are the disclosed regime, not a conservation bug. Per classify-not-tune LandMarketInert is correct + non-post-hoc (per-seed non-vacuity fails 5-7<8; "non-vacuity passes" = aggregate endogeneity evidence only). S23 property arc = a clean PAIR of negatives (forfeiture THRASHES S23a / market goes THIN S23b) vs S22f's contract preserving a two-tier market. (Codex review-of-results: PASS-WITH-CAVEATS; rb-lite panel misconfigured with a stale S22d reviewer checklist — caught, run stopped at the round-4 codex-reviewer-clean state, gated on independent verification + Codex review-of-results) |
| S23c | Secure heritable land tenure (private-property arc, generational slice) | **NULL — `DisqualifiedNoInheritance` (deferred, unmerged; engine verified).** The honest counterfactual to S23a's forfeiture thrash: a SECURE (never-forfeited) title + a universal-heir inheritance engine (`settle_estate_to_heirs`/`transfer_secure_private_land_on_death`; pinned heir order live-child→nearest-kin→household-successor→colony-next-of-kin→revert; exactly-one-successor + no-dead-owner-plot conservation) + a partible fractional-share regime (conserved split among co-heirs). Digest tag 18 ON-only; goldens byte-identical off. The engine is CORRECT (probe-verified by forced mortality) but VACUOUS on the shipped base: OIKOS runs TWO DISJOINT populations — an immortal standalone cultivator roster (`lifespan=None`) that owns land but never dies/reproduces, and mortal reproducing lineage households (hearth-fed consumers) that never persistently hold a plot at death. Owners ∩ reproducers ≈ ∅ → 0 inheritance events across 306 death traces. Names the prerequisite: a base where the land-owning cultivators are themselves mortal and reproducing (S23d). Preserved on `feat/secure-land-tenure-impl-rb`. |
| S23d | Mortal-landowner demography base (private-property arc, generational slice) | **NULL — `DemographyBaseUnviable` ×5 (deferred, unmerged); the inheritance vacuity is SOLVED but the base is SUBSIDY-BOUND.** A base-building milestone (not a lever test; Codex-scoped option B) composing S21f + S22a + S21h floor + S23a claim + the S23c secure substrate (forfeiture off, no market) so the mortal reproducing lineage households ARE the persistent cultivator-owners; tenure-INDEPENDENT viability bar; strict P0 owner-identity (owner must be a lineage reproductive actor in the birth/kinship graph, not merely `lifespan=Some`; enforced by `immortal_roster_owned_plot_ticks==0` AND `non_lineage_owner_plot_ticks==0` AND `owner_old_age_deaths>0`). Digest tag 20 ON-only; goldens byte-identical off. The demographic fix WORKS: owners are mortal lineage reproducers (no immortal/non-lineage residue), die of old age (21–28), inheritance fires ENDOGENOUSLY in normal play (`inherit_eligible` 21–28 ≥20, real heir transfers, no forced mortality), money promotes (`seeded_minted=0`), born-in-sim agents own (19–26) — the S23c blocker is removed. BUT the economy is SUBSIDY-BOUND: final-window `floor=12768/12768=1.000` (100% own-labor emergency floor), `buyer_bought=0` — everyone self-provisions so no producer/buyer money economy forms (money promotes without sustained exchange). Not an artifact (floor runs after market clearing, nets out market consumption, doesn't pre-empt purchases). Echoes S21g (subsistence redundancy must precede specialization). Disclosed open risk: short adult lifespan (~27 ticks) — mortality no longer blocks inheritance, but surplus formation under mortality is unproven (`min_lineage_after_cold_start=0` = continuity still fragile). Honest next step = a NEW LEVER (finite rival outside-option scarcity that FORCES exchange, with predeclared controls), NOT tuning the floor to pass; S23c re-run stays deferred until a viable base exists. Verified: workspace green, goldens byte-identical off, fmt/clippy clean, suite 13/13; one Codex P1 folded in (`min_lineage` cold-start-cutoff units bug, verdict unchanged). Codex review-of-results ACCEPT-AS-HONEST-NULL. Preserved on `feat/mortal-landowner-impl-rb`. |
| S23e | Finite rival subsistence commons (private-property arc, scarcity lever) | **NULL — NO `φ` forces a market (unmerged); the binding constraint is BUYER INCOME, not scarcity.** The lever S23d pointed to (Codex-scoped a2): replace the unlimited own-labor emergency floor with a finite regenerating non-excludable RIVAL commons so subsistence access is rivalrous. Anti-smuggling done right: scarcity anchored to the MEASURED S23d baseline `D0=12768` (pinned + guarded by `s23d_baseline_reproduced_for_d0`), `r=φ·D0/window`, `φ` SWEPT {abundant 1.25, marginal 0.5, scarce 0.25}, never searched. Flag `rival_subsistence_commons`, digest tag 21 ON-only; goldens byte-identical off. Result: no `φ` forms a producer/buyer market — abundant→`AbundanceReproducesNull` (control ✓, reproduces S23d subsidy-bound, survival 0.69); marginal (the informative cell)→`SubsistenceBoundDespiteScarcity` (money promotes, owners produce+sell surplus, commons scarce — yet alive non-owner `buyer_bought=0`, survival 0.34); scarce→`MoneyFailure` (bootstrap collapse, survival 0.17). CORRECTLY-SCOPED FINDING (Codex review-of-results ACCEPT-AS-HONEST-NULL, code-verified NO confound — the `bought_food_of`←`Bought` buy path is reachable, just not taken; NOT the mortality wall — owners have surplus `produced_minus_consumed` 330–779, `owner_sold`≤106): on this base a finite rival commons does NOT force a sustained market because **hungry non-owner demand has no sustained purchasing-power loop** (a one-time money endowment that depletes, no wage/rent/payment stream) — scarcity + owner surplus are not sufficient. Metric caveat: `owner_sold` lifetime-cumulative vs `buyer_bought` final-window/alive-non-owner (no contradiction). Verified: workspace 40 suites green, goldens byte-identical off, fmt/clippy clean, suite 11/11; rival conservation + after-market S21h routing faithful. Process caveat: rb-lite converged in 1 round and the second (claude) reviewer failed to launch (`claude: command not found`) — gated on independent verification + Codex review-of-results, not the panel. Next step = a **buyer-income / money-circulation lever** (labor market / wage-rent-payment loop), NOT another scarcity tweak; the generational-land thread is blocked on the demand-side income loop. Preserved on `feat/rival-commons-impl-rb`. |
| C1 | Wage labor / circular flow of income (civilization-core arc, keystone; the buyer-income lever S23e named) | **NULL — `WageMarketVacuous` (unmerged); voluntary wage labor does not BOOTSTRAP the circular flow.** On the S23e marginal base (φ=0.5), an owner hires a hungry non-owner for a money wage paid *now* from the owner's OWN prior bread-sale earnings (anti-subsidy retained-earnings ledger). Ordinal worker ask (`reservation_labor_ask`, above Leisure) + new OWN-MONEY employer bid (`appraise_labor_hire_for_money`: wage debited from present gold vs expected proceeds as a dated receivable — no credit) imputed from the LOW realized bread price the poor buyers pay; pre-market commons-sufficiency outside-option gate; conserved wage escrow with full death routing + money/escrow invariant; per-worker FIFO wage-proceeds attribution. Flag `wage_labor`, digest tag 22 ON-only, goldens byte-identical off. Result across 5 seeds + whole φ sweep: **no voluntary wage clears** — the owner's willingness-to-pay sits BELOW the worker's reservation ask (`circular_flow_forms=0/5` at every swept threshold and every φ — not tuned). The null is ECONOMIC not artifact: the `FiatWage` control FORCES 8 hires (machinery reachable); controls separate (`NoWageOffered`→S23e null; `FiatWage`/`SubsidisedWage`→`WageScaffoldOnly`). A third, deeper outcome than anticipated — not `CircularFlowForms`, not even `WageInertDemandStillDead` (wages never clear at all). The demand deficit is self-reinforcing; voluntary bilateral wage contracting can't self-start the loop (the employer-side chicken-and-egg). Codex review-of-results ACCEPT-AS-HONEST-NULL, no confound. Verified: workspace green (0 failed), wage_labor 6/6, goldens byte-identical off, fmt/clippy clean. Built via rb-lite (full 8 rounds, healthy 2-reviewer panel). Scoping (the Austrian wages-fund): C1 ruled out MONEY-WAGE contracts on a base with no accumulated savings — the Böhm-Bawerk/Strigl prediction (a wage is an advance out of prior saving), NOT an indictment of voluntary exchange. Next levers = the VOLUNTARY ones (in-kind/natural wages — the measured gap is a *money* gap; share contracts/tenancy — no advance needed, the C4 shape; the accumulation horizon), with state-fiscal/credit injections as optional interventionist comparisons (in the game, the state is an optional player intervention, never required). C2/C3/C4 deferred pending a living flow. Preserved on `feat/wage-labor-impl-rb`. |
| C1R | Voluntary output-share tenancy (sharecropping — the no-advance contract; P1 of the replan) | **FINDING — `ShareClearsButNoLift` (unmerged): the no-advance contract CLEARS voluntarily — the first voluntary labor institution to open on a mortal base — but only as TRANSIENT scarcity relief.** On the C1 stack (tags 18/20/21/22), flag `share_tenancy` tag 23 ON-only: a landless worker (structurally excluded from homesteading by the S23d owner-identity design — disclosed) works an owner's **at-cap** plot (regen otherwise destroyed; draw bounded to regen; `share_stock_drawdown=0` everywhere) for a pinned swept share of realized bread. No advance, no money requirement (not promotion-gated); worker acceptance = bread-denominated ordinal rank-walk above Leisure (exact integer floor shared with the split); owner acceptance = cap-waste dominance; split booked once, before the own-use consume, owner share via origin-preserving conserved transfer, worker attributed producer. Result (φ=marginal, 5 seeds): 31–54 voluntary contracts/seed clear and move 600–6,250 loaves of worker share income at exact split ratios, with the same-seed `WageComparative` cell printing `WageMarketVacuous` beside it — the C1 advance/money-gap reading DEMONSTRATED. Voluntariness ×2: abundant commons → `ShareVacuous` (zero uptake — contracting is a scarcity phenomenon); `ForcedShare` separates as scaffold. BUT: `renewals_total=0`, `final_contracts=0` on every voluntary cell → `survival_lift=0`. Review-of-results (ACCEPT-AS-HONEST-FINDING, no P0/P1/P2): the no-renewal is ECONOMIC not wiring (forced renewals=2281 prove reachability) — the binding margin is the worker's own outside-option gate (**the contract feeds the worker out of the hungry eligibility pool by term end**), and share bread **substitutes 1:1 for commons draws** up to need, so consumption is re-sourced, not raised; labor demand is episodic by construction (~2 contracts/worker, cycling). Caveat: the worker bread-acceptance never binds on the hungry pool (binding margins = outside option + owner at-cap). All guards hold (conservation/commons/money/anti-title/S23d counters/provenance); goldens byte-identical off; clears=0/5 at every φ/share/term cell (not tuned). Verified: workspace green, share_tenancy 10/10; rb-lite clean in 5 rounds (round-5 panel 1-of-2; round-4 full 11-crux claude review no P0/P1/P2). Preserved on `feat/share-tenancy-impl-rb`. Follow-ons the traces name: renewal-fate + commons-substitution telemetry, a **forward-provisioning persistence probe** (renewal chosen BEFORE hunger returns), and **in-kind wages from the owner bread fund** — the share contracts leave owners holding a positive produced bread fund, i.e. the wages-fund whose absence made C1 vacuous. |
| P1.5 | Forward-provisioning persistence probe (term-horizon worker forecast + renewal-fate/substitution telemetry) | **FINDING — the forward-looking worker ROTATES instead of renewing (unmerged): removing the myopia does not create tenure — it transforms the institution into a standing rotational labor market.** On the C1R stack, flag `share_forward_provisioning` (tag 24 ON-only): the worker's outside-option + acceptance questions extended from this-tick to a TERM-HORIZON pure forecast of its own deterministic need (closed-form hunger law, held-bread-first depletion, engine-exact cap-before-draws commons recurrence over the eligibility roster; symmetric new/renewal; real ladder-derived leisure guard; no history, no prospective income). Slice A telemetry (the C1R RoR ask): per-cause renewal-fate map + per-agent commons attribution. Results (post-fix, 50 forward cells): 44 `RenewalStillDeclined`, 5 `ForwardGateInert` (abundance), 1 `StandingTenancyLifts` (term=24 seed=3: renewals=1, 19 standing final contracts, survival_lift=+8 — crosses the PRE-DECLARED bars exactly; scoped threshold-marginal inside a rotational regime). Fed-out = 99.2% of all renewal fates (5,495/5,537) — the C1R null now MEASURED and it SURVIVES the forward gate: one term's share income rationally covers the next term (satiation, not myopia). The gate transforms scale instead: 4–10× contracts, near-universal participation (32/32), ~10× worker income, doubled consumption, survival_lift=8 in pockets (net-new production from mobilized at-cap regen). Second wall exposed: tenure is MORTALITY-BOUNDED — most contracts end at the death seam (term=24: 1,172 contracts, 55 live-live expiries), so contiguous tenure needs SUCCESSION. Substitution MEASURED at ~3–37%, not 1:1 → C1R §23 correction (no-lift was income-magnitude, not crowd-out). RoR round 1 REJECT (P1: old-age deaths never settled pending contract grain — a C1R-era gap made load-bearing by death-dominated volume) → seam fix + regression → round 2 ACCEPT-AS-HONEST-FINDING, no P0/P1. Spec impl-59, 2 xhigh rounds to SPEC-READY; rb-lite clean in 3 rounds. Preserved on `feat/forward-provisioning-impl-rb`. Follow-ons: C1N in-kind wages (owner bread funds now large — owner_grain_settled ~70k in term=24 cells); a tenure-succession probe (heir assumes the estate's live contract). |
| C1N | In-kind (bread) wages — the fixed-wage twin of share tenancy (advance-based labor paid from the owner's produced-bread fund) | **FINDING — the advance CLEARS where money could not; the wages-fund doctrine confirmed, scarcity-dependently (unmerged).** On the DECOMPOSED base (`feat/settlement-decomp`), flag `in_kind_wage` (tag 25 ON-only): C1R's cap-waste plot contract with an UP-FRONT bread advance (floor = P1.5's `forecast_term_need_unmet`) + worker-share 0 (worker cultivates the reserved plot, transfers 100% product to owner, fed only by the advance); two plain conserved transfers, no escrow; reuses the isolated `share_tenancy.rs` machinery + P1.5's forecast. Result (5 seeds, guards all hold — conserved/registry/commons/money/provenance_identity, `endowment_funded_hires=0`, `term_starvations=0`): the same-seed MONEY-wage comparative clears ZERO (`WageMarketVacuous`) while the in-kind advance clears **3–47 hires/seed** at marginal φ (real advance bread, owner `SelfProduced` fund drawn down) — the advance/money-gap reading DEMONSTRATED a third time; dominant decline is `owner_insufficient_fund` (productivity gate never binds) — the wages-fund constraint biting as predicted. φ-DEPENDENT persistence: at **scarce** φ 2/5 seeds land `InKindWageClearsAndLifts` (sustained final hires 12–13, survival_lift +2–3 vs matched no-contract baseline — real net-new bread from mobilized at-cap regen); at **marginal** clears transiently then fades (`InKindWageVacuous` — a FINAL-WINDOW SUSTAIN label, NOT "no contract cleared": 47 cleared mid-run); at **abundant** no contracting. Wage-vs-share reported as matched-cell accounting, NOT a dominance claim (both voluntary forms clear under scarcity, both fade). Spec impl-60, **4 xhigh rounds** to SPEC-READY (two P0s caught before any build: the original grain-conversion mechanism was vacuous — 1 bread/bundle ≤ worker's accept → reframed as C1R's fixed-wage twin; escrow-till-release starved the worker → advance paid up front, dissolving the escrow). rb-lite clean in 5 rounds; RoR ACCEPT-AS-HONEST-FINDING (framing correction: lead with real clearing + φ-dependence, not the marginal "vacuous" label). Preserved on `feat/in-kind-wage-impl-rb`. Next probe: the succession / death-seam wall (why the fund + final-window continuity collapse). |
| C1S | Tenure succession — the heir assumes the estate's live share contract at owner death (the death-seam probe; P1.6) | **FINDING — succession removes the death wall, but standing tenure STILL does not form; the arc closes on the worker exit (unmerged).** On the DECOMPOSED base (`feat/in-kind-wage-impl-rb`), flag `share_contract_succession` (tag 26 — flag byte only; the succeeded owner=heir rides tag 23's existing owner field): on a mortal owner's death the heir who inherits the plot assumes the owner side of a live share contract (in-place `contract.owner` rewrite) IF heir re-consents (cap-waste gate) AND worker re-consents (`share_worker_accepts_bread`); else dissolve. Voluntary re-formation, not a ratchet; conservation is a no-op (grain stays with the continuing contract); reuses the isolated `share_tenancy.rs` machinery; scoped to impartible/single-heir (partible/worker-death/in-kind → dissolve). Result (5 seeds × φ, guards all hold — conserved/registry/commons/money/anti-title/identity/succession_registry, fates_consistent): the mechanism ENGAGES robustly (**1–76 successions/seed** survive owner death into heir ownership — NOT `SuccessionInert`; `heir_declined` 1–9 = heirs preferring to work the plot; `worker_re_declined` 5–138 — both voluntary gates bite), but lands uniformly on the pre-named null **`SuccessionButStillTransient`**: NO succeeded relationship reaches the final window (`final_open_succeeded=0`, `post_succession_renewals=0` in EVERY cell) because the worker-satiation fade dominates (`renewal_fed_out == renewal_hints`, 100% fed-out). The owner-death seam was NOT the binding constraint — the worker's satiation exit is. Survival_lift=+4 at scarce φ is the same transient relief (matched-baseline), correctly NOT `StandingTenure` (the succession-specific classifier keys on succeeded relationships, not colony-global open contracts — validated against a seed where open=137/lift=8 would mislabel). **ARC CLOSE:** the fifth elimination — after S22's incentive/capital levers and P1.5's myopia and C1N's money-gap, mortality is now ruled out; every voluntary lever that leaves the worker free to exit when fed yields clears-but-does-not-persist. The single binding constraint on a standing occupational institution here is the **worker's satiation exit**. Spec impl-61, 2 xhigh rounds to SPEC-READY (same-tick death-race guard + succession-specific classifier); rb-lite clean in 2 rounds (two rate-limit interruptions absorbed by retry); RoR ACCEPT-AS-HONEST-FINDING, no P0/P1; two disclosed P3s (conservative same-batch heir-recompute; unexercised renewal-threading). Preserved on `feat/succession-impl-rb`. Next: an explicitly exit-overriding institution (coercion/lock-in — not voluntary) OR pivot to C3R (mortal chain-producers), now unblocked. |
| C3R.a | Mortal chain-producers, no succession (civilization keystone, slice 1 — the mortal production chain) | **FINDING — `ChainCollapsesOnProducerDeath` ×5 (unmerged): the production chain dies with its producers; the motivating null for role succession + capital inheritance.** The whole prior arc ran on IMMORTAL producers (`lifespan: None` non-lineage roster, skipped by the old-age reaper); C3R makes the grain→flour→bread chain mortal. Slice 1 introduces producer mortality and NOTHING else. Flag `mortal_chain_producers` (tag 27, flag byte only), new base `frontier_mortal_producers()` = `frontier_capital` + the flag: the seeded latent mill/bake producers become LIFESPAN-ONLY mortals (demography's own lifespan draw; `household: None` kept, `producer_subsistence` cushion kept → no hearth coupling, no digest delta beyond the flag byte); byte-identical flag-off (`frontier` + `frontier_capital` goldens unchanged). The one companion change closes the confound the 4-round spec-review hammered out: producer FORMATION (build a mill/oven, or adopt Miller/Baker) is gated to MORTAL agents only on both capital-build paths (`run_capital_formation` legacy loop + `start_per_agent_builds`) and role adoption (`run_role_choice`), so the ~68 immortal gatherers/consumers cannot rebuild the chain and fake a self-repair — `immortal_producer_count == 0` is a hard guard. Immortal gatherers/consumers stay as a fixed surround (stable grain supply + bread demand), isolating producer mortality as the single variable. NO role succession, NO capital inheritance, NO mortality term in the capital appraisal (those are C3R.b/c). Result (SEEDS=[3,7,11,19,23], RUN_TICKS=1200, guards all hold — conserved/registry, `immortal_producer_count` max=0): uniform `ChainCollapsesOnProducerDeath` — 130–174 producer old-age deaths/run, milling+baking stages cannot stay jointly staffed (Capital-STAGE staffing collapses to a single surviving producer; era rung sits at Forager on this designated-money base regardless), bread 27–48. The null is instrumented HONEST, not artifact: reservoir provably closed (immortal_max=0), NOT a thin-pool artifact (mortal builder/adopter pool healthy at 5–6, so `CollapseFromThinMortalPool` correctly NOT triggered), NOT apathy (role re-adoptions 125–171/run), NOT an investment freeze (mortal builders complete the 16-cycle-payback mill 2–3×/run). The chain churns through re-adoption + occasional rebuilds but never STABILIZES: a producer dies before its capital pays back and each dead producer's mill sinks to the commons — the payback horizon biting as Böhm-Bawerk predicts (2–3 builds vs ~150 deaths). The satiation exit that closed the voluntary-labor arc does NOT govern here (a chain producer is profitability-locked, not satiation-gated) — the constraint is genuinely new: mortality + the payback horizon. Directly motivates C3R.b (role succession — smooth role transfer instead of frantic re-adoption) + C3R.c (capital inheritance — the mill passes to an heir instead of sinking to commons, preserving payback across generations). Spec impl-62, **4 xhigh spec-review rounds** to SPEC-READY (each REMOVING mechanism toward the minimal experiment: R1 caught the immortal-replacement reservoir → mortal-only formation gate; R2 the additive-hearth double-provision + thin-pool confound; R3 the dedicated-households over-correction → thick-pool scaffold, removed; R4 confirmed the lifespan-only + existing-lineage-refill design). rb-lite clean in 6 rounds; RoR ACCEPT-AS-HONEST-FINDING, no P0/P1 (one non-blocking phrasing note: "Capital-stage staffing collapses; era rung stays Forager", not "regresses from Capital"). Preserved on `feat/mortal-producers-impl-rb`. |
| C3R.b | Capital inheritance for mortal chain-producers (civilization keystone, slice 2 — does the mill passing to an heir lift the C3R.a collapse?) | **FINDING — inheritance preserves chain STRUCTURE in a narrow subsidy window but every persisting seed is FLOW-CAPPED; capital continuity ≠ productive use (unmerged; v2 after a result-review reject).** C3R.a's mill sank to commons on death (capital destroyed). C3R.b gives the mortal producers bounded REPRODUCING households (6 producer houses × 1 producer, cap-swept) so a dead producer's mill routes to a live HEIR via the EXISTING estate seam, and the heir (holding the mill) re-adopts via the EXISTING mortal-gated S7 tool-holder path — NO new succession code (research confirmed estate+S7 already compose; the only missing piece was C3R.a producers having `household: None`). Flag `mortal_producer_inheritance` (tag 28), new base `frontier_mortal_producers_heritable`. **v1 result-review REJECT (the lesson):** the mechanism worked perfectly (294/294 tools inherit, 0 heirless, ~291 heir-adoptions) yet bread=0 — but the producer-household HEARTH floods bread demand at the PINNED `food_provision=3`, flooring the response variable BEFORE inheritance is evaluable (a classify-not-tune violation). **v2 sweeps the confound:** producer-house hearth `food_provision ∈ {0,1,2,3}` (test-level axis mutating the appended HouseholdSpecs — no config knob, no digest change) × producer-house `cap ∈ {1,2,3}` (cap=1 = no-reproduction necessity control); `producer_subsistence` restored (diagnostic ruled it out as the confound); SPLIT verdict `StructureVerdict` (BaseUnviable / SubsidyFloodsChainDies / StructurePersistsUnderInheritance / StructureDoesNotPersist) orthogonal to `FlowVerdict` (FlowCapped / FlowRuns), the v1 `ControlDidNotCollapse` disqualifier removed (the inheritance-denied control is now the matched re-building contrast). Result (SEEDS=[3,7,11,19,23], **1600 ticks**, guards hold — conserved/registry/money, `immortal_producer_count=0`, old bases byte-identical): at `food_provision ≥ 2` the hearth-mint (scaling 0/9387/36612/54924 with the subsidy) FLOODS and all cells die (`SubsidyFloodsChainDies`, bread 0); at `food_provision=0` reproduction is too thin for heirs (`StructureDoesNotPersist`); in the **narrow viable window `food_provision=1, cap=2`, 4/5 seeds → `StructurePersistsUnderInheritance`** — both milling+baking stages jointly staffed ~1500/1600 ticks (the keystone's first STRUCTURAL positive) — but **every persisting seed is `FlowCapped`** (bread ≈ 9, bread-per-staffed-tick ≈ 0.006; seed 7 doesn't persist). The INVERSION is measured not asserted + an intrinsic bind: inheritance sustains structure only by keeping the producer households populated → they reproduce (357 births vs the control's 16) → the reproduction carries the hearth subsidy that floods bread demand (floored bread price, thin trade) → output capped. The matched control (deny tool inheritance → households die back → chain runs on constant RE-BUILDING) makes it a clean contrast: re-building produces real bread (≈1869) but can't hold the stages staffed (`StructureDoesNotPersist`); the `cap=1` no-reproduction control proves inheritance CANNOT persist structure without heirs. **Inheritance buys continuous structure at the cost of flow; re-building buys flow at the cost of structure** — capital continuity sustains occupancy, not productive use (Böhm-Bawerk from the other side). Capital destruction was necessary-but-NOT-sufficient; the binding next constraint is the DEMAND side (breaking the reproduction↔hearth-subsidy coupling), NOT role succession (inherited tools already reach heirs + re-adopt in the viable cell). Honestly narrow: one subsidy point, 4/5 seeds, flow-capped throughout — reported across the sweep (informative L-slice: food at cap=2, cap at food=1), not a broad claim. Spec impl-63; v1 SPEC-READY 1 round, result-review REJECT (confound); v2 focused-confirmation SPEC-READY, rb-lite clean in 2 rounds, result-review ACCEPT-AS-HONEST-FINDING. Preserved on `feat/mortal-producer-inheritance-v2-impl-rb`. |
| C3R.c | Earned provisioning — the circular flow (civilization keystone, slice 3; the attack on the recurring demand wall S23d/S23e/C1/C3R.b) | **FINDING — formal classifier `EarnedIncomeInsufficient` (every headline cell); causal finding: income feeds the LIVING but never funds REPRODUCTION — the prior-saving problem relocates from the wages-fund to the family provisioning fund (unmerged).** Retires both producer-side mints (producer-house `food_provision=0`, `producer_subsistence=0`) and provisions the producer households from the producer's EXTERNALLY-EARNED bread revenue: on a member's own UNPROVIDED Now bread want, a conserved gold transfer funds one loaf at the last realized price and the member bids via its own unmodified machinery (no pool, no bid override, no demand nudge; belief-lag measured via `funded_but_unfilled`). The P0 ledger credits cross-household sales only, split by buyer class — **genuine external = consumers + gatherers + lineage**, producer-class recirculation excluded (`AccountingLoopOnly` pre-named); FIFO earned/endowed gold buckets spend earned-first (`endowment_funded_provisioning` disclosed). Controls: stock-provisioning, no-provisioning, mint-on C3R.b reference (reproduces the landed grid); lineage surround-mint sweep {3,1,0} (0 destructive/disclosure-only). Flag `earned_provisioning` (tag 29), base `frontier_mortal_producers_earned`; all prior bases byte-identical off. Result (SEEDS=[3,7,11,19,23], 1600 ticks; conservation/money/registry hold, `immortal_producer_count=0`, workspace green): **nobody starves** — adults feed themselves at the floored price out of birth-gift gold, and the headline transfer mechanism executed **ZERO times in all 15 eligible runs** (mechanically reachable — branch live by inspection, 16-gold birth gift vs price 1 → gap never positive; a C1-shaped null AND a revealed design mismatch: reactive consumption finance cannot create the proactive stock that binds). **What fails is reproduction**: births 357 (hearth-on) → 1–5; the birth gate debits FOUR SAVED food units from parent stock, and present-hunger buying feeds but never SAVES → no children → no heirs → the structure dies as C3R.b's no-hearth bracket. **A mortal economy whose agents demand only against present need cannot fund its own reproduction.** The price never recovers: surround mint present → floored-but-active (Some(1), ~580 trades); reduced {1,0} → the late-window market dies outright (price None, trades 0) — though producer extinction truncates supply first, leaving the recurring-vs-depleting demand question open. Positives: flood retirement lifted output while staffed (42 vs the reference's 9); Slice-A answered the durability question — **the gatherers (recurring WOOD income) are 87% of genuine external revenue**, not the depleting consumers (one-time 2,640-GOLD endowment). Disclosed limits (RoR): zero transfers ≠ per-member-measured affordability (arithmetic-supported; no branch counters); vocation-aggregated buyer-gold not clean depletion evidence; `members_fed_by_purchase` counts events not dependents; a DORMANT ledger provenance gap (same-household purchases skip without reattaching earned provenance) must be fixed before trusting any future POSITIVE run. Next slice (RoR-endorsed): **individual saving ahead of need** — a parent-facing future-bread motive purchasing + retaining the four loaves through existing market machinery (purchased stock already passes the birth gate; nothing structural missing). Spec impl-64, SPEC-READY in 3 xhigh rounds (P0 self-dealing guard structural; funded-query rule pinned to existing observables); rb-lite clean in 2 rounds; RoR ACCEPT-AS-HONEST-FINDING with the reframed headline + formal label retained for auditability. Preserved on `feat/earned-provisioning-impl-rb`. |
| C3R.d | Saving ahead of need — the birth-stock motive (civilization keystone, slice 4; the first purely BEHAVIORAL slice) | **FINDING — the saving motive works as built and the trap holds: a bootstrap/allocation trap that individual saving cannot escape (unmerged; panel consensus-failure adjudicated).** C3R.c's named missing behavior, built minimally: while a producer household is below cap, members carry the FULL 4-unit `Want{Good(staple), Horizon::Next}` block (the producer-input/scholar-buffer pattern — a real bid + reservation against both eating and the ask ladder; the full-target form is load-bearing, a deficit-count would unreserve accumulating stock); parameter-free (count = `child_food_endowment`, trigger = the gate's own cap). Slice 0 landed the C3R.c ledger provenance repair (lot-preserving reattachment, attribution-only, untracked==0 invariant). A conserved OUT-of-household stock-injection **sufficiency control** (mode-exclusive, rollback, richest-donor deterministic). Flag `birth_stock_saving`, tag 31 (flag + injective mode byte; tag 30 taken); five prior bases byte-identical (scales are digest-serialized, so ON-path digests change by design). Result (SEEDS=[3,7,11,19,23], 1600 ticks; conservation/money/registry hold): **the control confirms the premise emphatically within bounds** — at 690–730 otherwise-eligible opportunities/run, four loaves were the final missing birth condition EVERY time (`failed_injected_births=0`, endowment block → 0, the size cap becomes the binder; births ~2 → 702–730 as CAP-LIMITED replacement throughput, and the claim is bounded: recurring out-of-household REDISTRIBUTION proving local gate sufficiency, NOT endogenous stock formation; donor class unrecorded). **The motive is mechanically alive but cannot restore continuity**: wants 384–540/run, only **3–7 attributable purchases** clear (attribution pinned to a pre-market snapshot), stock reaches four 0–3×, births never materially exceed the reference. Four evidentiary seeds walk three ladder rungs (BirthsResumeStructureStillDies / BirthStockRaceLost / StockReachedBirthsStillBlocked ×2); seed 7 excluded by the pinned mint-on precondition (it never persisted in landed C3R.b — a disclosed one-seed loss per the preregistered guard). Honest diagnosis: a **BOOTSTRAP/ALLOCATION TRAP** — final-window chain output is dead and surviving hearth bread never becomes reproductive stock in producer households; the telemetry cannot yet separate insufficient offerable surplus from priority loss to hungry buyers (~590 trades/run at the floor while the saving bids almost never win). Precise statement: "no uncommitted surplus reaches saving," NOT literally "nothing to save." The circle: no chain → no bread winnable → no birth stock → no heirs → no chain. **An individual saving behavior alone does not escape a low-level equilibrium this deep.** Process (disclosed): rb-lite ended CONSENSUS_FAILURE after 7 rounds over one codex P1 (the implementer's non-bread Earned credits fixed a real C3R.c Miller-income gap but bypassed the bread-only class split); orchestrator-adjudicated — credit kept, CLASS-TRACKED + disclosed as a post-preregistration measurement-only amendment (empirically: producer-class non-bread revenue 0–14 gold vs 510–881 external — the bypass negligible in practice; `AccountingLoopOnly` stays bread-only as preregistered); the round-7 claude reviewer degraded to noise → gated on codex review + independent verification + RoR. Follow-up debt (verified, non-blocking): counter assertions, donor-class telemetry, a synthetic classifier table, ask/bid-loss telemetry. **Next lever — NOT another individual behavior**: instrument the allocation contest, then a coordination/transition institution (granary / priority set-aside / the C3R.b subsidy as a trap-escape with a hysteresis withdrawal test / a finite initial stock bridge — which the recurring control does NOT already prove sufficient). Spec impl-65 SPEC-READY in 2 xhigh rounds; RoR ACCEPT-AS-HONEST-FINDING conditional on the narrowed framing. Preserved on `feat/birth-stock-saving-impl-rb` (tip `45a922e`). |
| C3R.e-obs | The allocation-contest instrumentation (pure observation; the prerequisite both reviews demanded) | **RETRACTED AS STATED — see §40.** **DIAGNOSIS — `MixedDiagnosis` ×5: three correlated economic bottlenecks at ~⅓ each, microstructure 2–7% — the bootstrap trap SURVIVES its sharpest disconfirmation challenge (unmerged; RoR REJECT→repair→ACCEPT).** For every saving quote-opportunity (LITERAL C3R.d attribution-snapshot membership on money-priced spot-pass ticks) that fails, exactly ONE outcome by pinned precedence — NoBidPosted / SelfAskOnly / NoExecutableAskInWindow / AllAsksAboveLimit / CompetitiveLoss{PreEntryOrder→Micro regardless of price | HigherLimit | EqualLimitEarlierSeq | PostExitConsumption→Residual, × bid-post-time winner intent} / ExecutionResidual — from a four-record tick-keyed allocation trace (post-cancellation pass-start book snapshot; TOTAL quote attempts from both money loops; intra-pass quote exits; seq-keyed executions), enabled once, record-only, never serialized, never read by any decision path. INERT TWICE: digest ON = OFF + the single two-byte tag-32 emission (byte-for-byte after removal); the pinned oracle re-runs the FULL C3R.d four-cell classification under observation and asserts the landed verdict enums + exact metrics. Shares over unfilled opportunities (SEEDS=[3,7,11,19,23]): OfferScarcity .22–.38 (includes priced-out), AllocationPriority .25–.35 (higher-limit hungry bidders win), GoldBind .28–.38 (**= NoBidPosted under reservation/posting logic, NOT proven literal gold scarcity** — reason sub-counts not retained), Microstructure .02–.07, Residual ≤.06; no family ≥ ½ anywhere. ENDORSED CONCLUSION (RoR verbatim): "correlated economic bottlenecks, microstructure minor, direct provision as the maximin next intervention" — the families are mutually-exclusive PROXIMATE states, not proven independent walls (near-zero upstream output could generate all three), which is why the selected lever bypasses all three at once (direct stock provision, gate-proven by the C3R.d control) tested as IGNITION + WITHDRAWAL/HYSTERESIS, not assumed sufficient. PROCESS: first submission REJECTED for a false-green guard (the oracle PRINTED expected verdicts; 3 metrics underdetermine the 4-cell classifier) → repaired (shared real classifier asserted; table-driven branch tests incl. the first-(limit,seq) payload rule; an independent per-tick opportunity recount) with the diagnosis byte-identical before/after. Slice 0 cleared the D1 counter-assertion debt. Spec impl-66, 3 xhigh rounds to SPEC-READY; rb-lite clean 5 rounds + 2-round repair; flag `saving_allocation_obs`, tag 32. Preserved on `feat/saving-allocation-obs-impl-rb` (tip `06e3180`). |
| C3R.e | Ignition and withdrawal (civilization keystone, ENDGAME — can a finite intervention outlive its own removal?) | **FINDING — the escape experiment cannot yet be POSED: undetermined-class verdicts across the grid; the demand horizon binds before hysteresis is measurable (unmerged).** Three finite interventions (A1 one-shot conserved redistribution of 24 loaves @ tick 50, non-producer donors, dose detector; A2 generation-time additive endowment split into launder-proof intervention-origin lots at the ledger bootstrap; B the landed C3R.b staple support pair — food_provision=1 AND the cushion's staple leg — withdrawn whole @ 400, the cushion's untrackable WOOD leg disabled all run) × two regimes ({current}; {durable} = producer wood_provision=0 + gatherers=48), against the six-criterion bar: GLOBAL origin-flag exhaustion (the flag survives the market Bought-retag — order-preserving, adjacent-coalesce only; estate-to-commons = terminal disposal), drawn-lot birth funding (births ≥1, Bought|SelfProduced only), landed structure/flow + an all-goods revenue leg, live external demand (genuine trades AND gatherer purchases) per absolute 160-tick window, matched no-ignition twin on identical intervals; HysteresisHolds (any 5-window streak, checked FIRST) alone licensed multiple-equilibria language; relapse the stated default. Flag knobs under tag 33 (one fixed injective record). RESULT (35 runs, all guards hold, all landed suites reproduce): **A1 IgnitionShortfall ×5 — dose 0 everywhere; the RoR's deterministic re-derivation: every original producer founder is DEAD by tick 36 (lifespans 18–36), so the tick-50 shot arrived at heirs or extinct households** (exact gate split uninstrumented — disclosed debt). **Durable-regime cells voided ×4 by the preregistered guard: PERMANENT support fails structure on 4/5 seeds** — the composite regime (producer warmth expense + doubled gatherers) markedly less robust, the expense the leading mechanism, not a proven sole cause. **Every eligible window in every measuring cell: external demand dead** (EDD@560 mostly, @160 once; criterion v verified live — seed 19's early window passes v before demand dies). Current-regime seeds 7/19: IgnitionNeverIgnites under the stricter early-window observation lens. Matched references trapped 10/10. **Endorsed framing: no relapse proven, no unescapability claimed — the ladder refused every false claim; what is proven is that the demand base dies before any escape can be evaluated, and the program's oldest wall (S23e→C1→C3R.c: no demand survives) is now demonstrably the wall in front of the trap's exit.** Anomalies adjudicated: A2's first-window 12-of-24 = exact tick-0 consumption of front-loaded lots (6×2); one result-neutral eligibility-boundary mismatch (A2 start>0 vs spec ≥0) to fix before oracle reuse. Spec impl-67 SPEC-READY in 3 xhigh rounds (the resale-proof origin flag; era semantics; RegimeUntrapsWithoutIgnition; the B-WOOD closure); rb-lite clean in 1 round (claude); RoR ACCEPT-AS-HONEST-FINDING with corrected framing. Preserved on `feat/ignition-withdrawal-impl-rb` (tip `f6d68a4`). |
| S24a | Endogenous commitment-norm spread (institution-selection arc, slice 1) | **MIXED FINDING — a working institution CAN propagate by generic local imitation of observed success, but cleanly only sometimes.** Gates S22f's commitment behind a per-agent adopts_commitment_norm bit; a deterministic minority seeds it; non-adopters copy a better-off observed neighbour's norm bit scored ONLY on a normalized GENERIC alive/hunger/food score (SALT excluded; score-purity invariant forbids reading institution/profit fields; S22f mechanism otherwise unchanged). Composes on S22f+S22c; digest tag 15 ON-only; goldens byte-identical off. Per-seed tally {3,7,11,19,23}: 3 UniversalCommitmentRePin (3,7,19 — adoption over-spreads past 0.6, fluid buyer tier collapses), 1 DriftNotSelection (11 — its matched random-imitation null also reproduces the core), 1 InstitutionSpreadSuccess (23 — bounded 0.57, surviving buyers, beats its random null). The norm genuinely spreads (seed ~12 → ~50 adopters), non-seed agents commit+renew, a core forms, all copy drivers generic (salt=0), money/mortality/provenance/conservation hold — but under STICKY (never-abandoned) adoption it usually over-spreads or isn't separable from drift; clean bounded selection-driven spread is the minority. Anti-smuggling held (generic score + score-purity + per-seed random null). PROCESS: the rb-lite run died in iteration 1 (main swept, codex implementer orphaned+hung after the suite passed; NO panel ran) → gated on independent verification + Codex review-of-results, which returned FAIL-as-classified → two test-only fixes (per-seed drift check [an aggregate gate had masked seed 11's drift]; honest unprofitable_seed reporting [term=1 still spreads the bit via transient food advantage but forms no core]) → post-patch tally matches Codex's predicted honest outcome. Clean positive (non-sticky/abandonable adoption) deferred to S24b. Workspace 97 suites, all goldens byte-identical (28 goldens_unchanged), commitment_norm_spread 12/12, fmt+clippy clean. |
| S24b | Abandonable commitment-norm adoption (institution-selection arc, slice 2) | **FINDING — abandonable adoption DISSOLVES the institution; generic welfare-imitation doesn't preserve a division-of-labor institution (a "tragedy of imitation").** Makes exactly one change to S24a: imitation is BIDIRECTIONAL/abandonable — every agent each IMITATION_PERIOD copies the better-off observed neighbour's adopts_commitment_norm bit (adopter OR non-adopter) on the same generic alive/hunger/food score (SALT excluded; score-purity invariant); abandonment inside a binding S22f term is staged in next_norm_bit + applied at expiry before renewal (no mid-term break). Composes on S24a; digest tag 16 ON-only; goldens byte-identical off. Verdict NormDiesBack 5/5 {3,7,11,19,23}: the norm dies back COMPLETELY (final adopters=0 every seed; only flips are abandonment, adopt=0 abandon=7-10). MECHANISM (Codex-confirmed): on the generic welfare score the committed CULTIVATORS are not better off than the well-fed fluid BUYERS (buyers 37-48 alive, post_bought ~15k-32k — buyers eat plentifully by buying; cultivators bear the burden), so welfare-imitation flows AWAY from the productive role — nobody imitates into the committed role. S24a's institution only spread because sticky adoption RATCHETED it; remove the ratchet and generic-welfare selection dissolves it. NOT an artifact: the random null DOES adopt + sticky_reference forms cores (false→true path live); the 3 candidate artifact-bugs checked absent. INSIGHT: generic individual-welfare imitation does not preserve a division-of-labor institution when the producers who sustain it aren't individually better off than the buyers they feed. Together S24a (sticky→over-spread/drift) + S24b (abandonable→die-back) = generic-imitation institution selection is a KNIFE-EDGE; clean positive needs role-crediting/group-payoff imitation OR explicit hysteresis = S24c. rb-lite converged CLEAN in 3 rounds (fresh S24b reviewers file); Codex review-of-results PASS-WITH-CAVEATS. Workspace 98 suites, all goldens byte-identical (29 goldens_unchanged), abandonable_norm suite passes, fmt+clippy clean. |
| S24c | Group-payoff imitation (institution-selection arc, slice 3 — ARC-CLOSING) | **FINDING — group-welfare imitation ALSO dissolves the institution; closes the S24 local-welfare-imitation arc as a clean TRIAD of negatives.** Reuses S24b abandonable adoption but scores imitation on local GROUP welfare: an agent selects the best-off nearby group by GENERIC welfare aggregates (alive share / mean hunger-relief / mean food; SALT excluded; group score-purity forbids reading any member's commitment identity), then copies toward that group's ADOPTER-SHARE GRADIENT (adopt if the better-welfare group has materially more adopters, abandon if fewer — the welfare picks the group, the share only sets copy direction). Group membership keyed on each colonist's economic anchor (home_node, canonicalized ON-only, digest-safe). Composes on S24b; digest tag 17 ON-only; goldens byte-identical off. Verdict NormDiesBack 5/5 {3,7,11,19,23}: the mechanism genuinely fires (group_copy_events=10/seed, covariance_samples ~5000) and the group signal is present (positive_group_copy_advantages=10; welfare↔adopter covariance positive in 4/5 seeds, adverse in 1) — but every copy is an ABANDONMENT (adoptions=0, abandonments=10) because the best-welfare GROUP is BUYER-heavy (buyers 37-48 alive, post_bought 15k-32k), so the gradient selects AWAY from adoption and even the seeded adopters drop the norm. TWO rigor catches: (1) a spatial-degeneracy ARTIFACT — rounds 1-2 keyed groups on literal position; the non-hauling majority shares the exchange tile so every group collapsed to the whole population (zero group-copy events); reviewers caught it empirically; round-3 keyed on home_node → groups genuinely differ. (2) a VERDICT MISLABEL (Codex review-of-results, S23a/S24a pattern) — GroupSignalVacuous was routed whenever no ALIGNED adoption occurred, but the spec defines vacuous as "no signal observed", contradicted by positive_group_copy_advantages=10 + positive covariance; test-only classifier fix → NormDiesBack (a signal that fires and selects away is not "no signal"; a negative covariance is an adverse signal). Disclosed scope: the mechanism fires for anchored agents; a synthetic anchor for the tile-sharing majority was rejected (broke the null/unprofitable controls), so S24c tests group-payoff as far as this base's spatial structure allows. ARC CONCLUSION: local welfare-imitation — sticky (S24a) / individual-abandonable (S24b) / group (S24c) — cannot SELECT a division-of-labor institution, because its value is NON-LOCAL (realized through exchange from producers to buyers), so no local welfare observable makes the producer role look best. Future work explicitly new: market-mediated/global signals, contribution accounting, or group reproduction/selection. rb-lite converged CLEAN in 3 rounds (fresh S24c reviewers file, 2nd clean run running); Codex review-of-results PASS-WITH-CAVEATS. Workspace 99 suites / 1581 tests, all goldens byte-identical (30 goldens_unchanged), group_payoff_imitation 14/14, fmt+clippy clean. |
| DH.a | The closed circulation (the demand-horizon frontier's first slice) | **`ClosureStructureAbsent { first_window: 160, class: Miller }` ×5 seeds — both producer classes extinct before the first classified window; the closure question cannot be posed; reproduction, not demand, is the binding constraint. A1 `IgnitionShortfall` ×5 (dose 0, `extinct=6`, identical to durable); RoR REJECT (instrumentation) → repair (verdicts byte-stable) → ACCEPT (zero findings).** Regime = durable stack MINUS the endowed non-producing surround (consumers=0, legacy lineages removed; identity-tested); all-class gold+physical provenance (the liquidation-laundering false green killed at spec time); raw mutation-seam tape, two independent reducers, seed-3 byte-match recount; pure `classify_closure` over post-bootstrap windows (the [0,160) exclusion forced by proof); per-tick observation-inertness; existing 35-cell grid byte-identical vs a golden authenticated against the rebuilt archived base. 60 runs ~95s. | impl-68 (7 xhigh rounds); tag 34 |
| DH.b | The reproductive-burden robustness audit (the reproduction frontier's first slice) | **`CostlessOnlyReplacement` — the sampled wall persists down to one loaf, not only at four; DH.c gate NOT authorized.** 60 cells on the EXACT closed base: q∈{0,1,2,3,4,8} × saving arm {Off, Motive} × 5 seeds, (q=4, Off) config-byte-identical to `frontier_closed_circulation()`. New succession-survival oracle (W=36, M=5, start=36×ceil((last_founder_death+1)/36), founder death ticks 5–35, founders = the generation-time registry snapshot; nested streak sets C⊇S⊇F⊇E; real-seam `ToolInherited`/`InheritedToolRoleAdopted` events with Miller↔Mill / Baker↔Bake stage correspondence; birth funding by purchase identity + construction taint over the DH.a gold split, joins by identity only). Grid: q∈{3,4,8} `NoBirth` ×30 (the gate never clears once — three loaves as absolute as eight); q∈{1,2} `BirthsButLineageExtinct` / `MissingPrivateStreaks{Miller,Baker}` ×20 (6–14 births/run, no class holds even a private 5-window streak); q=0 has 702–720 births/run, rung 5 `FunctionalSuccessionFlowAbsent { classes: [Miller, Baker] }` on seed 7 and `FunctionalSuccessionFlowAbsent { classes: [Baker] }` on seeds 11/19/23, plus `CostlessReplacement` on seed 3 (continuity + causal succession + flow all reachable states of the base — the instrument is proven live). `motive_effect` empty BOTH directions at the RUNG level: the On arm emits its q-matched `Next` wants and q=1 births differ on seed 19 (13→12) and seed 23 (11→8), but no verdict rung changes; the suite prints every paired delta and asserts a committed 60-row verdict+birth golden. `nonmonotone` empty. The tested transition sits between q=0 and q=1: every tested positive provisioning transfer (q∈{1,2,3,4,8}) prevents sustained producer-lineage replacement. Hard guards all green (conservation, registry, zero immortal producers, zero intervention stock, two-stream birth completeness, purchase-credit seam). ~105s/60 cells; ordering on the (tick, seam-phase) pair disclosed (same-tick inherit→adopt→execute is real); acquisition-lot ledger activated under `closure_active()` so the canonical cell needs no config flag; DH.a inertness + ignition golden re-run unchanged with the telemetry compiled in. | impl-69 (5 xhigh rounds); NO digest tag (12 arms pairwise distinguished by canonical state) |
| DH.b-obs | The birth-gate-stock diagnostic (why the loaves never assemble) | **finding: the reproduction wall is INCOME, not atomicity — of 4,023 endowment-gate failures, 3,920 are `NeverReachedQ` (the household never assembles q free loaves; ~⅞ hold ZERO free bread), `SplitAtGate`=0 and `HouseholdDrainedBeforeGate`=0 on every cell; the only other mode is a small `MemberDrainedBeforeGate` tail (103 cases grid-wide, ~⅓ of them in the no-saving arm; a member reaches q then eats it, survival>saving). Deselects pooling; selects the income/supply side. Pure observation, DH.b grid byte-identical under it, SHA-pinned. RoR REJECT (test rigor)→repair (numbers byte-stable)→ACCEPT (zero findings).** | impl-70 (4 xhigh rounds); tag 35 (keyed on configured; ON=OFF+[35,1]) |
| C3R.f–h | Producer-lifespan sensitivity → the stale-price turn (§36) | **mechanism repair + redirect: lifespan is NOT the lever.** The sweep was redirected before build (a dual review ran it: flow stayed 0 across a 16× lifespan range); the real wall was a **stale `realized_price`** with no recency gate suppressing the *immortal* chain. The L2 fresh-input appraisal (`stale_input_price_fix`) makes the chain function. Cut 2 measured `EITHER_SUFFICES` with a **negative interaction** — L1 alone and L2 alone each sustain, **L1+L2 collapses**. |
| C3R.i | Post-death flour re-ignition census (§37) | **finding: `HolderWithoutAsk`** — the mortal wall is a **no-seller-ask deadlock, not stock-absence**. Flour is physically present; holders compute no reservation ask. The specced intervention (R2) was closed `INTERVENTION-INVALID` by the census before a line of it was written. |
| C3R.j | Decomposing the holder-ask absence (§38) | **finding: the wall is actor-independent** — a demand-side **money-satiation** refusal to price a costless surplus, not one unlucky holder. |
| C3R.k | The satiated-surplus ask — the arc's one tested lever (§39) | **`DOWNSTREAM_NULL`: the lever crosses the wall and re-ignition does not persist.** Causally delivers (116–293 flour ON vs 0 OFF) and is insufficient; exit attribution is test-backed (old-age death, **not** starvation, **not** de-adoption). |
| C3R.l | The composition twin — both levers together | **`GRID-INVALID` — an instrument defect in the pre-registration, not an economic result.** A validity leg read a counter from the injection driver, structurally zero in a Motive cell at config time. **Archived off master** at tag `archive/c3rl-grid-invalid`; its post-hoc `PARTIAL_LIFT` is **adopted nowhere**. |
| C3R.m | The bid-outcome diagnostic (§40) | **`RECORD-CORRECTION`, 5/5 seeds.** Splitting `no_bid_posted` with the engine's own bid rule showed it is **not a loss family**: 65–100% is `NoUnprovidedTarget` — the bidder's target was already provisioned, so no bid was warranted. A **validity defect of the instrument**, substrate-independent; forced the §40 correction. Destitution ≈0–5%; `ReservationConflict` exactly 0. |
| C3R.n | The loss-renormalized split, measured (§41) | **`MIXED_NO_MAJORITY`** + **`CORRECTION_ABSENT`**, 5 seeds. Closes the measurement §40 left open. On §40's own denominator (`N/no_bid_posted`) the already-provisioned mass **dominates here too** — 85.7–100% against §40's 65–100%. (A pre-merge review caught the first draft comparing `N/unfilled` against that band and reading the dominance as failing; different denominators.) **Destitution is zero on every seed** — §40 left it "unmeasured, not disproven" on this base; it is now measured. Mass sits in OfferScarcity/AllocationPriority with no majority — neither §8 candidate mechanism is supported. **Qualified by impl-81**: `NoGold` is returned before the provisioned check, so `N` is a lower bound. |
| RulesetV1 | The first named, versioned product-integration baseline | **product milestone (not a research result).** Freezes `frontier_capital()` + `stale_input_price_fix` as a self-contained snapshot with a version tag, a frozen-value pin, a provenance audit, and a chain-integration viability gate (passed 5/5; the fix-off control fails 4/5). Ships a register of ten knowingly-carried liabilities and **three release blockers**: mortality, emergent money, buyer income. |
