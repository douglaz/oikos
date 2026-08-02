# CONTEXT — glossary

Precise domain language for OIKOS. Glossary only: definitions and the distinctions
that matter, no implementation detail, no specs.

## Producer role occupancy

An agent nominally *holding* a chain-producer vocation (Baker/Miller) — because it was
seeded in the role or inherited a producer tool and adopted it. Occupancy says nothing
about whether the chain produces anything.

## Chain function

The mill→oven→bread pipeline actually *running*: producers apply recipes, bread is
produced and clears in the market, and (via the demand signal) capacity can grow.

**Why the distinction matters:** these are independent, and conflating them misreads the
data. In the C3R.b mortal-producer sweep a cell can score "structure persists" (both
stages continuously *occupied* via inherited tools + a survival subsidy) while producing
~9 loaves in 1600 ticks (no *function*). The immortal control on the same base shows the
opposite is possible — full function (13,068 loaves) — so occupancy without function is a
real, measurable failure mode, not a boundary case. A result must state which it means.

## Chain bootstrap time

The continuous run length a functioning chain needs to reach self-sustaining bread
*clearing* — the point past which the demand signal unlocks new capacity. Distinct from a
tool's cost *payback*: the binding timescale for a mortal producer chain is bootstrap
time (can a tenure outlast the cold start?), not how long a mill takes to pay for itself.

## Era (`EraDetector` label)

A settlement-development label. **Not a monetization or chain-function signal:** a run can
sit at `Forager` while producing 13,068 loaves. Do not read chain health off the era.

## Realized price

`Society::realized_price(good)` is the **last trade's price, persisted forever** (no recency
gate; `econ/src/society.rs`). It is NOT a live/contemporaneous clearing price: if a good stops
trading, its realized price stays frozen at the last trade indefinitely. Role-choice and
producer appraisals read it raw, so a **margin computed from realized prices can be a phantom**
— e.g. a baker rejected because flour "costs 12" when 12 was frozen from an early boom and no
flour can currently clear above ~2. To reason about a good's *current* market, look at recent
**trades** (and live bid/ask limits, order ages), never the realized-price snapshot alone. This
distinction has repeatedly produced wrong diagnoses; treat realized-price arithmetic as a
starting hypothesis to confirm with trade-level evidence.

## Mechanism realism

Agents reach outcomes by *acting* — ordinal preference, means-ends reasoning, time preference —
with nothing about the outcome scripted. A claim about **how** results arise, never about what
they are. It is the project's actual achievement — but it is a property **of a configuration, not
of the engine unconditionally**, and the frozen game baseline is itself an exception: RulesetV1 sets
`per_agent_capital = false` (`sim/src/settlement/ruleset.rs:222`), retaining the settlement-level
cardinal capital planner in place of the per-agent ordinal one (`ruleset-v1-register.md` §8). Any
cell claiming mechanism realism must name the configuration it holds on.

## Outcome realism

The simulator reproduces a known economic regularity **that was not built into it**.

**Why the distinction matters:** outcome realism is independent of mechanism realism. An economy
can act praxeologically at every step and still never produce the pattern the theory predicts —
the C3R arc is a long record of exactly that, and S12 showed money emergence resting on a minted
supply scaffold. Unqualified "realistic" is ambiguous between the two and should not be used.

## Theoretical regularity

The validation-target class: a pattern predicted by economic theory — Menger on the origin of
money, Böhm-Bawerk on roundaboutness, ABCT on credit cycles — that the simulator is expected to
reproduce from its own micro-foundations.

Distinguished from a **historical episode** (a specific time and place), which is explicitly *not*
a target: reproducing one requires hand-placing geography, politics, and institutions, which
forfeits the emergence claim that distinguishes the project.

## Magnitude realism (explicitly out of scope)

Numbers matching real-world magnitudes — lifespans in years, prices in wages, productivity ratios.
Not a v1 goal. The simulator's quantities are dimensionless by choice, so **no result may be argued
from a magnitude merely looking plausible or implausible**.

## What a scoreboard green asserts

**Sufficiency under disclosed conditions**, never consistency: *these micro-foundations, under the
stated envelope and assumption set, are sufficient to generate regularity X — and X does not appear
where theory says it should not.*

**Why not "consistency":** a cell that claimed the theory is consistent with reality would be
unfalsifiable and unattackable, and therefore worthless to the skeptic the project exists to
persuade. A sufficiency claim is revocable — by a scaffold being found load-bearing, by a true
negative failing, by the envelope narrowing. The broader consistency argument is **prose that cites
the scoreboard; it is never a cell in it.**

