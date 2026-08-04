# impl-81 / C3R.o — `NoGold` masks already-provisioned bidders

**Status:** pre-registration. Written before any run.

**Origin:** review finding on impl-80 (2026-08-03), raised independently by both reviewers and
verified against the engine. impl-80's own §8 says an instrument shortfall found mid-implementation
"is a finding — stop and report it" rather than an inline repair. This is that report.

---

## 1. The defect

`Agent::reservation_bid_outcome` (`econ/src/agent.rs:477`) tests destitution **before** it tests
whether the want is already provisioned:

```rust
if self.gold == Gold::ZERO {
    return BidOutcome::NoGold;              // agent.rs:488
}
let before = provisioning_for_money(&self.scale, &self.stock, self.gold, money_good);
let Some(target) = self.first_unprovided_bid_target_index(good, &before) else {
    return BidOutcome::NoUnprovidedTarget;  // agent.rs:493
};
```

A bidder that is **both** cashless and already provisioned therefore returns `NoGold`. The join
routes `NoGold` to `cashless_at_attempt` or `reservation_conflict` (`sim/src/settlement/mod.rs:4820`),
both of which C3R.n counts as **true losses**. They are not losses: the agent had nothing to buy.

**This is the same defect report §40 corrected, one level down.** §40 removed already-provisioned
agents from the *contest losers*; they remain inside the *destitution* leaves. The instrument that
was fixed for one bucket was never fixed for the other.

The information is destroyed inside the engine — the early return happens before provisioning is
ever computed — so **no test-side reader can recover it.** impl-80 could not have fixed this within
its own file lock, which is why it is a separate milestone.

## 2. What it does to the C3R.n result

C3R.n's published verdict stands as registered (`MIXED_NO_MAJORITY`, `CORRECTION_ABSENT`) — §7's
stop rule binds, and a pre-registered measurement is not retroactively edited. This spec determines
whether it *survives*.

Two things are already known from the landed run's own counts, and neither is a new measurement:

- The masked mass is bounded per seed by `cashless_at_attempt + reservation_conflict`
  (0, 0, 3, 1, 0 across seeds 3/7/11/19/23). Small — but seed 11 abstains only just: `L = 57` with
  `OfferScarcity = 28`, and the rule is strict, so `2·28 = 56` fails `> 57` **and** `> 56`.
  Reclassifying **two** of its three masked opportunities reaches `L = 55`, where `56 > 55` carries.
  A bound of 3 is therefore enough to flip it.
- **Endpoint agreement does not prove robustness.** Checking only "all masked mass is a loss" versus
  "all of it is a non-loss" is insufficient: the reclassification splits between two leaves, and an
  interior split can produce a bucket neither endpoint produces.

  **Worked counterexample.** Three seeds, each with `L = 100` split as `Destitution = 41`,
  `ReservationConflict = 19`, and 40 in a third family — where **the third family is a *different*
  one in each seed** (say `OfferScarcity`, `AllocationPriority`, `Microstructure` respectively).
  That distinctness is the whole point: it is what stops the third family from ever accumulating
  the three votes a corpus verdict needs.

  | Reclassified | Per-seed `L` | Seed votes | Corpus |
  |---|---|---|---|
  | nothing (observed) | 100 | none — `41·2 < 100`, `40·2 < 100` | `MIXED_NO_MAJORITY` |
  | both leaves (endpoint) | 40 | each seed's *own* third family (`40·2 > 40`) | `MIXED_NO_MAJORITY` — three different families, one vote each |
  | `ReservationConflict` only | 81 | `Destitution` in all three (`41·2 > 81`, `40·2 < 81`) | **`DESTITUTION_DOMINANT`** |

  Both endpoints agree and the interior disagrees, so endpoint sampling is not a robustness proof.

So a valid robustness claim must enumerate the feasible assignments, not sample two of them. That
is this spec's §5.

## 3. The fix — refine on the recording path, do not reorder the quote path

**There is no reorder.** An earlier draft of this spec proposed moving the provisioning test above
the destitution test, and that was wrong twice over — recorded here because the reasoning is the
point.

First, it would regress production. `Society::ensure_bid` calls `reservation_bid_outcome`
**directly** on the quote hot path (`econ/src/society.rs:3344`) and projects the result itself; it
never goes through `reservation_bid_for_money`. Its own comment says the single call exists
precisely so the quote path does not "redo the provisioning model and the stock clone"
(`society.rs:3341-3343`). Reordering inside `reservation_bid_outcome` would impose exactly the cost
that comment was written to avoid, on **every** cashless quote, in **observer-off production runs**.

