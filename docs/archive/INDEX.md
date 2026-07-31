# Archive — historical specs and findings

These 84 documents are the project's **completed record**: pre-registration specs whose milestone has
landed, the findings they produced, and one experiment that returned an invalid result.

**Nothing here is deleted or rewritten.** Pre-registration only means something if the original text
survives contact with the result — including when the result was inconvenient, and including when the
spec itself turned out to be the thing that was wrong. Several documents here carry dated correction
banners rather than edits.

## Where to start instead

For *what was learned*, read the living documents, not these:

| Question | Read |
|---|---|
| What did the whole research programme find? | `docs/report-emergence-and-its-limits.md` — the running report, and its **Appendix — milestone index** is the authoritative outcome list |
| Does production survive the producer? | `docs/c3r-keystone.md` — the consolidated C3R arc |
| The public-facing version | `docs/article-conditions-for-emergence.md` |
| What is the game's economy? | `docs/impl-ruleset-v1.md` + `docs/ruleset-v1-register.md` |
| Where is the project going? | `docs/spec-civ-core-roadmap.md`, `docs/spec-civ-game-integration.md` |
| Why does the engine differ from the lab? | `docs/engine-divergence.md` |

## What is in here

- **The G-ladder** (`impl-g0b` … `impl-g8c3`) — the game-engine milestones from the praxsim fork
  through space, production, demography, money, eras, roads, and finance.
- **The S-series and its successors** — the long research arc: specialization, money emergence,
  capital, mortality, land, institutions, and the C3R producer-succession programme.
- **Findings and probes** — `finding-*`, `experiment-*`, and the diagnostic milestones.

## What is NOT in here

Living documents stay at `docs/`. So does the **unbuilt forward backlog** — the civilization-core
layers C2–C10 (`impl-firm-enterprise`, `impl-unified-households`, `impl-factor-income-rent`,
`impl-state-fiscal`, `impl-tech-ladder`, `impl-credit-cycle`, `impl-multi-settlement-trade`,
`impl-classes-mobility`, `impl-conflict-political-means`) and
`design-mortal-producer-succession.md`. Those are drafts of work not yet done, not history.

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
it is a living reference, ships with the product, or specifies work not yet built. Every reference to
a moved file — in other documents **and in Rust source comments**, which this project uses to cite
evidence — was rewritten in the same commit, and verified to resolve.
