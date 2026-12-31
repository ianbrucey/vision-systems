# Vision Systems - Decision Ledger

**Status:** Living document. Record every decision with its date. A decision
that reverses an earlier one marks the old row [S] superseded and links the
new ID. Never delete or rewrite history.

This ledger carries the decisions that govern the rewrite. The full
per-feature logs stay in the old repo (`/opt/vl-spec013/specs/013-*/decisions.md`,
`specs/015-dashboard-chat-grid/decisions.md`); this file is the summary
that the new repo builds against.

---

## Format

| Date | ID | Decision | Context | Status |
|---|---|---|---|---|
| <YYYY-MM-DD> | <NNN>-D## | <what was decided> | <why> | [D] / [P] / [O] / [S] |

---

## Carried decisions (from the old app, still law)

### Platform and product

| Date | ID | Decision | Status |
|---|---|---|---|
| 2026-11-14 | 013-D01 | The generic platform is named **Vision Systems**; Vision Law becomes its first vertical pack / live deployment, white-labelable per client | [D] |
| 2026-11-14 | 013-D04 | **All 25 themes are kept** (6 original + Regal and matte round + Calm Series + Americana and Earth + Americana Red, White and Blue) | [D] |
| 2026-11-14 | 013-D05 | **Ocean Deep is the default theme** | [D] |
| 2026-11-14 | 013-D06 | The **component list is approved as-is**: tokens, buttons, pills, state chips, bands, stage rail, protocol box, checkpoint card, composer, evidence rows, count tiles | [D] |
| 2026-11-14 | 013-D07 | **Apple-soft motion is a standing convention**: soft, smooth, graceful transitions on a shared ease curve; reduced-motion settings honored | [D] |
| 2026-11-14 | 013-D08 | **Theme token sets only**: every surface renders from a complete theme token set named in the contract; no per-view dark/light variants | [D] |
| 2026-11-14 | 013-D11 | 003-D01 (the landing's dark treatment as a scoped token exception) is **superseded**: dark is no longer an exception, it is theme token sets, Ocean Deep by default | [D] (marks 003-D01 [S]) |
| 2026-11-14 | 013-D13 | **Token rulings** for the three contract tokens the decision mockup never defined: `--radius-sm` = 8px; duration scale `--dur-1` = .18s, `--dur-2` = .45s, `--dur-3` = .65s; `--reading-lh` base = 1.6, with `calm-` and `usa-`/`earth-` prefixed themes overriding to 1.72 | [D] |
| 2026-12-02 | RW-D01 | **Rewrite on Laravel Rust, from zero.** Same schema and concepts (matters, calendars, documents, orgs); new codebase. Supersedes the Nov 22 no-Rust assessment. The old PHP app stays live as reference/fallback until the rewrite proves itself at a phase gate. | [D] |
| 2026-12-02 | RW-D02 | **OpenUI is thesysdev/openui** (openui.com, MIT), the open standard for generative UI, for the rewrite's agent dashboard. wandb/openui is a prototyping tool, not the one. | [D] |
| 2026-12-02 | RW-D03 | **Document-processing decisions:** schema per type as a type layer that grows as new types show up; granularity ladder document → page → section → paragraph/item → sentence/fact only where a fact feeds a computation, with provenance at every level; processing is page-parallel with per-page results and a review queue for bad pages; human post-processing deferred until we get there; Datalab stays the default OCR provider, Mistral OCR 4.1 to be tested on the same real pages. | [D] |
| 2026-12-04 | RW-D04 | **Hosting is the existing server lax (172.235.37.44), not Laravel Cloud.** vision.justicequest.pro is served by Caddy reverse_proxy to 127.0.0.1:3100, where the PHP preview lives. The Rust build takes over port 3100 when it is ready; the domain and Caddy need no change. The agent service stays on 8100 on lax. Supersedes the Phase 0 report's Laravel Cloud recommendation (RW-O03). | [D] |
| 2026-12-04 | RW-D05 | **Build now on the Laravel Rust 0.x beta.** Keep early phases small, move no live data until stable. Re-ask at the Phase 4 gate if stable has not shipped. | [D] |
| 2026-12-04 | RW-D06 | **Phase 2 ships without two-factor authentication and passkeys.** The deferral is explicit (the old app has both). The spike confirms whether they exist in Laravel Rust. | [D] |

### Agent and model

| Date | ID | Decision | Status |
|---|---|---|---|
| 2026-11-21 | 015-D01 | **Runtime: ADK only, no Claude.** The Claude Agent SDK is not used in any runner, baseline, or fallback. No Anthropic key is needed or wanted. | [D] |
| 2026-11-22 | 014-D06 | Specs branch off the running base branch. (In the rewrite: feature branches off `main`.) | [D] |
| 2026-11-22 | 014-D07 | **Sample data only** in fixtures and mockups; no real client or matter material. | [D] |
| 2026-11-23 | RW-M01 | **GLM-4.7 Flash is the live model** for Vision Systems chat (chosen by Ian: "GLM is a lot cheaper"). GLM-5.3-Flash is the tested fallback. Gemini 3.5 Flash is the fallback behind ADK. | [D] |
| 2026-11-29 | RW-M02 | **Walkthrough answers (Ian):** voice in only; transcript only, no original audio kept; visible drag edge + keyboard support first, slide-over later; theme switcher stays in the sidebar for now; stay with GLM, no monthly budget set. | [D] |

### Dashboard

| Date | ID | Decision | Status |
|---|---|---|---|
| 2026-11-21 | 015-D04 | The chat grid is the first surface, not the only one: the today strip, deadlines, matters, activity, and security status stay on the page, reordered below the chat. | [D] |
| 2026-11-21 | 015-D05 | The thread is real or honestly empty: persisted conversation, or the greeting plus a plain hint. No hard-coded sample exchange renders as history. | [D] |
| 2026-11-21 | 015-D06 | The day strip is not duplicated into the chat panel. | [D] |
| 2026-11-22 | 015-D07 | Dashboard work is re-based onto the Spec 013 shell: it composes from the approved components and the 013 token layer. | [D] |
| 2026-11-22 | 015-D12 | Merge waits for the shell. (Superseded in the rewrite by the phase gates: nothing merges without Ian's go-ahead.) | [S] |

### Build discipline

| Date | ID | Decision | Status |
|---|---|---|---|
| 2026-11-22 | RW-B01 | **Justice alone owns the Vision Systems build** (spec, code, tests, verification, deploy). Enoch does not build Vision Systems. Parallelism comes from Justice's own subagents. Task assignment flows through Zuri. Merges stay Ian's act. | [D] |
| 2026-11-22 | RW-B02 | **Brief, then mockup, then Ian's approval, then code.** Mockups render at 390px as well as desktop before Ian sees them. | [D] |
| 2026-11-22 | RW-B03 | Build on `feat/<slug>` branches; builder never approves its own merge; no merge to main without Ian's go-ahead. | [D] |

### Workspace design (Ian, Dec 27, 2026)

| Date | ID | Decision | Status |
|---|---|---|---|
| 2026-12-27 | RW-U01 | **The app is an agent-first workspace, mobile-first.** A chat with Ross navigates everywhere; matters and documents are also browsable. VS Code-like on desktop: activity rail, sidebar, panes side by side. On a phone, one pane at a time. Matters and documents support the Brain and Battle-Sim; they are not the center. Supersedes the single-column, no-sidebar layout rule in `ui-standards.md`. The specific design (`specs/005-agent-workspace`) awaits approval. | [D] |
| 2026-12-28 | RW-U02 | **The product intention governs the direction.** Ian confirmed `docs/product-intention.md` as the direction ("this is the direction we are going"): sections 1-9 become decided; each position in section 10 is still ruled on one at a time, and section 11 stays open until Ian decides. Work that does not move toward the end-state test (a draft Ian can sign, no wrong facts, no wrong case law) is support, not the product. | [D] |
| 2026-12-28 | RW-U03 | **Spec 005 revision 2 is the approved workspace mockup.** Ian approved `specs/005-agent-workspace/05-ui-mockup.html` revision 2 as the vibe: agent-first panes, Ross's activity visible, document original beside extracted text, amber decision cards, phone as one pane with the composer always reachable. The signed-in shell is built to this contract; layout changes need a revised mockup and renewed approval. | [D] |


---

## Superseded (kept so the rewrite does not silently drop a decision)

| Date | ID | What was decided | Superseded by | Status |
|---|---|---|---|---|
| 2026-11-14 | 013-D02 | Refactor in the existing `vision-law` repo on a new branch; no new repo | RW-D01 (Dec 2, 2026: new repo `ianbrucey/vision-systems`, from zero) | [S] |
| 2026-11-22 | - | Assessment: no pivot to Solid 2.0 or Rust; keep Laravel + Livewire + Python/ADK | RW-D01 (Dec 2, 2026) | [S] |
| 2026-11-14 | 013-D12 | Spec 013 suite rule: no failures beyond the named 3 calendaring failures | The new repo starts with an empty baseline; see `docs/testing.md`. The 3 named failures (CalendaringAgendaTest home deadlines; CalendaringRemindersTest recipient resolution; CalendaringRemindersTest idempotency) belong to the old codebase. | [S] |
| 2026-11-18 | 013-D16 | Two spec 003 landing verdict tests superseded by the Spec 013 landing | The old landing no longer exists; the rewrite's landing is Phase 1 | [S] |
| 2026-10-06 | - | Old app build protocol and planning protocol (PHP) | `docs/build-protocol.md` and `docs/planning-protocol.md` in this repo (Dec 3, 2026) | [S] |
| 2026-10-06 | - | Old app product blueprint (Vision Law as the product, Georgia DOT RFI) | `docs/product-blueprint.md` in this repo (Dec 3, 2026) | [S] |
| 2026-10-07 | 003-D01 | The landing's dark treatment as a scoped token exception | 013-D11 | [S] |

Old app final state, for reference: full suite 317 tests, 4 failures, all
pre-existing calendaring (verified on clean HEAD, Nov 29, 2026). That
baseline does not apply to this repo.

---

## Phase 0 gap report (Dec 3, 2026)

The full report is `docs/phase-0-gap-report.md` (merged to main Dec 4, 2026, commit d46a642). It answers RW-O01 to RW-O12. Its recommendations are **proposed** [P] until Ian decides; the [O] rows below stay open until then.

| ID | Recommendation in the report |
|---|---|
| RW-O01 | No blocking gap found. Auth, database, queues, mail, S3 storage, broadcasting, and testing are all in the beta. 2FA and passkeys are unverified, and Laravel has published no missing-features list. |
| RW-O02 | Keep the Python ADK service as a separate service behind the AgentRunner seam. Do not port it in Phase 0. Revisit at the Phase 4 gate. |
| RW-O03 | Laravel Cloud for the Rust app from Phase 1; keep the Python agent service and the old PHP app on lax. Cloud pricing still needs a check. |
| RW-O04 | Build now on the beta, keep early phases small, move no live data until stable. Re-ask at the Phase 4 gate if stable has not shipped. |
| RW-O05 | Inventoried in the report (section 6). Rebuild the same shapes as Rust models; the schema can carry over. Teams are a name, an org, and a member list. |
| RW-O06 | Solved by the framework, not a patch. Axum and Tokio serve requests concurrently, so the single-process deadlock cannot happen the same way. Prove it in spike S5. |
| RW-O07 | Decide when the first component batch lands (Phase 1). Not a Phase 0 blocker. |
| RW-O08 | `cargo test` plus the framework's isolated full-stack tests for Rust; Vitest for the React side, to confirm in spike S8. |
| RW-O09 | Inertia live props plus broadcasting cover the known cases. No persistent-connection surface identified yet. |
| RW-O10 | Vite Plus, per the official install docs. Token wiring is a Phase 1 spike item. |
| RW-O11 | No pgvector in the old app at all. Retrieval today is trigram similarity plus ILIKE. pgvector is a future decision, not a migration need. |
| RW-O12 | Open question, unchanged. Decide before any drafting work. |

### Spike S1 result (Dec 5, 2026) — [P]

**Verdict: PASS.** The Laravel Rust scaffold builds, runs, and serves on lax. S1's deploy target is lax (RW-D04), not Laravel Cloud, so the gap report's Cloud pass bar is superseded for the target: the bar met is app live on lax on a staging port, migrations run, all gates green.

- **What:** `laravel new --rust` (Laravel CLI 0.5.1, Rust 1.100.1, laravel-rust 0.2.0 resolved from the `0.2` requirement), package renamed `vision-systems`, deployed to lax as a release binary under systemd (`vision-rust-s1.service`), staging port 3101, loopback-only. Postgres database `vision_rust_s1` on lax, 3 scaffold migrations, 9 tables. No product features, no auth, no database wiring beyond the scaffold.
- **Evidence:** `cargo test` 2 passed, 0 failed; `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean; `npm run build` green; `GET /` 200 (Inertia Welcome page, laravelVersion 0.2.0); `GET /up` 200; `GET /api/version` 200; built JS asset 200. PHP preview on 3100 still 200; agent service on 8100 and production PHP app on 8201 untouched. The 3100 takeover happens later, only when the Rust build is ready.
- **Docs reviewed:** https://laravel.com/rust/docs (Installation, crawled Dec 5, 2026) and https://laravel.com/rust/docs/deployment (crawled Dec 5, 2026). Scaffold and deploy follow those pages; nothing was guessed from Laravel PHP habit.
- **Finding:** Laravel Rust rejects a request whose Host header does not match `APP_URL` with a bare 400 and no message. The staging `APP_URL` is therefore `http://127.0.0.1:3101`. When the app takes over port 3100 behind Caddy, `APP_URL` becomes `https://vision.justicequest.pro`.
- **Notes:** the first scaffold failed with no space left on the 512M `/tmp` tmpfs; re-ran outside `/tmp`. `cargo test` needs the test role to hold `CREATEDB` (the framework creates a per-test database). The release build took 19 minutes on the VM. The scaffold's `.github/workflows/ci.yml` is not in this branch: the push token lacks the `workflow` scope GitHub requires to create workflow files, so the file is held back on disk (untracked) until Ian grants that scope or adds it himself; all CI gates were run locally and pass.

## Open questions

### Carried from Spec 013 (still open, stop conditions stand)

| ID | Question | Stop condition | Status |
|---|---|---|---|
| 013-O01 | Which layout preset is standard: Standard, Review, or Focus? | The workspace keeps its current arrangement as the standing default; no preset is renamed, removed, or made mandatory until Ian picks. | [O] |
| 013-O02 | Do the light themes ship in the production switcher (Daylight, Matte Sand, Dawn Mist, Parchment, Adobe Dawn)? | Light token sets are defined and completeness-tested, but excluded from the production switcher until Ian decides. | [O] |
| 013-O03 | Is "calm" the house direction (the Calm Series' low-saturation, soft-contrast, looser-reading rules as the default design posture for new surfaces)? | No copy or design rule depends on the answer; new-surface defaults stay Ocean Deep + the approved tokens until decided. | [O] |
| 013-O04 | Do Americana and Earth ship as a named **Heritage** family in the switcher? | Themes are listed individually without a family label until Ian decides. | [O] |
| 013-O05 | The generic landing's public home: its own Vision Systems domain, or a section of the existing site? | The rewrite builds on the existing route of the current site. Any domain change is a separate, later decision. | [O] |
| 013-O06 | Does a user's theme choice persist server-side (across devices), or stay client-side? | Client-side only; no users-table change, no settings write, until Ian decides. If persistence is approved later, it lands as a schema-delta amendment first. | [O] |

### Carried from Spec 015

| ID | Question | Stop condition | Status |
|---|---|---|---|
| 015-O01 | The Spec 013 Ticket 6 shell does not exist yet (full shell restyle). | In the rewrite this becomes the Phase 4 dashboard shell decision: no shell code is invented before its spec. | [O] |
| 015-O02 | Front-desk composer not yet on the approved composer component (missing data hooks for front-desk wiring and the voice recording bar). | The composer stays as-is with behavior unchanged until a component amendment carries the hooks plus a recording-bar slot. | [O] |
| 014-D02 | Tenancy: one org per user versus multi-org membership. | The one-org model stands until Ian decides. | [O] |
| 014-D03 | Memory store: new tables versus reuse, for agentic memory. | Not decided; deferred to the agent-service decision. | [O] |
| 014-D04 | First live model provider (which Gemini model is first live). | Decided in practice by RW-M01 (GLM-4.7 Flash live, Gemini fallback); close formally at Phase 0. | [O] |

### New in the rewrite (Phase 0)

| ID | Question | Status |
|---|---|---|
| RW-O01 | Laravel Rust gap check: auth, teams/orgs, file storage and S3, queues, mail, OCR pipeline, document ingestion, agent service. Which gaps exist? | [O] |
| RW-O02 | Agent service: keep the Python ADK service as-is behind the AgentRunner seam, or port it? Default is keep. | [O] |
| RW-O03 | Hosting: Laravel Cloud (first-party Rust support) or the current servers (lax, jq, vis)? | [D] — decided Dec 4, 2026 as RW-D04: lax, Rust build takes over port 3100. |
| RW-O04 | Beta risk appetite: build on the 0.x beta now, or wait for stable in six to eight weeks? | [D] — decided Dec 4, 2026 as RW-D05: build now on the beta. |
| RW-O05 | What exactly is already built for teams and organizations in the old app? | [O] |
| RW-O06 | The old production limit (Ross cannot list matters live because the single-process preview deadlocks on lookup) gets re-decided in the rewrite rather than patched in the old app. | [O] |
| RW-O07 | React component mapping: the exact directory, naming, and the mapping of each old `<x-ui.*>` / `<x-vs.*>` component to a React component. Decided when the first component batch lands. | [O] |
| RW-O08 | Test tooling: additional Rust harness beyond `cargo test`, and the frontend test runner for the React/Inertia side. | [O] |
| RW-O09 | Livewire replacement: whether any surface needs a Livewire-style persistent connection, and what replaces it. | [O] |
| RW-O10 | Asset pipeline: how Laravel Rust ships assets and how Tailwind tokens are wired. | [O] |
| RW-O11 | pgvector story in the rewrite (extension availability, client crate). | [O] |
| RW-O12 | Drafting repository model: per-org git repositories orchestrated from Rust, or a different shape? See `docs/drafting-architecture.md`. | [O] |

### Still open from the Nov 29 walkthrough

| Question | Status |
|---|---|
| Sidebar preset widths vs collapse only | [O] |
| Menu: full pages vs in-place swaps | [O] |

---

## Old door exemptions (archive)

The old app's UI doors carried recorded exemptions (public landing hero
heading; layout nav drawer; two document-preview toolbar inputs; the Spec
012 Glass/Aurora workspace, front-desk, and dashboard surfaces). They do
not carry over automatically: the views no longer exist. They are the
pattern to follow when a new surface needs an exemption: record it in
`docs/ui-standards.md` with the reason and the date, naming the new
component path. The full list stays in the old repo at
`docs/UI_Standards.md`.