## Rung status

Four states, because two cannot express what the record already knows:

- **green(clean)** — reproduced with **no** outcome-bypassing scaffold: none supplying the response
  variable, and none bypassing the causal path. (Both disjuncts, so this and `scaffolded` partition
  the reproduced cases instead of overlapping on the bypass-without-supply run.)
- **scaffolded** — reproduced, but a load-bearing **outcome-bypassing scaffold** supplies the
  response variable or bypasses the causal path; pending, not success. *Only* outcome-bypassing
  scaffolds count (assumption-ledger class 4 **as mapped for this very claim** — the class rides
  the assumption-to-cell edge, not the assumption, since the same premise can bypass one rung's
  causal path and be a legitimate boundary condition for another's; named here so this definition
  does not depend on that list's ordering): boundary conditions, agent mechanisms, treatments and measurement
  definitions are always load-bearing for something, so counting those would make `green(clean)`
  unreachable
- **open** — attempted or unattempted, with no identified blocking mechanism **that this board can
  score**. A mechanism named by a legacy result does not lift a cell out of `open`: without the
  identity discipline of `docs/plan-realism-scoreboard.md` §5.1's
  identities (commit, config hash, envelope, scaffold vector, detector, seeds, horizon) there is
  nothing for `blocked(M)` to attach to. The finding stands as a finding — the *cell* waits for the
  rerun that gives it an identity.
- **blocked(M)** — the simulator cannot produce it until named mechanism M changes

**Why `blocked` matters:** a failure is never a refutation of the theory, but it is frequently a
*closed finding about the simulator*, with the mechanism named. Collapsing those into "open" hides
the record's strongest evidence of honesty. C3R's terminal claim is the motivating instance and
stands: report §40 corrected a sub-clause of it and states the terminal claim itself is unaffected,
resting on C3R.c, C3R.d's outcome metrics and C3R.k. A `blocked(M)` is nonetheless revocable exactly
like a green. A pending that survives
repeated serious attempts must resolve into `blocked(M)` or name the next discriminating
**measurement** — not the next lever.

## Emergent mode / Interventional mode

The two modes a rung is studied in, both **first-class from the start** (conditional rungs are
interventional by construction and have no emergent cell). They are **mutually
exclusive**, decided by one question asked first — *is there a treatment under test?* Without that
precedence the two overlap on the commonest case (a price ceiling causing a shortage supplies no
response variable and bypasses no causal path, so it would be both), and the rule against summing
them would be unenforceable:

- **Interventional** — **any treatment is under test** — an institution or policy, but equally a
  comparative static such as a time-preference, saving-rate or subsistence setting. Do its
  consequences follow by necessity, and *fail to follow* in the **matched twin**? For a binary
  institution the twin is the absent arm; a scalar has no absent arm — every configuration assigns
  it *some* value — so the twin is a **pre-registered baseline level** and the claim is the
  contrast against it. Takes precedence: a treatment under test makes the result interventional
  however emergently the consequence arrives.
- **Emergent** — **no treatment under test.** Whether a scaffold proved load-bearing is a
  *status* question (`green(clean)` vs `scaffolded`), not a mode question — the two axes are
  independent, and merging them would leave a scaffold-dependent no-treatment result with no cell
  at all. And emergent never means "nothing supplied" — a founding band necessarily has bodies,
  resources and needs; that reading would disqualify every result ever produced.

**Why both, and why never summed:** the interventional mode is often the more persuasive
demonstration — "money emerged" invites *your model was built to do that*, whereas "we imposed a
price ceiling and got shortages, hoarding and quality decay, and removing it reversed them" shows a
visible mechanism against a visible counterfactual. But intervention results are **far cheaper to
turn green** than emergence results. So they are separate claim types: an intervention green is
never evidence for the emergence claim beside it, and the two are never added together.

## Matched twin

The control arm every interventional claim requires, on the same substrate. Its form depends on the
treatment: a **binary** institution is *removed* (no charter, no ceiling); a **scalar** — time
preference, saving rate, subsistence — has no absent state, since every configuration assigns it
some value, so its twin is a **pre-registered baseline level** and the claim is the contrast against
that baseline. An arbitrary zero is a different intervention, not a control. A consequence that also
appears in the twin is not that treatment's consequence. (The lab's M17 wage-tender pair is the
house template for the binary case.)
