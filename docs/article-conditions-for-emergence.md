# Conditions for Emergent Money, the Limits of Emergent Occupation, and the Bootstrap Trap of the Mortal Economy

### A praxeologic agent-based study under a no-smuggling, conservation, and adversarial-review discipline

*Working paper distilled from the OIKOS experimental record (milestones S5–S24c, the S23c–e generational
property coda, the C1–C1S voluntary-labor arc, and the C3R keystone arc through its endgame). Companion to
the running report `report-emergence-and-its-limits.md`, which carries the per-milestone detail.*

---

## Abstract

We build an agent-based model (OIKOS) to ask whether the core phenomena of Austrian/Misesian economics —
the division of labor, capital, originary interest, entrepreneurial profit and loss, Malthusian
population dynamics, and money — can **emerge** from individual action under scarcity, rather than being
assumed. The model is grounded in strict physical conservation (a per-tick ledger asserted every tick)
and strict determinism (no live randomness; per-agent heterogeneity from a hashed seed), and every
milestone passed a deliberately adversarial pipeline: a written falsifiable spec, an independent
second-model review of the spec, an implement→review build loop, independent re-verification, and an
independent second-model review of the *landed* result. Two methodological guards did most of the work:
**byte-identical conformance digests** (a new, default-off feature must not move any prior result's
canonical state) and a **no-tuning discipline** (set principled parameters, *report* the outcome, sweep
rather than search for a passing value), which together make the **negative** findings trustworthy.

