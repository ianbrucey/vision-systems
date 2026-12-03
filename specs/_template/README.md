# specs/_template - Feature spec template

One folder per feature: `specs/<NNN>-<slug>/`. Artifacts are generated in
order; no skipping. See `docs/planning-protocol.md` for the states and
`docs/build-protocol.md` for the lifecycle.

```text
00-brief.md          Strategic brief (goal, claims with binary verdicts,
                     governing decisions, security and audit, evidence,
                     pre-mortem, non-goals, approval)
01-archaeology.md    REUSE / EXTEND / NEW / CONFLICT scan, files-to-touch
                     table, protected files, baseline
02-schema-delta.md   Migrations/fields against the domain model
03-contract.md       Routes, requests, page props, events, authorization
                     rule and audit event for every operation
04-fixtures.json     Canonical scenario plus adversarial cases, before logic
05-ui-mockup.html    Self-contained single-file HTML, desktop and 390px,
                     every role and every state, synthetic data only
05-ui.md             Mockup mapped to React components, deviations recorded
06-plan.md           Atomic tickets, backend-out, each with its verdict
decisions.md         Decision log for the feature ([D]/[P]/[O]/[S])
07-evidence/         Verdict output and approved screenshots
08-retrospective.md  What should change before the next feature
```

Not every feature changes every layer. A no-schema feature marks the schema
delta "none" with reasons. A backend-only feature marks UI artifacts "not
applicable." Files remain present so omissions are explicit rather than
accidental.

The mockup approval gate: Ian approves the mockup (recorded in `05-ui.md`)
**before** `06-plan.md` is written. After approval the mockup is frozen.
