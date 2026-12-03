# AGENTS.md - Vision Systems

Agent handoff for this repository. Read this first, then the docs in the table below.
This file and `CLAUDE.md` are exact mirrors - update both or neither.

## What Vision Systems is

A generic AI document platform, rebuilt from zero on Laravel Rust. One engine:
ingestion and OCR, a page-anchored document store, a corpus the platform
answers from, a grounded agent that retrieves and cites instead of recalling,
document generation, a human review checkpoint, and an audit trail over
everything. Nothing legal-specific lives in the engine. Vision Law is the
first vertical pack; the platform is white-labelable per client.

The agent is **Ross**. The runtime is swappable behind the AgentRunner seam:
GLM-4.7 Flash live, Gemini 3.5 Flash as fallback, both through ADK/LiteLLM.
No Claude, per Ian's Nov 21, 2026 decision.

> The old PHP app (`ianbrucey/vision-law`, live on the lax server at
> `/opt/vision-law`, preview worktree `/opt/vl-spec013`) is the **reference
> implementation only** - read-only inspiration, not a dependency. Do not
> modify it, and do not copy its structure as architecture. Its specs
> (013, 014, 015) are archived intent; see `docs/decisions.md`.

## Read these first (all in `docs/`)

| Doc | Why |
| --- | --- |
| `product-blueprint.md` | **The contract.** The platform definition; system-level standing law. |
| `decisions.md` | Carried decisions, superseded items, and open questions. |
| `build-protocol.md` | Agent build discipline: planning layers, feature lifecycle, gates, swarm controls. [D] is law; [O] stops work. |
| `planning-protocol.md` | How features move: brief → archaeology → council artifacts → plan → execution → freeze. |
| `style-guide.md` | The visual system: tokens, color discipline, typography, state language. |
| `ui-standards.md` | UI/UX standards and component doors for every screen. |
| `testing.md` | Testing strategy, quality gates, and the suite rule. |
| `drafting-architecture.md` | **Stop gate - does not exist yet.** No drafting tickets until it is approved. |

The rewrite roadmap (phases 0–6, what carries over, Ian's and Justice's
action items) lives outside this repo at
`~/workspace/goals/vision-systems-agent-and-dashboard/files/vision-systems-rewrite-roadmap-2026-12-02.md`.

## Non-negotiables (get these wrong and nothing else matters)

- **Matter is the central object.** Every document, deadline, retention rule,
  and share attaches to a matter. There is no orphaned legal content.
- **Authorization is matter-level and role-based, enforced ONLY server-side.**
  Nothing client-side ever gates data. One policy layer; access =
  f(role, organization, matter relationship).
- **Every sensitive read/write writes an append-only AuditEvent - denials audited too.**
  The audit log is append-only and written only through one audit logger.
- **Traceability is the design law.** Every agent answer is grounded in
  retrieved material with its source. Gaps are noted, never papered over.
  Confidence is stated in plain-language bands. Numbers are never invented.
- **Drafting follows the git working-copy pattern.** The agent drafts on a
  branch; a human merge is the approval event. Filed/sent versions are tagged.
- **Retention policies and legal holds are enforced by the system.** Disposition
  requires authorization **and** an audit event; an active hold blocks disposition.

## Decision tags

Every standing doc tags claims **[D]** decided / **[P]** proposed / **[O]** open.
- **[D]** is law - buildable.
- **[P]** is reviewable, not implementation authority.
- **[O]** is an open question. **Never guess on [O]** - record it as an open
  question; work depending on it stops or explicitly defers it.
- Record every decision with its date.

## Stack (decided)

Laravel Rust (first beta Dec 1, 2026; Axum + Tokio; single binary) ·
Inertia + React + TypeScript + Tailwind (no Blade) · PostgreSQL ·
`cargo test` · `cargo clippy` · `cargo fmt` · OpenUI (thesysdev/openui) for
generative UI in the agent dashboard · Python ADK agent service kept behind
the AgentRunner seam until a port is justified (Phase 0 decision).
Migrations are forward-only in the beta. CI runs the Rust toolchain gates
plus the frontend build and tests.

## Working rules

- **Features follow `docs/planning-protocol.md`.** No code before the brief
  is approved. **Brief, then mockup, then Ian's approval, then code**, in
  that order.
- **Tests ship with every feature.** `cargo test` green before a task is
  done; **never weaken or skip an assertion to get green** - fix the cause,
  or update the decision doc first, then the test.
- **Search official version-matched docs before building complex framework
  features.** For anything beyond plain CRUD (policies and gates, queues,
  storage and signed URLs, auth, notifications, the agent service), read the
  Laravel Rust docs first and cite the URL. Never code framework APIs from
  memory. Laravel Rust is in beta: if a capability is unverified, say so in
  the doc and stop; do not state it as fact.
- **Mobile-first is a gate.** Every screen is verified at 390px as well as
  desktop before Ian sees it.
- **No developer or meta text in user-facing surfaces.**
- **Keep the dev journal** (`dev-journal/`): `bug-fixes/` (symptom → root
  cause → fix → the recurrence guard), `domain-knowledge/` (topic-named),
  `progress/` (done / in progress / next / decisions). Scan it before
  starting work.
- Work happens in `feat/<slug>` branches. The builder never approves its own
  merge. **No merge to main without Ian's go-ahead; merges stay Ian's act.**
- Task assignment flows through Zuri. Ian decides.