Three headline results. First, **money emergence decomposes into separable necessary conditions**: a token
became Mengerian money only when it had (1) real direct-use demand as a non-circular eligibility floor,
(2) leadership in *medium* (re-trade) saleability rather than in consumption, (3) a tradeable pre-money
supply to circulate against, and (4) an exchange institution permitting monetary round-tripping. Each
condition was isolated by a matched failure; no single one sufficed. Second, and symmetrically, **a
durable division of labor does *not* self-form** from a fluid participation base under any **incentive or
capital** lever: hunger pressure, accumulated skill, a realized profit stay-incentive, sunk *earned* owned
capital, and even *endowed + inherited* capital given up front each demonstrably *bites* yet **none**
produces a persistent occupational class — because every one leaves the hunger/profit **exit** intact, and
that exit rotates agents out regardless of who owns the means. The boundary it names is an institution that
overrides the **exit** itself; a sixth lever supplies exactly that — a **voluntary fixed-term cultivation
commitment** (opt in under one's own realized return, bound for a term, re-decide at expiry) — and it is the
arc's **turn**: for the first time the model forms a persistent, renewing, *minority* committed cultivator
core with a working **two-tier** division of labor (a stable committed core plus a surviving fluid buyer
side), genuinely voluntary rather than a re-imposed pin. By the predeclared aggregate-churn criterion this
still classifies as no-stickiness — the colony-wide churn does not fall, *because* the fluid tier keeps
churning around the stable core — so the honest statement is that an exit-overriding institution stabilizes
an occupational **core**, not the whole colony. A third strand tests the obvious counter-hypothesis — that
the canonical real-world exit cost is **private property in land**, not a contract — and finds it does
**not** rescue occupation: a *use-it-or-lose-it* tenure rule makes the exit cost itself churn (entry thrashes
at roughly ten times the commons baseline), and a post-money *alienable land market* with a genuinely
endogenous, rent-tracking price goes **thin** over the owner-dominance that private tenure produces, never
forming an owner-cultivator class; what stabilized an occupation here was contract, not property — the
design of the exit-cost institution decides the outcome. Third, the study's keystone: **making the
production chain's capital-owning producers mortal collapses the economy into a bootstrap trap that no
tested individual behavior or finite intervention escapes.** Five slices remove one wall at a time —
capital inheritance restores the chain's *structure* but the subsidy that supplies heirs floods the market
and caps its *flow*; retire the subsidy and everyone eats but no one saves the four-loaf stock a birth
requires; supply the saving behavior and it works, into a market it almost never wins (an instrumented
diagnosis: three correlated economic bottlenecks at roughly a third each, with deterministic-queue
artifacts at two to seven percent — the trap survives its own disconfirmation test) *(**RETRACTED as stated** — report §40: the `no-bid` third is not a loss family)*; intervene with
one-time stock or a withdrawn subsidy, under a launder-proof provenance regime and a preregistered
hysteresis bar, and the interventions' preconditions fail before persistence can be measured — the
producers' founders are dead before the aid arrives, and **external demand dies before any measurement
window opens, on either tested regime**. The trap's exit thereby appeared to stand behind the study's
oldest unsolved wall: no class in the mortal economy earns recurring income, so every demand base is a
depleting stock. A sixth slice then attacked that wall directly with a **candidate
closed circulation** built by subtraction (the durable regime minus every endowed, non-producing class) —
a regime in which every remaining class *could* earn and spend from its own production, with an
adversarially-instrumented provenance ledger preregistered to classify whether it actually did. The
classification never got that far: **both producer classes were extinct before the first classified
measurement window opened**, on every seed — the same structural failure the uncorrected regime shows,
though the unpaired design licenses no causal comparison. The demand horizon could not even be posed as
the binding wall. **Reproduction is the wall that binds first**: across every slice, the only structurally
persistent producer regime observed was C3R.b's — subsidized, and flow-capped by that very subsidy —
and succession that is both unsubsidized and flow-viable has never been observed. A seventh slice
put that wall to a robustness test — sweeping the birth-provisioning burden from the canonical four
loaves down to one and up to eight, on the exact closed base, against a matched saving-motive control —
and the wall is not the number four: no birth occurs at the tested burdens of three, four, or eight
loaves, a single loaf already lets children arrive into households that cannot hold a lineage through
even one multi-generation window, and only literal costlessness restores mechanical replacement (and even then
staffed production fails on four of five seeds). An individual saving motive changed no cell's
classification (it engaged and slightly *reduced* births in two one-loaf cells, but improved none).
The reproduction wall is robust across the sampled lattice and sharper than any single configured
constant. We report all of these as **model findings, not theorems**, and disclose the
configured scaffolds that remain.

---

## 1. Introduction

Mengerian theory holds that a medium of exchange arises spontaneously because some commodity is more
*saleable* than others, letting agents trade indirectly when no direct double coincidence of wants
exists. Austrian theory more broadly treats the division of labor, capital, and interest as emergent
features of purposeful action under scarcity. OIKOS is a testbed for taking those claims literally: can
each phenomenon arise from agents pursuing their own ends, with **no smuggling** — no configured
preference that assumes the conclusion (no "agents want money" before money exists; no "agents prefer
bread" so the production chain has a reason to run)?

The contribution is twofold. Substantively, we offer a **condition decomposition**: rather than a single
"money emerged" event, a sequence of matched successes and failures isolates *which* conditions money
emergence requires, and a parallel sequence isolates *which* the emergence of a stable occupation does
**not** get for free. Methodologically, we offer a discipline for making such claims credible in an ABM
— conservation, determinism, byte-identical regression digests, adversarial second-model review at both
the design and result stages, and the treatment of precisely-bounded negative findings as first-class
results.

---

## 2. Model and method

**The economy.** Goods are gathered from depleting/regenerating resource nodes or transformed by labor
through recipes. Physical conservation is enforced by a per-tick identity asserted on every good every
tick:

```
after = before + regen + endowment + produced − consumed_as_input − consumed − promoted − spoiled
```

so nothing is created or destroyed except through a named, accounted channel. The simulation is strictly
deterministic — no live RNG in the loop; per-agent heterogeneity comes from a hashed seed — so each run
is a fixed, reproducible trajectory pinned by a digest of canonical state.

**The pipeline.** Each milestone went through: (1) read-only research mapping the relevant machinery to
grounded `file:line` facts; (2) a written spec stating purpose, an honest *falsifiable bar*, the slices,
the acceptance tests, and the named principled-failure modes; (3) an independent second-model
**spec review** (Codex) iterated to readiness; (4) a build (typically a two-implementer / multi-reviewer
loop) against the spec until the review panel is clean; (5) independent re-verification of the suite,
the digests, and the load-bearing assertions; (6) an independent second-model **result review** of the
*landed* artifact — is the finding genuine, was anything tuned to pass, is the claim honestly scoped;
(7) merge and record. The pipeline was not uniformly clean — reviewer panels often degraded, and runs
occasionally died on transient API failure or external interference and were relaunched — and a few
milestones were gated by the orchestrator's independent verification plus the result review rather than a
full clean panel. The invariant was the second-model spec- and result-review on *every* milestone.

**Two decisive guards.** (a) **Byte-identical digests**: every new capability is added behind a
default-off flag and canonicalized "on-only," so the prior milestones' digests must remain identical
when the flag is off; this caught accidental coupling immediately and underwrites every "all goldens
byte-identical" claim. (b) **No tuning**: parameters are set on principle, the outcome is *reported*, and
where a value could be load-bearing it is *swept*, not searched — so a negative result cannot be a
failure to find a passing setting, and a positive result cannot be an artifact of one.

---

## 3. Foundational mechanisms

Before money, the production, capital, demographic, and survival mechanisms were each shown to
self-organize (most demonstrated with money present — they are non-money-rule colony mechanisms; the
*emergence of money itself* is §4, and whether a *division of labor self-forms from a fluid base* — as
opposed to a chain running on assigned roles — is §6). The roles here are designated or emergent-by-tool;
the self-formation of an occupational class is the separate, negatively-answered question of §6:

- **Specialized chain & provisioning (S5–S6).** A specialized grain→flour→bread production chain *runs
  and sustains at population scale* among gatherers, millers, and bakers trading through an exchange,
  under designated or already-emergent roles. (Whether a *division of labor self-forms* from a fluid
  base — rather than running on assigned roles — is the separate question of §6, which answers it
  negatively.)
- **Producible capital (S7).** Tools are produced from wood + labor over time via a project lifecycle —
  capital is a roundabout, time-consuming investment, not a fixed endowment.
- **Originary interest (S10).** Per-agent time preference makes the capital decision an ordinal
  intertemporal choice — interest as a feature of valuation, not a configured rate.
- **Entrepreneurial profit/loss (S11).** Fallible, biased per-agent price forecasts drive production;
  a real shock perturbs the economy and loss *selects* through capital — error made falsifiable.
- **Spatial households (S13).** The reproducing lineage is unified with the spatial world so the
  population that *grows* can *work the land*.
- **Forage carrying capacity — the Malthusian preventive check (S14).** Foraging is a capped commons
  (per-capita yield falls with crowding); population grows while fed and *plateaus* when scarcity
  raises hunger past the birth ceiling and births stall — an endogenous carrying capacity, no deaths
  required.
- **Agricultural intensification — Boserup (S15).** Under forage scarcity the unfed surplus *cultivates*
  bread (a more roundabout, more laborious tap on the abundant grain resource), *raising* carrying
  capacity. Cultivation is adopted *only* under pressure — the authentic driver is population pressure,
  not a seeded preference for bread.
- **Mortality — the Malthusian positive check (S17).** Re-enabling starvation on the plateaued colony
  at principled thresholds yields a genuine oscillating carrying-capacity *band* (births and deaths both
  phase-track hunger, no drift, no extinction). The insight: the preventive check binds on *potential*
  births while the positive check binds on *already-living* marginal mouths — both operate at once, on
  two different populations.

---

## 4. Money emergence: a decomposition into necessary conditions

Money was the hardest thread, and the arc became a progressive isolation of *exactly what emergence
requires*. We tried to make a neutral token (SALT) emerge from real exchange.

- **Emergence under a scaffold (S8/S9).** SALT promotes to money without a circular "medium want": it
  has a real, heterogeneous direct *use* (the regression-theorem anchor) and must clear a genuine
  *indirect-acceptance breadth* gate. This passed — **within a provisioned ecology**.
- **The first deep finding: a minted-supply scaffold (S12).** Retiring the colony's food *mints*
  (hearths producing bread with no labor) showed the S9 emergence was not provision-autarkic: the minted
  hearth was the load-bearing *supply* — the counterparty the SALT-holders circulated *against*.
  Removing it removed the bread *seller*, and the one-offer barter book turned "no seller" into a
  circulation choke. Strong-bar emergence is genuine in a *provisioned* bread economy, not yet in a
  fully *produced* one.
- **Produced supply alone yields direct trade, not a medium (S16).** On a genuinely produced economy,
  letting produced bread trade for SALT formed and scaled a market (100% produced bread, by a provenance
  ledger) — **yet SALT never promoted**: the bread-for-SALT trades were *direct* final-good purchases
  (acquiring bread to eat), giving the token no *indirect* re-trade breadth. Produced supply alone gives
  direct food trade, not a monetized medium. (This is not "food is the money.")
- **Perfect coincidence: the necessity beats the token (S18).** Add a second good (WOOD) and a real
  bread⇄WOOD division of labor, and the economy has a *perfect* double coincidence — it clears by direct
  barter, and the abundant universal necessity dominates the (legacy total-acceptance) saleability race.
  A medium is only needed to bridge *absent* double coincidence (Menger/Jevons).
- **The token leads, but clearing deadlocks (S19).** A 3-good cycle with *no* pairwise double
  coincidence makes the cycle goods bad direct media, so the neutral token finally **wins the
  saleability-leader race** — yet still does not promote: a **one-live-offer-per-agent** book left every
  agent posting "give output → SALT" while missing the complementary "give SALT → input," so no indirect
  SALT trade cleared. The remaining barrier was isolated all the way down to the **clearing institution**.
- **The resolution: a two-lane order book (S20).** Enriching the *exchange institution* (not the money
  rule) so each agent can hold **both** a bid (`give SALT → input`) and an ask (`give output → SALT`) at
  once lets the seeded SALT round-trip the ring by ordinary **pairwise** matching. **SALT promoted** — it
  led, then cleared the *unchanged* strong-bar gate; the medium genuinely round-trips. Authenticity held:
  the matcher stayed strictly pairwise (no central clearing-house that would settle the triangle
  *without* money), the barter/clearing code was byte-for-byte unchanged, and controls proved money
  load-bearing (flag off → the S19 deadlock returns; no SALT seed → nothing clears).

**The four conditions.** A token became money only with: **(1)** real direct-use demand (a non-circular
eligibility floor); **(2)** *medium*-saleability leadership — most accepted in re-trade, not in
consumption; **(3)** a tradeable pre-money surplus to circulate against; **(4)** an exchange institution
permitting monetary round-tripping. The failures were diagnostic: necessities dominate *consumption*
metrics (S18), produced supply alone yields *direct* trade (S16), imperfect coincidence lets the token
*lead* but one-offer clearing *deadlocks* (S19), and retiring the minted food *seller* removes the
counterparty the medium circulates against (S12). Under open survival that same retirement *collapses*
the pre-money market to zero trades (S21d) until endogenous production refills it (S21e/f). **Honest caveat:** condition (4) is partly a genuine economic
insight (a market needs an institution expressive enough for monetary round-tripping) and partly the
repair of a *self-imposed* constraint (our one-offer book artificially forbade holding a bid and an ask
at once); the defensible statement is institutional — *money required both a saleability leader and an
exchange institution capable of monetary round-tripping* — not "money needs a two-lane order book."

---

## 5. The open-colony capstone: supply, mortality, and a band-qualified result

S20's money lives in a closed *exchange cycle* with off-market survival. The capstone embedded it in an
*open* colony, removing those abstractions: the first slices make survival **market-financed** (agents
buy food), and the later mortality-on coexistence result then requires a *disclosed emergency
subsistence bridge* (S21h below), not pure market survival:

- **Two-layer saleability (S21a/b).** A first slice found the original "saleability = total acceptance
  share" metric conflates *consumption* with *medium* use — which is why the universal necessity won
  S18. Splitting it into a **direct-use eligibility floor** (the non-circular regression anchor) and
  **medium-saleability leadership** (observed re-trade breadth) lets the durable medium promote over the
  necessity **in a controlled scenario**. In the open colony this fixed the *metric*, not the *supply*
  gate — promotion there still waited on the supply result below.
- **The supply question, closed (S21c–f).** Retiring the food scaffold under open survival first
  *collapsed* the pre-money market to zero trades (S21d) — confirming supply *generation*, not the money
  machinery, was the gate. A one-time **seeded** tradeable surplus was then shown *sufficient* (S21e),
  and finally **endogenous pre-money production-for-barter** (lineage households cultivate `SelfProduced`
  bread and barter the surplus, no seed and no mint) monetized SALT (S21f) — money bootstrapping from
  genuine pre-money labor.
- **Mortality: a cold-start finding (S21g).** Turning the positive check on over the open-market money
  colony *culls* the non-cultivating demand side (the SALT-rich buyers + specialist woodcutters) in a
  one-off cold-start cull before the market can form: money **or** mortality, not both — the pre-money
  bootstrap needs the demand side to survive a long hungry foodless wait, and mortality kills that
  patience.
- **Resolution: a demand-side survival floor (S21h).** A produced, no-grain-input, self-consumed
  own-labor emergency floor (a *configured subsistence institution*, immediately eaten, no offerable
  remainder) keeps the demand side **alive and still hungry**, so SALT promotes on the lineage's
  `SelfProduced` bread and **money and mortality coexist** — after a one-off cull (a partial bridged
  band, durable to 10k ticks). A one-time *seeded* cushion does **not** thread it (the knife-edge
  finding): a static stock either culls (too small) or sates demand out of the market (too large); only
  a recurring near-critical *produced* floor sits in the window.
- **Robustness: the capstone is MIXED (S21i).** A test-additive sweep classifies the coexistence across
  12 seeds and parameter bands with the same provenance/demand machinery. The headline regimes are
  seed-robust, but the result is **band-qualified**: robust on grain flow, hard-bounded on the emergency
  threshold, but **load-bearing on WOOD scarcity** (the lineage must sit at the WOOD floor — one notch
  of relief collapses the bread→SALT medium lane) and on **SALT-anchor density** (a non-monotonic hole).
  Money+mortality coexistence is real and seed-robust but an *existence proof within a disclosed
  envelope*, not a broad result.

The honest frame for the whole money arc is therefore **condition decomposition** — which conditions are
necessary, and how wide each one's window is — not a claim of spontaneous open-colony order.

---

## 6. The division of labor: five exit-preserving negatives, then an exit-overriding turn

S21's open colony still *pins* the food-producing class: a pre-identified cultivator lineage supplies the
bread while non-lineage buyers and woodcutters never cultivate. The role-topology arc relaxes that
privilege and asks whether a stable division of labor *self-forms*. The first five levers are a clean
negative — each leaves the hunger/profit **exit** intact, and each fails; the sixth overrides the exit and
**turns** the result. Every lever was shown to genuinely **bite** (a mandatory non-vacuity test).
Stickiness was measured the same way throughout — a material drop in
enter/exit churn versus a matched-seed baseline, *and* a persistent **membership** cohort (the same
agents — or, for the inheritance step, the same lineages — staying in the role).

- **Hunger discovers the role, but only fluidly (S22a).** Relaxing cultivation eligibility from "lineage
  member" to "any spatial colonist under sustained hunger pressure" keeps money and mortality alive — but
  the result is **fluid, rotating participation**, not a class: only ~5% cultivate at any instant yet
  *every* non-lineage agent rotates through (high churn). "Everyone occasionally self-provisions under
  hunger, then returns to buying." The lineage *privilege* dissolves; a sticky occupation does not appear.
- **Accumulated skill does not change the exit (S22b).** A per-agent cultivation skill that raises grain
  haul (conservation-safe; a faster draw on the conserved node) *bites* — a maxed cultivator out-hauls a
  novice 2× — yet produces **no stickiness**: the exit is hunger-gated, so agents leave as soon as hunger
  eases regardless of skill; churn is unchanged. Even with skill driven to its cap (≈40% grain share)
  there is no cohort. Productivity-while-in does not make an agent decide to *stay*.
- **A realized profit stay-incentive retains only marginally (S22c).** Letting a cultivator *stay* past
  the hunger exit when its realized post-money cultivation-sale return clears its outside option (a
  non-circular, realized-proceeds signal, inert before money) *bites*: a genuine counterfactual exit-flip
  fires and the signal discriminates across agents. Yet churn barely moves and no cohort forms — a stay
  *incentive* is not enough.
- **Even sunk, owned, durable capital does not produce a class (S22d).** A buildable, durable,
  agent-owned, role-specific cultivation tool (a sunk WOOD cost; raises *only its owner's* haul *only
  while cultivating* — asset-specific; flowing through the unmodified S22c stay-decision, no fiat flag)
  *bites hardest of all* (on 4 of 5 seeds; one seed inert, with no tool formed): owners durably
  out-produce and take up to **71%** of harvested grain. Yet occupation still does not form: owner-share
  stays a tiny minority and no four-owner cohort appears — and a parameter sweep *probes the obvious
  WOOD-cost confound and finds it does not explain the result* (cheap tools and large boosts still
  produce no cohort; pushing the boost higher drives the buyer side toward *monopolization*, not a
  healthy split).
  The boundary is a **chicken-and-egg**: the lock-in asset can only be *earned by already sustaining* the
  fluid role, so a rare one or two agents capitalize and dominate rather than a class forming.
- **Even endowed, inherited capital does not produce a class (S22e).** The chicken-and-egg suggests the
  escape: give the lock-in *up front* and let it pass *down a lineage*. A minority of lineage households is
  **endowed** with a plow at generation, and plows **inherit** to the household heir (a switch the
  falsifying control flips to force them to the commons instead). The lever bites *massively* — **641–681
  real plow→living-heir inheritance transfers per run**, heirs cultivate, owners out-produce ~3× — yet
  occupation *still* does not form: cultivation settles ~4%, churn stays ~1× baseline, and **no
  owner-lineage cohort appears (0/8)**. It is not an unreachable bar: across the full endowment sweep
  (owner-lineage share 0.12→1.00) the cohort is **flat 0/8**, and even at *universal* ownership — where
  owners do most of the cultivating — no lineage persists in the role; they rotate. The decisive reading:
  removing the acquisition chicken-and-egg changes nothing, because the binding constraint is the
  hunger/profit **exit**, which rotates owners out *regardless of who owns the means*. (Honest scope: a
  dynastic/institutional-sufficiency test bounded to this endowed/inherited plow institution in this
  configured colony — not a universal claim about capital or inheritance.)
- **An exit-overriding voluntary institution turns it — a stable occupational core forms (S22f).** The five
  negatives all left the exit intact, so the sixth lever changes the exit itself: a **voluntary fixed-term
  cultivation commitment**. Post-money, an eligible agent whose *own* realized cultivation-return signal
  clears its outside option may **choose** to commit for a fixed term; while committed the hunger/profit
  exit cannot turn cultivation off; at expiry it re-decides from fresh returns (a renewal only if the signal
  still clears). For the **first time in the arc** a persistent occupational cohort forms: 159–450 agents
  *voluntarily* commit per run (each traceable to its own cleared signal) while ~1800–2100 eligible
  below-floor agents *decline*; 14–30 committed ids cultivate ≥½ the final window, every one renewed from a
  fresh signal, a bounded **minority** (commit-share 0.07–0.20); the committed core takes 0.85–0.95 of grain
  while a **fluid non-committed buyer majority survives and materially buys** — a working **two-tier**
  division of labor. It is genuinely *not* a re-pin: a `fiat_pin` control (forced commitment) classifies
  separately, an unprofitable offer gets zero uptake, and a one-tick term forms no persistence. **The one
  thing that does not happen:** colony-wide per-agent churn does *not* fall (the predeclared success bar), so
  the formal classification stays *no-stickiness* — but it fails *because* the model now has a stable core
  plus a still-churning fluid tier, which the aggregate metric (built for the all-fluid regimes above)
  cannot register. (Composition note: commitment *plus* capital tips into monopolization — the core takes
  all grain and the lineage goes extinct — reported as a separate cull finding, not the no-capital headline.)

**The pattern.** Five levers that leave the **exit** intact — hunger, accumulated skill, a realized profit
incentive, sunk *earned* owned capital, and *endowed + inherited* capital — each *bite* but **none**
converts fluid participation into a division of labor; the binding constraint is the hunger/profit **exit**,
which rotates agents out regardless of incentive or ownership. The sixth lever **overrides the exit** by
voluntary contract, and it is the arc's **turn**: a persistent, renewing, minority committed cultivator
**core** and a two-tier market finally form — the first stable occupation in the arc — though *colony-wide*
churn stays high because the fluid tier persists around the core. Honestly stated: occupation in this model
needs an institution that changes the **exit**, and even then it stabilizes a **core**, not the whole
colony. That is a sequence of five falsified sufficiency claims followed by a sixth that succeeds at
core-formation but not colony-wide stabilization — a decomposition, not a single yes/no.

---

## 7. Private property in land does not rescue occupation

S22f stabilized an occupational core by making the *exit* costly through a voluntary contract. That raises
the obvious counter-hypothesis: the canonical real-world exit cost is not a contract but **private property
in land** — scarce, excludable, owned, costly to re-acquire once given up. The whole division-of-labor arc
above ran on a world where the means of production is a *commons* (a resource node has no owner; a lapsed
cultivator re-enters for free). The S23 arc switches on the missing precondition and asks whether private
land is the exit cost that produces a class. Two institutional designs were tested, and both fail — in
opposite ways.

**Forfeiture (S23a) *thrashes*.** When grain plots are excludable, heterogeneous (good-near, poor-far),
claimed by homesteading labor, harvested owner-only, **lost if left idle**, and inherited — with a *spatial*
re-entry penalty (abandon your good central plot and a nearer agent takes it; you can only re-homestead far,
poor land) — occupation does not stabilize; it churns *harder*. Plots are claimed, lost-on-idle, and
reclaimed by another in rapid succession, so per-cultivator churn runs about **ten times** the commons
baseline, owners take 75–80% of grain, and no stable cohort forms. (A first run returned a clean *hard
barrier* to entry; review caught it as a capacity artifact — far fewer plots than agents, with total land
never swept — and a population-scaled land axis made the barrier vanish, leaving the thrash as the real
finding.) Making the exit costly is necessary but not sufficient: an *involuntary forfeiture* rule makes the
cost itself churn.

**An alienable market (S23b) goes *thin*.** The gentler, more authentic institution is illiquid land priced
*after* money exists. Post-promotion, plots become assets bought and sold for SALT at an **endogenous**
price — capitalized from each plot's realized yield (good plots trade ~86 SALT against marginal plots' ~1),
never a hardcoded constant — with a carrying cost, sale-or-foreclosure instead of forfeiture, and a budget
hysteresis (a lapsed farmer who sold its land and spent the proceeds is priced out of re-buying). The price
machinery works and conserves, but the market is **too thin to be load-bearing**: only a handful of title
trades clear, churn does not fall, and no owner-cultivator cohort forms. The honest caveat sharpens the
result: the no-market baseline on this base is *already* owner-dominant and buyer-thin — because S23a's
private tenure has *already collapsed the buyer side* — so the market is being asked to rescue a regime that
private property has already hollowed out, and it cannot.

**The pattern.** Across both designs, **private property in land does not rescue occupational formation, and
it collapses the buyer economy that a functioning division of labor needs** — forfeiture by thrashing entry,
the market by going thin over the owner-dominance that private tenure produces. This is the same lesson as
the division-of-labor arc, seen from the property side: *the design of the exit-cost institution decides the
outcome.* A voluntary contract (S22f) made leaving costly in a way that bound without churning, and a
two-tier market survived; the two property institutions made leaving costly in ways that either churn
(forfeiture) or hollow out the demand side (market). What stabilized an occupation here was contract, not
property.

**A generational revisit (S23c, S23d).** Both property tests share a silent limitation: the agents who *own*
land and the agents who *die and reproduce* are different populations, so the canonical intergenerational
mechanism — **inheritance** — never engages. S23c supplies it: a secure (never-forfeited) heritable title with a
full universal-heir engine and a partible fractional-share regime, all conservation-checked and probe-verified.
On the shipped base it is **vacuous** — the persistent owners are an immortal cultivator roster, the mortal
lineage households rarely hold a plot at death, so land is never bequeathed (zero inheritance events). S23d then
does the one thing that unblocks it: a base-building step that makes the mortal, reproducing lineage households
*themselves* the persistent cultivator-owners (guarded by an owner-identity invariant that an owner be a lineage
reproductive actor, not merely something with a finite lifespan). This **works** — owners die of old age and
inheritance fires endogenously, twenty-plus times per run with real heir transfers — and yet the composed colony
is **not viable**: with an unlimited own-labor survival floor every agent feeds itself, so the owners' grain is
never bought, and the producer/buyer money economy never forms. Money promotes, but there is no sustained
exchange behind it. The result is two honest nulls that tighten rather than cross the boundary: the inheritance
engine is correct but the old base cannot exercise it, and the fixed base exercises it but is *subsistence-bound*.
It restates the project's oldest lesson from the property side — a division of labor needs self-provision to be
*worse* than exchange. The disciplined next step — a scarcity of the outside option that forces exchange on its
own terms, not a floor tuned downward — was then *tried* (S23e): the unlimited floor was replaced by a finite,
regenerating rival commons, its scarcity pinned to a **measured** baseline and **swept** across abundant,
marginal, and scarce rather than searched for a passing value. It did **not** rescue the base. At no scarcity
level did a producer/buyer market form — abundant reproduced the subsidy-bound null, extreme scarcity merely
collapsed the money bootstrap, and at the informative middle the owners *produced and sold* a surplus while the
hungry non-owner buyers still bought nothing. A result review confirmed with code evidence that this is neither a
wiring artifact nor the short-lifespan wall (the owners have surplus; the buy path is real but untaken). The true
constraint is a **demand-side income loop**: the non-owner buyers have no sustained purchasing power — a one-time
money endowment that depletes, with no wage, rent, or payment stream to renew it — so when the commons runs short
they cannot buy the owners' bread and simply go hungry. The generational strand has thus walked its constraint
down to a single joint: inheritance is inert on disjoint populations (S23c), the fixed base is subsidy-bound
(S23d), and scarcity does not rescue it (S23e). The honest next lever is therefore neither property nor scarcity
but a mechanism that lets the demand side *earn* (§10). None of the three milestones is merged; the tenure study
stays deferred until buyers can pay.

---

## 8. From contracts to generations: the voluntary-labor close and the imitation triad

Two arcs completed after the property strand, and each ended on a precisely-named boundary.

**The demand-side constraint, isolated.** S23c's secure
heritable-title engine works but is vacuous on a base where owners are immortal and reproducers are landless;
S23d fixed that (mortal reproducing owners, inheritance fires endogenously) but the base was subsistence-bound
under an unlimited own-labor floor; and S23e then *tried* the disciplined repair — a finite, regenerating rival
commons whose scarcity was pinned to a measured baseline and swept, not searched — and it did **not** rescue the
base at any scarcity level. A result review with code evidence ruled out both a wiring confound and the
short-lifespan wall: the owners produce and sell a surplus, and the buy path is real but untaken. The isolated
constraint is that the non-owner demand side has **no sustained purchasing power** — a one-time money endowment
that depletes, with no wage, rent, or payment stream — so scarcity merely starves buyers rather than sending
them to the market. The next lever is therefore a **buyer-income / money-circulation mechanism**: a labor
market, or a wage/rent/payment loop that gives non-owners recurring earnings, so a hungry buyer can actually
*pay* an owner for bread. Only once the demand side can earn does re-running the S23c generational tenure study
become meaningful; until then it stays deferred, and the three milestones (S23c/d/e) remain branch-preserved
nulls. That lever has since been *built* — **C1, the keystone of a civilization-core arc** (a full C1–C10
praxeology-consistent roadmap): a voluntary wage market on the S23e marginal base, an owner hiring a hungry
non-owner for a money wage paid *now* from the owner's own prior bread-sale earnings, with an ordinal worker ask
and an own-money employer appraisal (no smuggled credit) imputed from the low realized bread price the poor buyers
actually pay. It produced a *third, sharper* null — **`WageMarketVacuous`**: across all seeds and the whole
scarcity sweep, no voluntary wage contract clears *at all*, because the owner's willingness-to-pay sits below the
worker's reservation ask. The machinery is proven functional (a fiat-wage control forces eight hires), so the null
is economic, not a wiring artifact: voluntary bilateral wage contracting cannot **self-start** the circular flow —
the bid–ask gap will not close while owners cannot sell for enough because buyers cannot earn because there are no
wages. This is neither the hoped-for `CircularFlowForms` nor even the anticipated `WageInertDemandStillDead` (wages
clear but demand stays dead); the wage market never opens. The scoping matters: C1 ruled out exactly *one*
voluntary institution — post-money **money-wage** contracts — on a base with no accumulated savings, which is what
the Austrian wages-fund doctrine predicts (a wage is an advance of present goods out of *prior saving*; no fund,
no money-wage market). Read correctly, the null *confirms* the sequencing that capital accumulation precedes wage
labor; it does not indict voluntary exchange. The levers it points to, untested and first in line, are voluntary:
**in-kind (natural) wages** (the measured gap is a *money* gap — a hungry worker paid in bread has essentially no
reservation ask), **share contracts / tenancy** (no wage advance needed — historically the institution of
thin-capital economies), and the **accumulation horizon** (can a wages-fund form endogenously?). A state that
hires and spends first, or a credit advance against future output, remain interesting *interventionist
comparisons* — in the game, the state is an optional intervention the player can try, never a requirement — but
not the implied fix. C1 is preserved as a branch-only null, not merged. The first of those voluntary levers has
since been *built* — **C1R, the output-share tenancy** — and it produced the strand's first partial positive:
**the no-advance contract clears voluntarily** (31–54 contracts per seed, real bread moving at exact split
ratios, the same-seed money-wage cell printing its null beside it — the advance/money-gap reading demonstrated,
not argued; zero uptake under an abundant commons, so contracting is a genuine scarcity phenomenon). But it
clears only as **transient scarcity relief**: no voluntary contract is ever renewed, because the contract feeds
the worker *out of the hungry eligibility pool* by term end, and share bread substitutes one-for-one for commons
draws — consumption is re-sourced, not raised, so no survival lift forms (`ShareClearsButNoLift`, honest and
traced to economics rather than wiring). The follow-ons it names: a forward-provisioning persistence probe
(renewal chosen *before* hunger returns), and in-kind wages from the **owner bread fund the share contracts have
now created** — the wages-fund whose absence made the money-wage market vacuous. The persistence probe has since
been built — **P1.5, forward provisioning**: the worker's outside-option question extended from *this tick* to a
**term-horizon pure forecast of its own deterministic need** (the engine's need law is closed-form, so the
forecast is derived from digested state, never configured — no new want, no history, no self-justifying income).
Its telemetry first *measured* the C1R null (fed-out is ~100% of renewal fates) and *corrected* part of its story
(substitution is ~3–37%, not 1:1 — the missing lift was income magnitude, not crowd-out). Its headline answers
"was it myopia?" with **no — and removing the myopia still does not create tenure**: the fed-out fate *survives*
the forward gate, because one term's share income rationally covers the next term's forecast need. What forms
instead is a **standing rotational labor market** — near-universal participation, 4–10× contract volume, ~10×
worker income, doubled consumption, a real survival lift (+8 colonists) in pockets, and exactly one
threshold-marginal `StandingTenancyLifts` cell at the pre-declared bars — plus a second named wall: **tenure is
mortality-bounded** (most contracts end at an owner's death, not at a renewal decision; term=24: 1,172 contracts,
55 live-live expiries). Provisioning for the future, handed to the worker as a derived faculty, *reshaped* the
institution rather than perpetuating its pairings — rotational labor, not tenure. Contiguous tenancy now has two
named preconditions this base lacks: a reason to prefer the *same* counterparty, and **succession across owner
death** — the heir assuming the live contract, the next probe the traces name alongside C1N in-kind wages. That
wage probe has since been built — **C1N, in-kind (bread) wages**: the fixed-advance twin of the share contract,
where the owner advances a bread wage *up front* out of its own realized cultivation surplus and takes the whole
product. Its result completes the wage/share strand's central claim: on the same base and seed where the **money**
wage clears zero, the **in-kind** advance clears real contracts (3–47 hires a seed), because the in-kind fund
exists and the money fund does not — the wages-fund doctrine (a wage is an advance of prior saving) confirmed a
third time, now in its sharpest form, with the binding margin the *size of the fund* exactly as the doctrine
predicts (the dominant decline is the owner lacking enough saved bread to advance). Its persistence is
scarcity-dependent: at the scarce commons it sustains and *raises survival* (the first advance-based labor to lift
the survival needle), at the marginal commons it clears then fades, at the abundant commons it never forms. So the
honest close on voluntary labor is layered rather than flat: **the exchange itself clears** — money-wage nulls
were a *fund* gap, not a labor-exchange gap, and both the share and the fixed-wage form prove it — but **continuity
does not**, for the same reason across all three probes (the fund exhausts, the mortal counterparties die), which
is why the arc turns next to succession across death, not to another contract form. That final probe has since
been built — **C1S, tenure succession**: on a mortal owner's death the heir who inherits the plot assumes the
owner side of the live contract, if heir and worker both re-consent — and it is the arc's *closing* result. The
mechanism works: contracts genuinely survive their owner's death into the heir's ownership (dozens a run), heirs
sometimes decline to keep working the plot themselves and workers sometimes decline to continue, both as free
choices. But **standing tenure still does not form** — not a single succeeded relationship persists into the final
window on any seed — because the renewal ledger shows the worker is fed out of the pool at *every* term boundary,
exactly as before. Removing the mortality bound changed the cause of dissolution but not the outcome: the
owner-death seam was never the binding constraint; the worker's satiation exit is. This closes the strand as a
clean sequence of eliminations. The occupation levers (S22) each failed because they left the hunger/profit *exit*
intact; the contract probes then ruled out, one at a time, the candidate fixes for the exit itself — the output
share (fed out), the term-horizon forecast (myopia is not it — the market only rotates faster), the in-kind
advance (the money gap is not it — it clears and still fades), and succession (mortality is not it). Every
voluntary institution that leaves the worker free to stop contracting once its present need is met **clears but
does not persist**. The single located binding constraint on a standing occupational institution in this model is
therefore the **worker's satiation exit** — the freedom to exit when fed. What would override it is, by
construction, an institution that *removes* that freedom (coercion, debt-bondage, an exogenous standing
obligation) — which this study declines to smuggle in under the voluntary banner. Naming that boundary precisely,
rather than crossing it, is where the voluntary-labor arc honestly ends.

**The imitation triad closed institution selection.** The study having shown that *specific* hand-designed
institutions make or break emergence (which exchange rule, which exit-cost institution), the next question
was not another hand-designed institution but whether agents or populations
can **select among institutions** based on their own survival and trade outcomes — i.e. whether the
institutional layer the experimenter has so far supplied can itself emerge. A three-slice arc
answers it with a clean triad of negatives. S24a (gate S22f's commitment behind an adopted-norm bit and let
it **spread by generic local imitation of observed success** — a generic survival score, never institution
identity, with a score-purity invariant and an outcome-blind null) gives a *mixed* result: the institution
propagates and recreates a core, but under *sticky* adoption it usually over-spreads or cannot be separated
from drift. S24b makes adoption **abandonable** — and the institution **dies back completely**, because on a
generic individual-welfare score the committed *producers* are not better off than the *buyers* they feed. S24c
changes the unit of imitation to the **local group** (imitate the practice of the better-off *neighbourhood*,
not the better-off individual) — and it **also dissolves**, because the best-fed group is itself
buyer-dominated, so the gradient still points away from the producing role. The three together are the
result: a working institution can be **supplied**, and can be made to **spread by ratchet**, but under
non-circular **local welfare-imitation — individual or group — it does not *select***. The unifying reason is
structural, a *tragedy of imitation* with a specific cause: **the value of a division-of-labor institution is
non-local — realized through exchange, flowing from producers to buyers across the market — so no purely
local welfare observable ever makes the producer role look best.** Selecting such an institution would need a
signal that sees past local welfare — a market-mediated or global payoff, explicit contribution accounting,
or group-level reproduction/selection — each a genuinely new mechanism, and the honest boundary at which this
study leaves the emergence of the institutional layer itself.

## 9. The mortal economy: the keystone arc — a bootstrap trap, and the wall that turned out to be reproduction

**The wall behind every prior result.** Every result
above shared a quiet exemption: the *producers* — the miller and baker who own the mill and oven and turn
grain into flour into bread — were **immortal**. The economy that emerged, and every labor institution
probed on it, rested on practitioners who never died. C3R makes them mortal and asks the civilization
question directly: can a division of labor in *production* survive its practitioners dying? Its first slice
introduces producer mortality and **nothing else** — no succession, no inheritance — with one companion
guard: producer *formation* (building the tool, or adopting the role) is restricted to mortal agents, so
the immortal gatherers and consumers of the surrounding economy cannot quietly rebuild the chain and fake a
recovery (the immortal-producer count is provably zero). The result is uniform and unambiguous across every
seed: **the chain collapses.** And the collapse is instrumented to be *honest* rather than an artifact — it
is not a hidden immortal reservoir (zero), not a thin-population artifact (the eligible mortal pool stays
healthy), not apathy (agents re-adopt the vacated role a hundred and fifty times a run), and not an
investment freeze (mortal builders do complete the payback-16 mill, two or three times). The chain churns
through frantic re-adoption and the occasional rebuild but never *stabilizes*: a producer dies before its
capital has paid back, each dead producer's mill sinks to the commons where no one can use it, and the next
mortal must begin the roundabout investment from nothing — two or three builds against a hundred and fifty
deaths, the payback horizon biting exactly as Böhm-Bawerk's theory of capital predicts. Notably, the
satiation exit that closed the voluntary-labor arc does *not* govern here — a chain producer is
profitability-locked, not satiation-gated — so the constraint the keystone exposes is genuinely new:
**mortality and the payback horizon**, not the freedom to stop once fed. The finding names its own next two
probes precisely: the *role* is refilled only by ad-hoc re-adoption, never smooth transfer (role
succession), and the *capital* is destroyed to the commons on every death instead of being carried across
the generational gap (capital inheritance). This is where the study turns from *whether an economy can be
more than subsistence* to *whether it can stay that way once everyone in it is mortal*. The capital-inheritance
probe has since been built — **C3R.b**: give the mortal producers reproducing households so a dead producer's
mill passes to a live heir who re-adopts the role, all through machinery the engine already had. Its result is
the study's sharpest illustration of the difference between *having* capital and *using* it. Fixing the capital
destruction is not sufficient: in a narrow, honestly-reported window (and only four of five seeds) inheritance
does keep both stages of the chain continuously staffed — the first time the structure of a production chain
survives its mortal producers — yet in every one of those runs the chain produces almost no bread. The reason is
an intrinsic bind, and the model measures rather than asserts it: inheritance can sustain the chain's structure
only by keeping the producer households populated, and populated households reproduce; but the very reproduction
that supplies the heirs carries a household food subsidy that floods the market and collapses the demand for
bread, so the continuously-staffed chain has nothing to produce *for*. The matched control makes the trade-off
visible from the other side — deny the inheritance and the households die back, so the chain runs instead on
constant re-building, which produces real bread but cannot hold its stations manned. Continuity of capital, in
other words, buys structure at the cost of flow; rebuilding buys flow at the cost of structure. This is
Böhm-Bawerk's point turned inside out: capital that is continuously *possessed* is not thereby continuously
*used*, once the demographic machinery that carries it across the generations is itself a subsidy that suppresses
the market. And it moves the keystone's open question off the supply side entirely — the next binding constraint
is not how a role or a tool passes to the next generation (the engine already does that) but how a mortal economy
can reproduce its producers *without* the very act of reproduction drowning the demand they exist to serve.
That question has since been answered — **C3R.c, earned provisioning**: retire the subsidy entirely and let the
producers' externally-earned revenue provision their dependents through the market, with a strict ledger that
refuses to count self-dealing or producer-to-producer recirculation as genuine demand. The result reframed the
problem once more, and more fundamentally than any slice before it. Nobody starves: freed of the subsidy's price
flood, the adults feed themselves easily — so easily that the transfer mechanism built for the milestone never
fires at all, an economy that never demands the machinery designed for it (the same shape as the wage market
that never cleared). **What fails is reproduction.** Bearing a child in this model requires the parent to hand
over a small *saved* stock of food, and agents who buy only against present hunger eat every loaf they purchase:
income circulates, consumption is covered, and no one ever accumulates the four-loaf fund a birth requires — so
births collapse, heirs vanish, and the chain's structure dies of childlessness in an economy where everyone is
fed. The prior-saving problem, which the wage-labor null located in the employer's wages-fund, reappears here in
its most elemental form: **a mortal economy whose members demand only against present need cannot fund its own
reproduction.** Subsidize the family and the market drowns; unsubsidize it and the family disappears — unless
someone *saves ahead of need*, which no behavior in the model yet does. The keystone's remaining question is
therefore no longer institutional but behavioral, and it is the oldest one in capital theory: where does the
first act of saving come from? (One empirical gift along the way: the ledger's buyer-class split showed that the
only durable external demand in the economy comes from the one class with recurring *earned* income — the
gatherers — and not from the endowed consumers, whose one-time purse simply depletes.) That behavioral question
has since been put to the test — **C3R.d, the birth-stock motive**: give every member of a growable household a
standing, market-cleared want for exactly the four loaves a birth requires, expressed through the same machinery
a miller uses to want grain it will never eat, so that the existing market does the buying and the existing
reservation logic does the retaining. The behavior *works as built* — the wants are emitted, some bids clear, the
stock occasionally assembles, a few births follow — and the economy stays trapped. A sufficiency control puts the
question beyond doubt from the other side: inject the four loaves directly (a conserved transfer from the richest
outside holder, no minting) and *every one* of roughly seven hundred otherwise-eligible opportunities per run
becomes an immediate birth — possession of the stock is the sole missing condition, every single time. But the
unassisted market almost never lets a producer household assemble it: of some five hundred saving wants a run,
three to seven purchases clear, because the chain upstream produces nothing and what bread survives elsewhere is
either not offered or lost to hungrier bidders — the telemetry cannot yet say which, and the write-up is careful
to claim only that *no uncommitted surplus reaches saving*, not that nothing exists to save. The keystone's four
slices thus close into a single figure: a **bootstrap trap**. The chain is dead for want of heirs; heirs are
absent for want of the birth stock; the stock cannot be assembled for want of winnable bread *(this clause
over-attributes — see the correction note above and report §40)*; and bread goes
unmade for want of a chain. Each slice removed a wall — capital destruction, the subsidy flood, the absent
motive — and behind the last wall was not a missing behavior but a missing *starting point*: an economy already
inside the trap found no exit in any individual behavior tested here. What the trap names as its own next question is,
for the first time in the keystone, not another refinement of individual choice but a **coordination or
transition problem** — a granary, a set-aside, a deliberately temporary subsidy withdrawn after ignition, an
initial endowment that bridges the first generation — which is to say: the model has arrived, from the inside,
at the oldest question about development. Not "why do poor economies lack capital?" but "what, other than
someone's prior accumulation, could ever start the accumulating?"

> **⚠ CORRECTED 2026-07-29 — read with the paragraph below.** The "no bid posted at all" third is **not
> a loss cause**: its dominant member is a bidder whose staple target was **already provisioned**, so no
> bid was warranted (**dominance measured on C3R.m's substrate, which restores the producer mint; it does not transfer to C3R.d's producer-food-mint-free base — the *defect* is substrate-independent, the *share* is not**). The instrument admitted already-satisfied members into its opportunity domain — a
> validity defect, not a re-reading. **"A three-way split of economic causes" is retracted**, and the
> renormalized split is open **[MEASURED 2026-08-03 — see
> `docs/report-emergence-and-its-limits.md` §41: on C3R.d's producer-food-mint-free base the split
> is `MIXED_NO_MAJORITY` with destitution at zero, qualified by the impl-81 leaf defect]**. The
> measured null is unaffected (the saving motive engaged and did not restore continuity), as is the
> arc's terminal claim. Full detail: `docs/report-emergence-and-its-limits.md` §40 and §41.

**The trap survives its sharpest challenge, and its anatomy is measured.** Before building any escape, the
program instrumented the allocation contest itself: a pure-observation slice — provably inert down to a
two-byte digest delta, with a pinned oracle reproducing every landed verdict under observation — assigned
every failed saving bid exactly one cause. The verdict, on every seed, was a three-way split of economic
causes at roughly a third each: no purchasable offer in the window, the price contest lost to hungrier
higher-limit bidders, and no bid posted at all under the bidder's own reservation logic. The family built
to *disconfirm* the economic reading — deterministic queue artifacts of the double-auction — explained two
to seven percent. The trap is economic, and its three walls are correlated facets of one impoverished
upstream economy, which selected the escape lever: direct stock provision, the only intervention that
bypasses all three walls at once, to be tested as ignition with a withdrawal bar — never assumed
sufficient.

**The escape experiment ran, and the demand horizon closed it before the question could be asked.** Three
finite interventions — a one-shot conserved redistribution of twenty-four loaves, a generation-time
endowment of the same size, and the landed subsidy pair withdrawn whole at tick 400 — ran on two disclosed
regimes against the strictest bar the program has preregistered: a launder-proof intervention-origin flag
on every subsidized loaf (surviving even market resale), global exhaustion before any measurement window
opens, births funded only from bought or self-produced lots, structure and flow and *live external demand*
for five consecutive six-lifetime windows, and a matched no-ignition twin that must stay trapped. The
preregistered ladder returned undetermined-class verdicts across the grid — and that refusal is the
finding. The redistribution moved not one loaf: every original producer founder was already dead by tick
36, so the intervention arrived at households of heirs or ashes. The regime engineered to supply durable
demand — producers buying warmth from gatherers, the gatherer class doubled — proved markedly less robust
than the economy it was meant to repair: even *permanent* support failed to sustain structure on four of
five seeds, with the added producer expense the leading mechanism. And in every measurement window that
any cell on either regime ever reached, external demand was already dead. No relapse was proven; no claim
that the trap is unescapable is licensed; the matched references stayed trapped ten out of ten. What the
slice established, as the arc then stood, was this: **the program's oldest wall — no demand base survives;
the finding of the scarcity probe, the wage-labor null, and the earned-provisioning slice alike — appeared
to stand directly in front of the trap's exit**, because an economy in which no class earns recurring
income could not even be *tested* for escape: the demand it would re-enter against died first. The next
slice (DH.a, below) tested that reading directly — and overturned it.

**The keystone's synthesis.** Five slices, each removing the wall the previous one exposed, compose into a
single figure. A mortal production chain collapses because capital cannot cross the generational gap;
carry the capital across and the structure holds but the subsidy that makes heirs possible drowns the
market; retire the subsidy and everyone eats but no one saves the stock a birth requires; supply the
saving behavior and it works — into a market that almost never lets it win *(**retracted as stated**: the
instrument counted already-provisioned bidders as losses — report §40)*; intervene with finite stock or
subsidy and the intervention's own preconditions fail before persistence can be measured. At every layer
the same praxeological grammar: the mechanism supplied works exactly as built, and the *precondition* it
needed — capital continuity, un-subsidized demand, prior saving, winnable surplus, a demand base that
outlives the support — was the thing the economy could not yet produce. The keystone thus ends where
development economics begins, having arrived from the inside: not "why do poor economies lack capital?"
but "what, other than someone's prior accumulation, could ever start the accumulating?" — and, behind even
that, the question as the keystone then posed it: who buys, forever, from the first accumulators?

**The demand horizon, tested — and dissolved (DH.a).** The keystone's parting question was answerable, and
the program answered it by subtraction. Three research probes established that a closed multi-class
circulation mostly already existed: gold was already a strictly conserved stock with no faucet; the
gatherers were already an undying class with recurring earned income (≈87% of genuine external bread
revenue); every needed market — a good-generic order book, live WOOD trade, producer input purchases —
was already running. What violated closure was the endowed, non-producing surround: forty-four consumers
spending down a one-time purse, and two legacy households living on per-tick hearth provisions. The
closed regime removed exactly that surround and nothing else (an identity test pins the constructor to
the durable stack plus the preregistered edit list), and the closure claim itself was made exact under an
adversarially-designed instrument: an observation-only provenance ledger tracking gold *and* physical
inventory by origin (endowed / acquired / own-produced — because selling an endowed loaf is liquidation,
not income), a raw event tape consumed by two independent reducers, a per-tick inertness proof, and a
pure classifier over preregistered post-bootstrap windows whose first window is excluded by a two-case
proof, not by choice. The verdict, on every seed, identically: **closure's structural precondition fails
in the first classified window — both producer classes are already extinct.** All six producer households
are gone by tick 50, exactly as on the uncorrected regime; the ignition ladder beneath is subordinate
(the one-shot redistribution again found no living recipient). The contrast is unpaired by design —
removing the surround also removed money stock, mouths, and their random draws — so no causal claim about
the removal is licensed. What is licensed is the correction that re-frames the arc: **the wall in front
of the trap's exit is not demand durability.** Earned income, the saving motive, finite ignition, and a
demand base that cannot structurally die all fail at the same point — no producer lineage survives its
founders. The question development economics inherits from this model is not "who buys, forever, from the
first accumulators?" but the one standing behind it: **what lets the first accumulators have successors at
all?**

**The reproduction wall, put to the burden test (DH.b).** The question is answerable one layer at a
time, and the first layer is the burden itself: the four loaves a birth costs are exogenous natural
data, and a robustness audit can ask whether the whole wall is an artifact of that particular number.
Sixty cells sweep the birth-provisioning burden over {0, 1, 2, 3, 4, 8} loaves, crossed with a
matched saving-motive control, over five seeds on the exact closed base — the canonical four-loaf cell
held config-byte-identical to the landed regime, the value kept canonical regardless of outcome, a
zero-cost cell barred from any success label — and scored by a new succession-survival oracle:
post-founder multi-generation continuity, real tool-and-role succession joined at the inheritance and
adoption seams with mill-and-oven stage correspondence, staffed production, and births classified by
funding origin through the closed regime's provenance ledger. The grid is uniform and sharp. At three
loaves, four, and eight, *no birth occurs at all* — the endowment gate never clears once, three loaves
as absolutely as eight. At one and two loaves the demography restarts (six to fourteen births a run)
but every cell dies childless of lineage: neither producer class ever holds even a private
five-window continuity streak. Only at zero cost does the machine turn over — seven hundred births a
run, real inheritance-to-adoption-to-execution chains at the live seams — and even there staffed
production fails on four of five seeds, leaving exactly one seed at mechanical replacement. The saving
motive engages (it emits its saving bids) but changes no cell's classification, and on two of the
one-loaf seeds it slightly *reduces* births. So the tested transition sits between zero and one loaf:
the reproduction wall is not the number four, and no positive provisioning burden the audit tried lets
a producer lineage persist. The zero-cost arm doubles as the instrument's proof of life — continuity,
real-seam succession, and staffed flow are all reachable states of this base — so the failures at
positive burden are failures of the economy, not of the measure. The frontier the keystone named thus
survives its own first robustness test, and narrows: not "lower the burden" (nothing positive passed,
and the burden is natural data anyway) but whether any *institution* — an heir pooled across producer
households, say — can carry a lineage across a wall now demonstrated at a single loaf.

---

## 10. Discussion

The two arcs are mirror images under the same discipline. For **money**, we found a set of conditions and
*met* them, and emergence followed — but only inside a disclosed envelope, and partly by repairing a
self-imposed institutional constraint. For **occupation**, we probed five exit-preserving sufficiency
mechanisms and *falsified* each — the consistent shape of the failures naming the missing condition (an
exit-overriding institution) — then supplied that institution (S22f) and got the arc's first stable
occupational core, though not colony-wide stabilization. A third strand then tested whether **private
property in land** — the canonical real-world exit cost — could substitute for the contract, and found it
could not: forfeiture tenure thrashes, an alienable market thins out, and both collapse the buyer economy a
division of labor needs. The unifying lesson across the occupation and property strands is that *the design
of the exit-cost institution decides the outcome* — making leaving costly is necessary but not sufficient;
the cost must bind without itself churning or hollowing out demand, which here only a voluntary contract did.
In all cases the value is the decomposition: the model converts vague claims ("money emerges,"
"specialization emerges," "property creates a propertied class") into a graded ledger of *which* conditions
are necessary and how robust each is.

Two things make the negatives credible rather than mere absences. First, every lever was held to a
**non-vacuity** standard: we proved the mechanism materially changed agent behavior (skill raised haul,
the profit signal flipped a real exit, the tool raised owner output) before concluding it failed to
produce a *class* — so "no occupation" is never "the lever did nothing." Second, **isolating controls**
distinguished the intended cause from confounds: a productivity-only control and a non-durable control
showed S22d's (absent) stickiness would not have come from raw output; the WOOD-poverty confound on the
capital result was ruled out by a sweep. This is the same logic that, on the money side, distinguished
genuine emergence (S20) from a scaffolded artifact (S9/S12) via provenance ledgers and removal controls.

Methodologically, the study suggests that ABM claims about emergence are most trustworthy when (i) the
substrate conserves and is deterministic, (ii) regression digests make accidental coupling impossible to
miss, (iii) parameters are swept rather than searched, (iv) an independent model adversarially reviews
both the design and the result, and (v) negative findings are reported as first-class, precisely-bounded
results.

---

## 11. Limitations and threats to validity

We state the scaffolds plainly; a hostile reader should attack these first.

- **Configured strong-bar thresholds and SALT anchor.** What counts as "monetary breadth," the
  regression-theorem direct-use anchor, and the bootstrap commodity seed are *set, not derived*; the
  no-seed / no-anchor controls fail by construction. Their *sizes* were swept: the **in-cycle** (S20)
  promotion is robust across the pinned seed-size and anchor-density bands, but the **open-colony**
  coexistence is *narrow* in anchor density — including a non-monotonic period-12 promotion hole (S21i) —
  and the values themselves remain configured.
- **The S20 money is in a produced exchange *cycle*, not a scaffold-free colony.** Survival is isolated
  off-market and the input loop is closed (no terminal consumer) — deliberate abstractions that isolate
  the money question. The earned claim is "endogenous token money in a produced exchange cycle."
- **SALT is load-bearing, not uniquely destined.** Controls prove a medium is required; they do not
  prove only SALT could monetize.
- **The open-colony coexistence is band-qualified (S21i).** Money+mortality coexistence is seed-robust
  but load-bearing on WOOD scarcity and anchor density — an existence proof within a disclosed envelope.
- **The occupation results are bounded** to these levers in this fluid, WOOD-poor, mortality-on regime
  (and, for the inheritance step, to an endowed/inherited *plow* institution over lineage households).
  "Exit overrides ownership" (S22a–e) is a finding about *this* hunger/profit exit, not a law about all
  exits. **S22f's positive is a bounded, qualified one:** an exit-overriding *voluntary fixed-term*
  commitment forms a stable occupational **core** + two-tier market, but does **not** lower colony-wide
  churn, and does **not** generalize to a colony-wide occupational order; it is one institution design over
  this configured colony, classified by the predeclared bar as no-stickiness with a reported positive
  sub-result, not relabeled a success. Other institution/endowment designs (assignment, guild, credit) and
  why the core does not spread remain open.
- **Part of S20 repairs a self-imposed artifact.** The one-offer book was our constraint; the S19→S20
  result is part institutional insight, part removal of a modeling limitation. Stated as such it is a
  result; stated as a universal law it would be an overclaim.
- **The keystone results are bounded to a small, specific topology.** Six producer households at cap two,
  one chain, forty-four endowed consumers, and integer-floored prices; the durable-demand regime is a
  disclosed composite (its two changes are not causally separated); the escape verdicts are
  undetermined-class, not impossibility proofs. The two instrumentation gaps once open as debt are now
  closed and result-neutral: the redistribution-gate decomposition landed and resolved its own question
  (every producer household extinct at the injection tick — no living recipient existed), and the
  eligibility-boundary fix reproduced the verdict grid byte-for-byte. Scale, topology, and
  microstructure robustness sweeps are future work, preregistered as such.
- **The closed-circulation regime carries mixed mortality.** Producer households are mortal; the gatherer
  class that carries all recurring demand is deathless by construction (no lifespan, non-lethal hunger).
  Closure was proven infeasible to *pose* on this base for structural reasons, but a fully mortal economy
  — where the buyers age too — is a different, harder object no slice has yet built.
- **The closed-vs-durable contrast is unpaired.** Removing the endowed surround also removed 2,880 gold
  of monetary stock, forty-eight agents' demand, their agent-id positions, and their RNG draws. The DH.a
  verdict classifies the closed regime; it does not measure the *effect of the removal*, and no reading
  in the record claims it does.
- **The reproductive-burden result is a sampled lattice on one base.** DH.b sweeps six burden values
  over five seeds on the single closed regime; the "sits between zero and one loaf" boundary is between
  the *tested* points (no fractional or sub-unit burdens, no other base). The audit shows the wall is
  not the specific constant four and is robust across what it sampled; it is not a proof that no burden
  regime anywhere admits a lineage.
- **All of the above are model findings, not theorems.** The contribution is a disciplined decomposition
  within one simulator, not a proof about economies in general.

---

## 12. Future work

- **Succession, now that the burden sweep is done.** The reproduction frontier's first slice (DH.b) is
  done: the burden sweep showed the wall is not the four-loaf constant, and no positive provisioning
  transfer the audit tried admits a persisting lineage (the tested transition sits between zero and one
  loaf; even costless replacement fails staffed flow on four of five seeds). Because nothing at
  canonical burden produced a surviving heir, the closure-plus-ignition oracle re-run stays
  unauthorized, and the retained institutional candidate — a **pooled-heir succession** across the six
  producer households, posed as a regime as inheritance was — is non-vacuous only on the one-and-two-loaf
  *sensitivity* cells where any heirs exist at all. Two coherent next moves: pose pooled-heir succession
  explicitly on a one-loaf sensitivity base (a sensitivity-regime institution slice, not a canonical
  claim), or take the structural diagnostic the grid opened — *why does the birth gate never clear
  at the tested burdens of three, four, and eight loaves, where no birth occurs at all, while one and
  two loaves produce a childless trickle?* The recorded deselections stand: apprenticeship from the gatherer pool (the only candidates
  are deathless — promotion would reopen the immortal-producer reservoir the keystone closed), household
  merger (pools people, creates none), and succession-by-hiring (four institutions in one slice).
- **Why the committed core does not spread colony-wide.** S22f's exit-overriding institution stabilizes an
  occupational *core* but leaves a churning fluid majority, so aggregate churn stays high. The live question
  is what would convert the two-tier structure into colony-wide occupational order — a stronger or
  differently-targeted commitment, or a structural reason the fluid tier is irreducible here. There is a
  legitimate measurement point too: colony-wide churn penalizes the *deliberately* fluid buyer tier, so a
  **two-tier-stability metric** (e.g. churn restricted to committed-eligible agents, or core persistence)
  may be the right measure of core-formation. But to avoid success-bar repair it must be introduced as a
  **predeclared, out-of-sample measurement appendix with its own predictions** — not a retroactive
  conversion of S22f's verdict. Under the discipline of this paper, S22f stands as a classified negative
  with a reported positive sub-result; re-measuring it is future work, not a relabel.
- **Other exit-overriding institution designs** beyond the voluntary fixed-term contract — assignment, a
  guild with a standing membership benefit, self-raised exit thresholds — as alternative paths to the same
  core, and a check on whether they avoid the commitment+capital monopolization/cull regime S22f surfaced.
- **Endogenizing the remaining money scaffolds** — the two-lane clearing institution and the SALT
  direct-use anchor — and broadening the open-colony robustness beyond the WOOD-load-bearing envelope.
- **An alienable land market over a deliberately *non-collapsed* two-tier base** — S23b was confounded by
  testing a market on top of S23a's already owner-collapsed tenure; the clean version starts from S22f's
  two-tier-preserving contract and adds the market, asking whether land ownership becomes *independently*
  load-bearing or whether the contract remains the real stabilizer (with a commitment-off control to rule out
  the market merely inheriting the thin/collapsed regime). Deferred, because attribution is messy when the
  contract is already solving the exit problem.
---

## 13. Conclusion

OIKOS turns two slogans into ledgers. Mengerian money in this model did **not** emerge from direct demand,
produced supply, or multi-good trade alone; it emerged only when a direct-use eligibility floor, medium-
saleability leadership, a tradeable pre-money supply, and a round-tripping exchange institution aligned —
and even then inside a disclosed, band-qualified envelope. A durable division of labor, by contrast, did
**not** self-form from a fluid base under any of five **incentive or capital** levers — hunger, skill, a
profit stay-incentive, sunk *earned* owned capital, or even *endowed + inherited* capital given up front —
because each leaves the hunger/profit *exit* intact and that exit rotates agents out regardless of incentive
or ownership. Only the sixth lever, which **overrides the exit** by voluntary fixed-term commitment, turns
the result: a stable, renewing, minority committed cultivator *core* and a two-tier market form — the arc's
first stable occupation — though colony-wide churn stays high because the fluid tier persists, so by the
predeclared bar it remains a classified negative with a real positive sub-result. Occupation here needs an
institution that changes the *exit*, and even then stabilizes a core, not the whole colony. And the obvious
substitute for the contract — **private property in land** — does not rescue occupation in either form
tested: a forfeiture rule makes the exit cost churn, an alienable market thins out over owner-dominance, and
both collapse the buyer economy a division of labor needs; what stabilized an occupation here was contract,
not property, because the *design* of the exit-cost institution decides the outcome. And the keystone turns the study's
quietest assumption into its deepest result: everything above ran on immortal producers, and the moment
production must survive the producer, the economy collapses into a bootstrap trap whose anatomy this study
measured wall by wall — capital that cannot cross generations, subsidies that drown the market they enable,
income that feeds the living but never funds reproduction, saving that works into a market it cannot win,
and interventions whose preconditions die before persistence can be asked. The trap is economic (its
microstructure share is a rounding error) *(**RETRACTED as stated** — report §40: the `no-bid` third is not a loss family)*, and its walls are correlated symptoms of one impoverished
circulation. The study's last move took its own oldest wall at face value — nobody in a mortal economy
earns forever — and built the candidate economy that removes it: a closed circulation in which every
remaining class could earn and spend from its own production, instrumented to classify whether it did.
The classification was never reached: on every seed the producer lineages were extinct before the first
measurement window, the same structural failure as before the correction (a standalone result — the
unpaired design permits no causal reading of the removal). The model arrived, from the inside and
under adversarial review, at the founding question of development economics — what, other than someone's
prior accumulation, starts the accumulating? — and then walked one step further down than "who buys,
forever, from the first accumulators?", to the question this record now leaves open: what lets the first
accumulators have successors at all? A first robustness test of that wall — sweeping the birth burden
from one loaf to eight — found it sharper than any single number: no producer lineage in this model
survives its founders at any positive provisioning burden tried, and only literal costlessness even
restores mechanical replacement, itself flow-broken on all but one seed; so the open question is not
the sampled burden magnitudes but whether any institution can carry a lineage across a wall that stands
already at a single loaf. Across all four
arcs the method is the message: emergence claims in an ABM become trustworthy when the substrate conserves,
the runs are deterministic and regression-pinned, parameters are swept rather than searched, an independent
model audits design and result, and both the precisely-bounded "no" and the carefully-qualified "partial
yes" are treated as real findings.

---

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
| S16 | Money from produced bread | finding: produced supply → *direct* trade, no monetized medium |
| S17 | Mortality | mechanism: the full Malthusian band (positive check) |
| S18 | Produced multi-good money | finding: perfect coincidence → necessity beats the token |
| S19 | Imperfect-double-coincidence cycle | finding: token *leads* but one-offer clearing deadlocks |
| S20 | Two-lane bilateral order book | **resolution: endogenous token money emerges (in-cycle)** |
| S21a/b | Two-layer Mengerian saleability | resolution: direct-use floor + medium-saleability leadership |
| S21c–f | Open colony, supply question | **closed: endogenous pre-money production-for-barter monetizes SALT** |
| S21g | Mortality over the open colony | finding: cold-start cull of the non-cultivating demand side |
| S21h | Demand-side survival floor | **resolution: money + mortality coexist after a one-off cull** |
| S21i | Robustness appendix | **MIXED: coexistence band-qualified (load-bearing on WOOD scarcity + anchor density)** |
| S22a | Endogenize cultivation entry | finding: cultivation self-forms as *fluid* participation, not a class |
| S22b | Cultivation skill | finding: accumulated productivity does not change the hunger-gated exit |
| S22c | Profit-driven retention | finding: a realized stay-incentive bites but retains only marginally |
| S22d | Durable role-specific capital | finding: even sunk owned capital → dominant few, not a class (chicken-and-egg) |
| S22e | Endowed + inherited capital | finding: even capital given up front + inherited → owners rotate, no lineage cohort (the *exit* binds, not provenance) |
| S22f | Voluntary fixed-term commitment | the turn: an exit-overriding voluntary contract forms a persistent, renewing, minority committed **core** + a two-tier market (first stable occupation); formal verdict still no-stickiness (colony-wide churn unchanged), not a re-pin |
| S23a | Private land tenure (forfeiture) | finding: use-it-or-lose-it land *thrashes* (churn ~10× commons, no cohort); the exit cost itself churns. (A first run's hard-barrier was a capacity artifact, caught in review) |
| S23b | Post-money alienable land market | finding: genuinely endogenous rent-tracking price, but the market goes *thin* (few trades, churn unchanged, no owner-cultivator cohort) over S23a's already owner-collapsed base; property does not rescue occupation, contract does |
| C3R.a | Mortal producers | finding: the chain collapses on producer death ×5 — capital cannot cross the generational gap |
| C3R.b | Capital inheritance | finding: inheritance restores *structure*; the heir-supplying subsidy floods the market and caps *flow* (narrow viable window) |
| C3R.c | Earned provisioning | finding: earned income feeds the living but never funds reproduction — the prior-saving problem relocates to the family fund |
| C3R.d | Birth-stock saving | finding: the saving motive works, into a market it almost never wins (a handful of attributable purchases against ~500 wants; a 4-loaf sufficiency control births at every otherwise-eligible opportunity) |
| C3R.e-obs | Allocation-contest instrumentation | **RETRACTED as stated (report §40)** — diagnosis: three correlated economic bottlenecks at ~⅓ each; microstructure 2–7% — the trap survives its sharpest disconfirmation challenge |
| C3R.e | Ignition and withdrawal | finding: every finite intervention's preconditions fail before persistence can be measured — founders dead before aid arrives; external demand dead in every eligible measurement window any cell reached |
| DH.a | The closed circulation | **finding: with the endowed non-producing surround removed and demand carried by a deathless earning class, both producer classes are extinct before the first classified window — closure was never classifiable; reproduction, not demand, binds first** |
| DH.b | Reproductive-burden robustness audit | **finding: the reproduction wall is not the four-loaf constant — no birth at the tested burdens of 3, 4, and 8, a childless trickle at 1–2, mechanical replacement only at zero cost (flow-broken on 4/5 seeds); the tested transition sits between zero and one loaf, and an individual saving motive changes no verdict rung (it slightly reduces births in two one-loaf cells)** |