Second, guarding `reservation_bid_for_money` — the earlier draft's remedy — protects a path
production does not take, so it would have bought nothing while reading as if it had.

**The distinction is only ever needed when someone is recording.** So compute it there:

- `Agent::reservation_bid_outcome` is **unchanged**. Its `gold == Gold::ZERO` fast return stays
  first, and the quote path pays nothing.
- `Society::record_bid_outcome` already returns immediately unless the allocation trace is
  recording (`society.rs:3398`). Under recording — and only there — it additionally tests whether
  the target was already provisioned on the reserve-stripped clone.
- **`TracedBidOutcome.outcome` keeps the raw exit.** That field documents itself as "the exit
  `Agent::reservation_bid_outcome` took … so this cannot drift from the price the market read"
  (`society.rs:271-273`). Overwriting `NoGold` with a refined label there would make the trace lie
  and break the very invariant this spec is trying to protect. The refinement is a **new sibling
  field**, exactly as `TracedBidOutcome.reservation_conflict` (`society.rs:283`) already is — a
  recording-only interpretive flag beside the raw outcome, not a replacement for it.
- The sim-side join maps the pair. `classify_no_bid_leaf` (`sim/src/settlement/mod.rs:5562`) reads
  `(outcome, target_already_provisioned)` and routes a provisioned `NoGold` to
  `no_unprovided_target` instead of the destitution leaves.

The executable rule is untouched, so impl-78's one-body invariant is not merely preserved but
unexamined: nothing about the bid decision changes. The extra provisioning scan is paid only on
runs that are already paying for observation.

**Required test:** the refinement must be exercised under recording and shown absent without it —
i.e. that enabling the trace changes labels but never changes a quote, a price, or a fill.

Rejected alternative: adding a `NoGoldAndProvisioned` variant to `BidOutcome` itself. It puts the
distinction back on the hot-path enum, and leaves two leaves meaning "already provisioned" that
every downstream reader must remember to sum — the same trap that produced this defect.

## 4. Pre-registered outcomes for the fix

| Bucket | Condition |
|---|---|
| `BEHAVIOUR_PRESERVING` | Every golden byte-identical, every landed suite passes unchanged, and the C3R.d `ORACLE` triple still reproduces. The refinement is a pure relabel on the recording path. |
| `BEHAVIOUR_CHANGED` | **Any preservation condition above fails** — a golden moves, a landed suite fails, *or* the C3R.d `ORACLE` triple/verdict, a quote, a price or a fill differs. **Stop, do not land it, and report what moved.** A behaviour change here would mean the recording path is influencing the quote path, which is the one thing observation-only instrumentation may never do. |

The two rows are exhaustive by construction: `BEHAVIOUR_CHANGED` is the negation of
`BEHAVIOUR_PRESERVING`, not a narrower golden-only test. An earlier draft keyed it on goldens
alone, which left a live gap — the trace is runtime-only and observer-off goldens never exercise
it, so behaviour could change with every golden byte-identical and **neither** row would apply,
leaving the stop rule undefined exactly where it matters most.

## 5. Pre-registered outcomes for the C3R.n re-read

With the leaves corrected, re-run C3R.n's corpus **unchanged** (same seeds, horizon, substrate,
`MASS_FLOOR`, vote rule) and compare against its landed verdict:

**The two verdicts are independent, and they are not equally exposed.** impl-80 §5.4 already says
the correction is "reported INDEPENDENTLY of the bucket," so a single combined status would
re-couple exactly what that spec separated. Keeping them apart is what makes it visible that one of
them is already settled by arithmetic and only the other is open — which a combined status would
have hidden, and which an earlier draft of this section got wrong by pre-registering an outcome for
the settled one.

**5a. The §5.3 bucket**

