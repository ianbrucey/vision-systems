# Vision Systems

A generic AI document platform, rebuilt from zero on Laravel Rust. One
engine (ingestion and OCR, a page-anchored document store, a corpus the
platform answers from, a grounded agent that retrieves and cites, document
generation, a human review checkpoint, an audit trail over everything).
Vision Law is the first vertical pack. The agent is Ross.

## Status

**Spike S1 (scaffold and deploy) is done on this branch (`feat/spike-s1`):** the Laravel Rust 0.2.0 scaffold builds, passes all gates, and runs on lax on staging port 3101 (systemd `vision-rust-s1.service`, Postgres `vision_rust_s1`). No product code yet. The Phase 0 gap report is merged on main; see `docs/phase-0-gap-report.md` and the S1 result in `docs/decisions.md`. Nothing merges to main without Ian's go-ahead.

- The rewrite roadmap (phases 0–6): `~/workspace/goals/vision-systems-agent-and-dashboard/files/vision-systems-rewrite-roadmap-2026-12-02.md`
- The old PHP app stays live and untouched as the reference implementation
  (`ianbrucey/vision-law`, on the lax server at `/opt/vision-law`).

## Start here

Read `AGENTS.md` first (mirrored in `CLAUDE.md`), then the docs in `docs/`:

| Doc | What it is |
| --- | --- |
| `docs/product-blueprint.md` | The platform definition; system-level standing law. |
| `docs/decisions.md` | Carried decisions, superseded items, open questions. |
| `docs/build-protocol.md` | Build discipline: brief → archaeology → council artifacts → tickets → review → freeze. |
| `docs/planning-protocol.md` | How a feature moves through the states, and the mockup gate. |
| `docs/style-guide.md` | Tokens, color discipline, typography, state language. |
| `docs/ui-standards.md` | Component inventory and the doors that enforce it. |
| `docs/testing.md` | Testing strategy, quality gates, the suite rule. |
| `docs/drafting-architecture.md` | Stop gate: no drafting tickets until approved. |

Design tokens (verbatim from the Spec 013 authority) live in
`design/tokens.md`. Feature specs live in `specs/<NNN>-<slug>/`, following
the template in `specs/_template/`. The dev journal lives in `dev-journal/`.

## The order of work

Brief, then mockup, then Ian's approval, then code. Mobile-first is a gate
(verify at 390px before Ian sees anything). Work happens on `feat/<slug>`
branches; the builder never approves its own merge; nothing merges to main
without Ian's go-ahead.
