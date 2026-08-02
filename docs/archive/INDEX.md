# Archive — historical specs and findings

These documents are the project's **closed record**: pre-registration specs whose milestone landed,
the findings they produced, one experiment that returned an invalid result, and the superseded
civilization-core layer drafts.

**Nothing here is deleted, and no substantive claim is rewritten** — only repository paths were
updated when files moved. Pre-registration only means something if the original text survives contact
with the result — including when the result was inconvenient, and including when the spec itself
turned out to be the thing that was wrong. Documents later found wrong carry dated correction
banners; superseded drafts carry blocking banners. Neither is an edit to the original argument.

**Two covenants make "archived" honest rather than a euphemism:**

1. **This directory is append-only with stable paths.** Nothing here is renamed, moved again, or
   deleted — ever. That is what lets live code keep citing these documents as evidence: a frozen path
   cannot rot, and a frozen text cannot drift away from the code comments keyed to its section
   numbers.
2. **An archived pre-registration may still be operative evidence.** Roughly twenty of these are
   cited from live Rust source at the decision sites they explain. That is intended, *provided* the
   decision-site comment states the operative contract locally and cites the document as provenance.
   Archived means *closed record*, not *irrelevant*.

**The tripwire that pulls a document back to the root:** a living document or an open backlog item
cites it as an input to work **not yet done**. That is mechanically checkable, and it is why
`docs/impl-wage-labor.md` (C1) sits at the root despite having landed — the RulesetV1 register names
wage labor as the fix for an open release blocker.

## Where to start instead

For *what was learned*, read the living documents, not these:

| Question | Read |
|---|---|
| What did the whole research programme find? | `docs/report-emergence-and-its-limits.md` — the running report, and its **Appendix — milestone index** is the authoritative outcome list |
| Does production survive the producer? | `docs/c3r-keystone.md` — the consolidated C3R arc |
| The public-facing version | `docs/article-conditions-for-emergence.md` |
| What is the game's economy? | `docs/impl-ruleset-v1.md` + `docs/ruleset-v1-register.md` |
| Where is the project going? | `docs/plan-realism-scoreboard.md` (adopted direction + order of work); `docs/spec-civ-core-roadmap.md` and `docs/spec-civ-game-integration.md` for the layer specs, whose *ordering* it supersedes |
| Why does the engine differ from the lab? | `docs/engine-divergence.md` |

## What is in here

- **The G-ladder** (`impl-g0b` … `impl-g8c3`) — the game-engine milestones from the praxsim fork
  through space, production, demography, money, eras, roads, and finance.
- **The S-series and its successors** — the long research arc: specialization, money emergence,
  capital, mortality, land, institutions, and the C3R producer-succession programme.
- **Findings and probes** — `finding-*`, `experiment-*`, and the diagnostic milestones.

- **The superseded civilization-core drafts** — layers C2–C10 (`impl-firm-enterprise`,
  `impl-unified-households`, `impl-factor-income-rent`, `impl-state-fiscal`, `impl-tech-ladder`,
  `impl-credit-cycle`, `impl-multi-settlement-trade`, `impl-classes-mobility`,
  `impl-conflict-political-means`). Each carries a **blocking banner**: `docs/spec-civ-core-roadmap.md`
  records their sequencing as superseded and demotes them to material to be **re-derived**, and **eight
  of the nine** reserve a digest tag in the 23–30 range that landed work now occupies — so building from
  those as written would collide and break determinism. (`impl-classes-mobility` reserves no tag; only
  its sequencing is stale, and its banner says so.) Kept for the layer's *shape*, not its schedule or its
  plumbing. The layer **taxonomy** itself still stands, in the roadmap.

## What is NOT in here

Living documents stay at `docs/` — the constitution and roadmaps, the running report and its
milestone index, the C3R keystone, the public article, the engine-divergence log, the strategic
replan, RulesetV1 and its register, and `docs/impl-wage-labor.md` (C1 — see the tripwire above).

## Two documents worth knowing about

- **`impl-lever-saving-composition.md`** (impl-77 / C3R.l) carries an **ARCHIVED** banner: the
  experiment it pre-registered returned `GRID-INVALID` because a validity check in the spec was
  structurally unable to pass. Its suite is deliberately **not** on master — a known-invalid
  experiment is worth preserving as history and not worth keeping as a regression test. The code is
  at the annotated tag **`archive/c3rl-grid-invalid`**. Its post-hoc `PARTIAL_LIFT` reading is
  **adopted nowhere** and must not be cited as a result.
- **`impl-saving-allocation-obs.md`** carries a correction banner: it *defined* a diagnostic family
  as "the saving bid was never posted **because** higher-ranked wants reserved the gold" — a
  hypothesis name that hardened into a family name and was later measured false. That mislabel
  propagated into published claims; see report **§40** for the correction.

## How things were classified

A document was archived if its milestone has landed, been closed, or been redirected. It was kept if
it is a living reference, ships with the product, or specifies work not yet built — **except** where
the tripwire above pulls a landed document back to the root.

Every reference to a moved file — in other documents **and in Rust source comments**, which this
project uses to cite evidence — was rewritten and verified to resolve. That took **three** commits,
not one, and two sweeps claimed success while defective: the first missed a path wrapped across two
comment lines, a parenthesised bare reference, and citations carrying line numbers after the `.md`,
because the filter matched the wrong part of the search output. A stale backlog item was **closed**
rather than path-patched, its work having already been discharged. Verification now runs over tracked
files only and covers all four reference forms.