| Bucket | Condition | Consequence |
|---|---|---|
| `C3RN_BUCKET_CONFIRMED` | The corrected run reaches `MIXED_NO_MAJORITY` **at impl-80's original eight-family granularity** (§5d's split re-merged for this comparison) | The landed bucket stands. |
| `C3RN_BUCKET_OVERTURNED` | The corrected run reaches a different named bucket at that same original granularity | The landed bucket is **retracted and superseded**, recorded as a correction in the report the way §40 was — never edited in place. |
| `C3RN_BUCKET_INDETERMINATE` | **Any impl-80 §4.1 guard or §4.2 tripwire fails** on the corrected run (i.e. impl-80's `INSTRUMENT_INVALID`), so no counts are trustworthy | The bucket does not stand, and **nothing** is read from the run. This row takes precedence over `OVERTURNED`: `INSTRUMENT_INVALID` is a named bucket in impl-80's table, so without this precedence a fired tripwire could be misread as overturning the verdict rather than voiding the run. |

There is deliberately **no mass-thin row**. An earlier draft had one, and it was unreachable:
current `L` is 33/42/57/45/30 and the masked bound subtracts at most 0/0/3/1/0, leaving at least
33/42/54/44/30 — every seed above `MASS_FLOOR = 20` under any `BEHAVIOUR_PRESERVING` relabel. It
was also redundant: if `L` *did* go thin, the unchanged classifier would return `MASS_TOO_THIN`,
which is already "a different named bucket" and therefore `C3RN_BUCKET_OVERTURNED`.

**5b. The §5.4 correction — already settled, and NOT re-registered**

`CORRECTION_ABSENT` **cannot be overturned by this milestone**, and pre-registering a bucket for it
being overturned would be a check whose outcome is fixed before the run — the exact defect impl-80
§4.2 exists to name. The bound proves it, from counts already collected:

| seed | `U` | `N` | masked bound | `N` max | `2·N` max | `2N > U`? |
|---|---|---|---|---|---|---|
| 3 | 51 | 18 | 0 | 18 | 36 | no |
| 7 | 60 | 18 | 0 | 18 | 36 | no |
| 11 | 75 | 18 | 3 | 21 | 42 | no |
| 19 | 63 | 18 | 1 | 19 | 38 | no |
| 23 | 48 | 18 | 0 | 18 | 36 | no |

`CORRECTION_REPRODUCES` needs `2N > U` on ≥3 seeds. Under a §4 `BEHAVIOUR_PRESERVING` relabel the
masked mass is the *only* thing that can move `N`, and even absorbing all of it the condition fails
on **0 of 5** seeds — and not narrowly: the closest margin is seed 23 at 36 against 48.

So **§5.4 `CORRECTION_ABSENT` is robust and is recorded as settled now**, not pending. §40's
correction applies on this base — it is what `N` implements — and on §40's own denominator
(`N/no_bid_posted`) its dominance **reproduces** here, 85.7–100% against 65–100%. `CORRECTION_ABSENT`
is a fact about `N/unfilled`, a different ratio, and does not test §40's claim. Only §5a remains open.

The re-read still *reports* the correction, because a `BEHAVIOUR_CHANGED` result in §4 would
invalidate the premise of the table above — but it is reported as a confirmation of a settled
reading, not as a live verdict.

§5a has no such bound: reclassification moves `L` as well as the family counts, and §2's
counterexample shows the corpus bucket is not monotone in the masked mass. It may move either way.

**Part 2 is authorized only if §5a returns `C3RN_BUCKET_CONFIRMED`.** Any other §5a outcome, and
what happens next is re-decided on the corrected numbers, not inherited from the landed run.

## 5c. Addendum — registering G-0 (added post-read on impl-80)

impl-80 §4.1 registers G-1..G-7. **G-0 — the observation-is-live guard — is not among them**: it was
added on 2026-08-04, after impl-80's run had been read, in response to a review finding that the
verdict test would otherwise pass vacuously (all counts zero ⇒ G-1..G-4 hold trivially ⇒ every seed
abstains ⇒ `MASS_TOO_THIN` printed as a result, with the inertness guards living in *other* tests
and so absent from a targeted run).

**A second post-read suite change is registered here with it: G-6 is now asserted INLINE** in the
verdict test — the full four-cell classifier verdict plus all three landed metrics, per seed, before
any count is read. It was added the same day and for the same reason: a targeted run executes
neither the oracle nor the digest test, so the result-producing test could otherwise emit an
authoritative bucket from a behaviourally changed run. Only **G-7** (digest inertness) now remains
external to it.

Both changes are admissible on the same ground: they are **fail-only**. Neither can alter a verdict
computed from real data; each can only refuse to report one. And neither could have influenced
impl-80's landed result, which ran on a live observation with `U` between 48 and 75 and which the
oracle test already checked independently.

Under impl-80's own rule — "every revision is a new spec" — that change needs a registration, and
this is it. **G-0 is registered here as part of the impl-81 guard set**, and its admissibility rests
on one property: it is **fail-only**. It can refuse to report a verdict computed from an empty
domain; it cannot alter a verdict computed from real data. It therefore cannot have influenced
impl-80's landed result, which ran on a live observation with `U` between 48 and 75.

## 5d. Registered before the re-read: split `OfferScarcity`

impl-80 §3.3 maps `OfferScarcity = no_executable_ask_in_window + all_asks_above_limit`, and §5.3
reads a dominant `OfferScarcity` as *seller-side, so buyer-side wants are the wrong mechanism*.
**That inference does not hold for the second atom.** `all_asks_above_limit` says only that every
ask exceeded the bidder's limit — equally consistent with low buyer reservations, shading, or thin
tender. Reading it as seller scarcity would authorize a mechanism the data does not identify.

This is registered **now, before the re-read**, and not retro-fitted to impl-80, because the
correction can hand this family its decisive third vote: seeds 7 and 19 already cast for it, and
seed 11's masked mass is exactly what could carry it there.

For the re-read, the family is **split**:

| Family | Atom | Reads as |
|---|---|---|
| `NoOfferAvailable` | `no_executable_ask_in_window` | seller-side — nothing was on offer |
| `PricedOut` | `all_asks_above_limit` | **ambiguous** — ask/limit gap, either side |

`NoOfferAvailable` dominant authorizes the seller-side reading. **`PricedOut` dominant authorizes
nothing** and names the next discriminating measurement instead: whether the gap is ask-side or
limit-side. If neither reaches a majority alone, the bucket is `MIXED_NO_MAJORITY` — the split may
not be re-merged to manufacture one.

## 6. What must not change

Seeds, horizon, `MASS_FLOOR = 20`, the ≥3-of-5 rule, the strict-majority test, and every bucket
definition in impl-80 §5.3. Any change to those makes the §5a comparison meaningless.

**Two exceptions, both registered above and both before any re-read:** the leaf correction of §3
(which changes the *inputs*, not the arithmetic) and the `OfferScarcity` split of §5d.

The split needs its own justification, because it does touch the family mapping.

It is admissible only because it **subdivides**: no opportunity moves between families, and
`NoOfferAvailable + PricedOut` equals `OfferScarcity` exactly, so the ballots can always be re-read
at the original granularity. **§5a's comparison is defined at that original granularity, and this is
load-bearing.** An earlier draft of this section argued the split was safe because it can only
*withhold* an authorization, never manufacture one — true, and beside the point. §5a asks whether
the bucket *changed*, and a withheld authorization surfaces as `MIXED_NO_MAJORITY`, which is the
landed bucket. So a split-granularity comparison would report `C3RN_BUCKET_CONFIRMED` — authorizing
part 2 — in exactly the case the original classifier calls `OFFER_SCARCITY_DOMINANT`, i.e.
overturned. The conservatism inverts when it feeds a confirmation test.

Hence the two readings are answered separately and neither substitutes for the other:

- **Did the bucket change?** Answered at impl-80's eight-family granularity. This alone decides
  §5a, and therefore whether part 2 is authorized.
- **Is a seller-side reading warranted?** Answered at the split granularity, and only
  `NoOfferAvailable` dominant supports it. This never feeds §5a.

## 7. Stop rule

One refinement, one golden check, one corpus re-run, then stop at the §5a bucket. If §4 lands
`BEHAVIOUR_CHANGED`, the milestone ends there and the re-run does not happen.

## 8. Scope

- `econ/src/agent.rs` — a **new recording-only helper** exposing the already-provisioned predicate
  at `gold == 0`. This is required: the existing `first_unprovided_bid_target_for_money` returns
  `None` immediately for zero gold, and the provisioning logic is private to that module, so
  `society.rs` cannot ask the question without duplicating the algorithm — and a duplicated
  provisioning model is precisely the drift impl-78's one-body rule exists to prevent.
  **`reservation_bid_outcome` itself is NOT modified**; the helper is additive and is called only
  from the recording path, so the quote hot path is untouched (§3).
- `econ/src/society.rs` — the refinement inside `record_bid_outcome` (already recording-gated,
  `society.rs:3398`) and the new sibling field on `TracedBidOutcome`.
- `sim/src/settlement/mod.rs` — `classify_no_bid_leaf` must consume the new flag; without this the
  refinement never reaches `BidOutcomeCounts` and the re-read measures nothing new.
- The test §3 requires, showing the refinement changes labels under recording and changes no
  quote, price or fill without it.

An earlier draft of this section said `agent.rs` is not touched. That was wrong, and it would have
made the registered fix unimplementable as scoped.

`DETECTOR_VERSION` in `sim/tests/saving_allocation_obs.rs` bumps to 2, because the leaf semantics
its counts rest on have changed. The `HOLD` line that suite prints is removed by whichever §5a
outcome lands, since it exists only to flag the qualification this milestone resolves.

No golden or digest update is expected; §4's `BEHAVIOUR_CHANGED` bucket exists precisely so that
needing one ends the milestone rather than being absorbed into it.

## 9. Non-goals

Editing C3R.n's landed result in place. Changing the decision procedure. Selecting a mechanism.
The `N`-is-seed-invariant question (still open, still unexplained, and still its own spec).
