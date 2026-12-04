# Vision Systems, Phase 0 Gap Report

**Date:** December 3, 2026
**Status:** Research and written report only. No product code. Branch `feat/phase-0-gap-report`, nothing merged to main.
**Purpose:** Answer the twelve Phase 0 open questions (RW-O01 to RW-O12 in `docs/decisions.md`) with checked facts, so Ian can approve or redirect Phase 1.

## How to read this report

- **Verified** means checked against an official source named in the Sources section, or against the old codebase on the lax server (read-only) on Dec 3, 2026.
- **Unverified** means no source I checked confirms it. It is written as an open question, not as a fact. The spike plan in section 8 is built to close the unverified items that matter.
- Prices and version numbers are list figures as of Dec 3, 2026. Re-check them before any billing decision.
- No em dashes are used in this report, per Ian's standing rule.

## 1. Executive summary

The rewrite is buildable on Laravel Rust today, with three honest caveats: the framework is a 0.1 beta with no published list of what is missing, two-factor authentication and passkeys are unconfirmed in the Rust auth set, and there is no teams starter kit, so teams are hand-built domain models (which is fine, because the old app's teams are simple).

| # | Question | Recommendation |
| --- | --- | --- |
| RW-O01 | Laravel Rust gaps | No blocking gap found for what Vision Systems needs. Auth, database, queues, mail, storage (S3), broadcasting, and testing are all in the beta. 2FA and passkeys are unverified, and there is no published missing-features list. |
| RW-O02 | Agent service: keep Python or port to Rust | Keep the Python ADK service as a separate service behind the AgentRunner seam. A port has no justification yet. |
| RW-O03 | Hosting | Laravel Cloud for the Rust app from Phase 1, keep the Python agent service and the old PHP app on lax until the rewrite proves itself. Cloud pricing still needs a check. |
| RW-O04 | Beta risk appetite | Build now on the beta, but keep Phase 1 small (landing only) and move no live data until stable. |
| RW-O05 | Teams and organizations inventory | Fully inventoried (section 5). Rebuild the same shapes as Rust models; the schema can carry over. |
| RW-O06 | Matters deadlock | Solved by the framework, not by a patch. Axum and Tokio serve many requests concurrently, so the single-process deadlock cannot happen the same way. |
| RW-O07 | React component mapping | Decide when the first component batch lands (Phase 1). Not a Phase 0 blocker. |
| RW-O08 | Test tooling | `cargo test` plus the framework's isolated full-stack tests for Rust; Vitest for the React side (to confirm in the spike). |
| RW-O09 | Livewire replacement | Inertia live props plus broadcasting cover the known cases. No persistent-connection surface is identified yet. |
| RW-O10 | Asset pipeline | Vite Plus, per the official install docs. Token wiring is a Phase 1 spike item. |
| RW-O11 | pgvector story | No pgvector in the old app at all. Retrieval today is trigram similarity plus ILIKE. pgvector is a future decision, not a migration need. |
| RW-O12 | Drafting repository model | Open question, unchanged. Per-org git repos orchestrated from Rust, or a different shape, to be decided before any drafting work. |

The bottom line for Ian: Phase 0 exits clean. The spike plan in section 8 is the next step, and it is small on purpose.

## 2. Laravel Rust gaps

Checked against the official Laravel Rust documentation (laravel.com/rust/docs, crawled Dec 3, 2026), the launch announcement (Dec 1, 2026), and the Laravel Cloud quickstart. The framework is version 0.1, in beta, and the install docs warn that releases before 1.0 may include breaking changes to APIs and configuration.

### 2.1 What the beta ships (verified)

| Capability | Laravel Rust beta | What Vision Systems needs | Verdict |
| --- | --- | --- | --- |
| Routing, middleware, sessions | Async handlers, middleware, route model binding, typed URLs checked at compile time | All routes and the matter-scoped access checks | Covered |
| Authentication | Login, registration, email verification built in; OAuth with Google, GitHub, Microsoft | Phase 2 login and invite-only registration | Covered for the basics |
| Authorization | Expressive policies; every input struct must declare who may submit it or the code does not compile | Matter-level, role-based, server-side-only authorization | Covered, and stronger than PHP by construction |
| Models and ORM | Typed structs, relationships, eager loading by design (no silent lazy loading), typed JSON and enum columns, embedded value objects | Matters, documents, orgs, teams, audit events | Covered |
| Migrations | Rust files compiled into the binary; schema builder for Postgres, MySQL, SQLite; raw SQL available; `migrate:fresh` for local rebuilds | Full old schema port | Covered, with the forward-only rule (see 2.2) |
| Queues | Database, Redis, Amazon SQS, and Laravel Cloud managed queues; retries, chains, batches, scheduler | OCR jobs, text extraction, reminders | Covered, and better than the old database-only queue |
| Durable workflows | Multi-day workflows as a single async function, surviving deploys and restarts | Long document-processing runs, reminders | New capability, not in the old app |
| Mail | Typed mailables, Resend and Amazon SES transports, failover, attachments, log mailer for dev | Invitations, reminders, notifications | Covered |
| Notifications | Email, SMS, Slack from one class | Reminder deliveries | Covered |
| File storage | Local and S3-compatible disks behind one API | Document blobs, uploads | Covered |
| Cache | In-memory, database, Redis drivers | Sessions, view counts, throttling | Covered |
| Broadcasting | Events over WebSockets; a Reverb-compatible WebSocket server written in Rust; Laravel Echo `useEcho` React hook | Live props, chat updates, review queue updates | Covered |
| Inertia | Full support for React, Vue, Svelte, including SSR, deferred props, live props, prefetching, polling, flash data | The whole frontend | Covered |
| Testing | Isolated full-stack tests (`#[laravel::test]` boots an in-memory app, cache, and controllable clock), fakes, parallel runs | The suite rule (green from the first commit) | Covered |
| Validation | Typed input structs with rules as attributes; validation runs before the handler | Every form and API input | Covered |
| Observability | Automatic OpenTelemetry traces for requests, queries, cache, HTTP calls, jobs, commands | Debugging the agent and pipeline | Covered |
| Frontend | Inertia plus React, TypeScript, Tailwind, Vite Plus; `npm run check` for formatting, lint, and types | The React dashboard | Covered |
| Requirements | Rust 1.99 or later, Node.js LTS, Git; Postgres default, SQLite and MySQL by feature flag | Dev and deploy toolchains | Covered |

### 2.2 Migrations are forward-only (verified)

The official migrations guide states it plainly: there is no `down` function or rollback command. A schema change to a table that already exists is made by writing a new forward migration, for example dropping a column added earlier. Once a migration has run in a shared or production environment, never edit or rename it, because an edited migration will not run again and a renamed one will run a second time. Locally, before launch, a migration may be edited and the database rebuilt with `migrate:fresh`.

What this means in practice for the rewrite:

- The old app has about 60 migrations, several of which alter tables created earlier. The rewrite should not port them one by one. It should write one clean set of create-table migrations for the target schema, then use forward-only migrations for every change after that.
- The old app's append-only audit trigger and any Postgres extensions (see 2.4) must be created with raw SQL inside a migration, which the guide explicitly supports (`db::query`, `tx.driver()` branching for engine-specific SQL).
- The `migrations` table records each migration by filename, so the ported schema must keep filenames stable once they run anywhere shared.

### 2.3 What is missing or unconfirmed

**No published gap list.** Laravel says the beta is at near feature parity with Laravel PHP and the small remaining gaps will be closed in the coming weeks, but as of Dec 3, 2026 no list of the missing pieces has been published. That is the single largest unknown in this report. The spike plan is designed to hit every capability Vision Systems needs, so a gap shows up in the spike instead of in Phase 3.

**Two-factor authentication and passkeys: unverified.** The old app has both: TOTP two-factor authentication through Fortify (the User model carries `two_factor_secret` and `two_factor_recovery_codes`) and WebAuthn passkeys (a `webauthn_credentials` table exists). The Laravel Rust launch materials I checked list login, registration, email verification, and social login, and a third-party auth guide mentions API tokens, but I found no official confirmation of 2FA or passkeys in Laravel Rust. Recommendation: treat them as deferred. Phase 2 ships login plus invite-only registration without 2FA or passkeys, and the spike confirms whether they exist or need to be built. Ian decides whether that deferral is acceptable, since 2FA is a real security feature in the old app, not a nice-to-have.

**No teams starter kit.** Laravel PHP 13 has first-party starter kits with an opt-in Teams feature, but that is PHP. In Laravel Rust there is no Jetstream or teams kit announced. Teams must be built as ordinary domain models. That is not a blocker (section 5 shows the old teams are simple), but it is real work in Phase 3, not free scaffolding.

**No Sanctum equivalent confirmed by name.** The old app shows no Sanctum installation in the files I checked; its API auth is a shared internal token for the agent service. A third-party Laravel Rust auth guide mentions API tokens, but I did not verify a first-party token system in the official docs. The spike must confirm how the Rust app issues tokens for the agent service, or the agent service keeps its existing token check unchanged (recommended, since the service is kept as-is).

**Ecosystem packages: unverified.** The old app uses permission tables (roles and permissions) for its authorization layer. Laravel Rust ships policies in the framework, but I did not verify a first-party or community roles package for Rust. The spike should confirm the approach is policies plus the app's own role tables, which is likely, but it is not confirmed yet.

### 2.4 Database specifics the rewrite must carry

- **Postgres is the default and the right choice.** The old app is Postgres. The Rust framework defaults to Postgres and the schema builder covers it.
- **Trigram search must be recreated with raw SQL.** The old retrieval path (`DocumentQueryService`) uses Postgres trigram similarity (`pg_trgm`) plus ILIKE fallback. `pg_trgm` is a Postgres extension, not something the schema builder creates. A migration must run `CREATE EXTENSION IF NOT EXISTS pg_trgm` and create the trigram indexes with raw SQL. This is supported (raw SQL in migrations is documented), and it is a spike item (S7).
- **JSONB is available as typed JSON columns.** The old `organizations.settings` column is JSONB, and the framework has a typed JSON column type.
- **UUID primary keys are available.** The old tables use UUIDs with `gen_random_uuid()` defaults. The schema builder supports UUID columns; the exact default expression is a spike detail, not a risk.
- **The append-only audit trigger must be recreated with raw SQL.** The old app enforces append-only audit events with a database trigger. That is a Postgres function and trigger, created by raw SQL in a migration, plus the application rule that audit writes go through one logger. Nothing in the framework replaces it, and nothing prevents it either.

## 3. OpenUI evaluation (thesysdev/openui)

Verified against openui.com/docs (crawled Dec 3, 2026), the thesysdev/openui repository as described in secondary coverage, and the OpenUI integrations page.

### 3.1 What it is

OpenUI is an open source generative UI framework from Thesys Inc., published in the thesysdev/openui repository under the MIT license. The model answers with live, interactive UI built from the app's own component library, instead of only text. The center of it is OpenUI Lang, a compact, line-oriented, streaming-first language for model-generated UI. The pipeline has four parts:

1. **Library:** components defined with Zod schemas plus React renderers (`defineComponent`). This is the contract between the app and the model. It constrains what the model can generate.
2. **Prompt generator:** `library.prompt()` turns the library into system prompt instructions with syntax rules and component signatures.
3. **Parser:** parses OpenUI Lang line by line as it streams, into a typed element tree, validating against the library's JSON Schema.
4. **Renderer:** the `<Renderer />` React component maps parsed elements to the app's React components, rendering progressively as the stream arrives.

Rendering is safe by default in the sense that matters here: the model can only use components the app registered, and no generated code is executed, so the design system stays in control. That fits the traceability design law, because the UI the agent produces is bounded by the library, not freeform code.

### 3.2 The packages and their maturity

| Package | Purpose | Version noted Dec 3, 2026 |
| --- | --- | --- |
| `@openuidev/react-lang` | Core: defineComponent, createLibrary, Renderer, parser, prompt generation | 1.1.1 (Nov 12, 2026) |
| `@openuidev/react-headless` | Streaming adapters and chat state | 0.18.8 (Nov 12, 2026) |
| `@openuidev/react-ui` | Prebuilt layouts and UI libraries | 0.18.8 (Nov 12, 2026) |
| `@openuidev/server` | Server helpers | 0.4.2 (Nov 12, 2026) |
| `@openuidev/dashboard-library` | Dashboard components | 1.0.0 (Nov 12, 2026) |
| `@openuidev/cli` | App scaffolding | Current |

Notes: OpenUI Lang 1.0 added custom functions, custom actions, `library.extend`, and a message format. The Vue, Svelte, and Angular runtimes stay on 0.4, and the 1.0 language features need the React renderer for now. That is fine for Vision Systems, because the rewrite's frontend is React. The repository is reported at about 8,800 stars, with releases in November 2026, so it is actively maintained, not abandoned. It is still pre-1.0 in most packages, so API changes are possible. Thesys also runs managed services (OpenUI Gateway, Autofix API, monitoring) on paid plans; the open source framework itself is free with no usage limits from OpenUI.

### 3.3 Token savings claim

The project reports that OpenUI Lang uses up to 67 percent fewer tokens than equivalent JSON, measured with `tiktoken` across seven UI scenarios against Vercel json-render and Thesys C1 JSON output, with the methodology published in the repository's `benchmarks/` folder. Treat that as the project's own benchmark, not an independent finding. The honest version: OpenUI Lang is more compact than JSON by design (line-oriented, no repeated keys), so it should cost less per answer and stream faster, but the real number on Vision Systems answers has to be measured in the spike (S6). Even a 30 percent saving would matter at volume, because the dashboard is the highest-traffic surface.

### 3.4 How it talks to the agent (ADK compatibility)

The OpenUI integrations page lists Google ADK as a supported agent framework, with an example of a Google ADK TypeScript agent streaming OpenUI Lang to a Next.js client. There is also a community example (ksachdeva/adk-openui-example, June 2026) showing Google ADK with OpenUI through the ag-ui protocol, using an `ag-ui-adk` translation layer.

For Vision Systems, the simple path is better than the protocol path. The React `Renderer` takes response text and renders it. The Python agent does not need a protocol bridge to produce that text: its system prompt includes the library prompt, and it streams OpenUI Lang as its answer. The Rust app passes the stream through to the React page, and the Renderer parses and renders it. `Query()` and `Mutation()` in OpenUI Lang let generated UI call back into the app's tools at runtime (for example, a table that loads matter data, or a form that files something), with the `toolProvider` prop handling those calls. That is the mechanism for the dashboard's live UI: the agent answers with a component, and the component's data comes from a real tool call, not from text the model invented. That is exactly the traceability law applied to UI.

Two things to prove in the spike:

- **GLM-4.7 Flash must follow OpenUI Lang reliably.** The model is cheaper than Gemini, but a compact DSL is a strict syntax, and a small model can produce malformed output more often. The Renderer reports errors (`parse-failed`, `unknown-component`, and others), so failures are visible, but the spike must measure the failure rate on real dashboard questions, and compare GLM-4.7 Flash with Gemini 3.5 Flash on the same prompts.
- **The library must be small at first.** The prompt generator turns the whole library into system prompt text, so a large library costs tokens on every turn. Start with five or six components (a table, a card, a chart, a form, a matter summary, a deadline list), measure, then grow.

### 3.5 Risks

- Pre-1.0 packages: API changes are possible. Mitigation: pin versions, keep the OpenUI surface behind a thin wrapper in the app so a package change touches one place.
- The Vue, Svelte, and Angular runtimes lag React. Not a risk for this rewrite, but it means the React renderer is the only first-class path, which is the path we are on anyway.
- Thesys is a venture-backed company with paid managed services next to the open source project. The MIT license protects the code, but the project's direction follows Thesys. Mitigation: the framework is small and the app's dependency on it is narrow (a library definition plus a Renderer). If OpenUI were abandoned, the fallback is plain text plus hand-built components, which is what the dashboard does today.
- Model conformance risk (above) is the real one, and it is a spike question, not a reason to reject OpenUI now.

### 3.6 What a first spike looks like (S6, detailed in section 8)

Scaffold a throwaway React page inside a Laravel Rust app, install `@openuidev/react-lang`, define a library with three components (a matters table, a deadline card, a simple chart), generate the system prompt, feed it to GLM-4.7 Flash through the existing Python agent service with a fixed test question, stream the answer into the Renderer, and record whether it renders, whether it parses cleanly, how many tokens it used versus the same answer as JSON, and whether a `Query()` tool call returns real data. Pass is three clean renders out of three test questions, with no invented numbers in the rendered UI.

## 4. Agent-service decision

**Recommendation: keep the Python ADK service as a separate service behind the AgentRunner seam. Do not port it to Rust in Phase 0.**

### 4.1 What the service is today (verified on lax, Dec 3, 2026)

About 1,000 lines of Python in `/opt/vision-law/agent-service/`: `app.py` (173 lines, the HTTP server), `runners.py` (581 lines, the ADK runners), `tools.py` (58 lines), `config.py` (69 lines), plus a smoke test. It runs as a systemd service on 127.0.0.1:8100, token-gated, behind the AgentRunner interface in the PHP app. The environment carries the runner selection and both model paths (runner name, GLM model and API base, Gemini model and key, the internal callback URL, and the internal token). Production runs GLM-4.7 Flash through LiteLLM against the Z.ai OpenAI-compatible API, with Gemini 3.5 Flash as the ADK fallback. The runner code includes the thinking-disabled setting, because with thinking on, GLM streams its reasoning as visible text.

### 4.2 Is there a Rust ADK?

There is no official Google ADK for Rust. Google's ADK ships for Python, Java, Go, and TypeScript. There is a community project, ADK-Rust (zavora-ai/adk-rust, crates `adk-rust`, `adk-agent`, `adk-model`, and others), which reports version 3.0.0 and over one million total crates.io downloads across its workspace crates as of late November 2026, with Gemini, OpenAI, and OpenAI-compatible providers, plus workflow agents, sessions, and tools. It is not Google's ADK, and it is not the framework the current service is built on. A port would therefore be a rewrite onto a different framework, not a translation, and it would need its own verification of every behavior the current service has already proven live (streaming, the final-event duplication fix, the thinking leak fix, the Gemini fallback, the tool callbacks).

There is also no LiteLLM in Rust. LiteLLM is a Python library. A Rust agent would call the Z.ai OpenAI-compatible API directly with an HTTP client, or through the community ADK's OpenAI-compatible provider. That is doable, but it is new code on a new framework, replacing working code.

### 4.3 The case for keeping Python

- It works, live, today, on the model Ian chose for cost. The GLM path and the Gemini fallback are both verified in production.
- The AgentRunner seam already exists for exactly this: the runtime is swappable, and the app talks to the service over HTTP with a token. Keeping it costs nothing in architecture.
- The port would be the largest single risk in the rewrite for no product gain. The agent's behavior would not improve; only its language would change.
- The service is small and isolated. It can be ported later, on its own, if a reason appears (for example, if the deployment story demands one binary and one process, or if the community ADK matures into something the team wants to standardize on).

### 4.4 The case for porting, stated fairly

- One language and one binary for the whole system, which simplifies deploys and debugging.
- Rust's type system and async runtime would remove a whole class of Python runtime errors.
- The community ADK is actively maintained and already supports the providers Vision Systems uses.

None of these is a reason to port now. They are reasons to revisit the decision at the Phase 4 gate, when the dashboard is being built and the agent's real load is known. The decision record should carry a revisit date, not a permanent verdict.

### 4.5 The matters-deadlock re-decision (RW-O06)

The old problem: Ross cannot list matters live, because the preview runs on a single `php artisan serve` process. A live turn calls the agent service, the agent service calls back into the app to run `list_my_matters`, and the single process is already busy holding the original request, so the callback waits forever and times out. The planned fix was a multi-worker PHP setup.

In the rewrite this problem does not exist in the same form, and no patch is needed. Laravel Rust is built on Axum and Tokio, and the launch announcement states the point directly: a handful of threads can serve thousands of concurrent requests, and a request waiting on a database query, a webhook, or a long-running AI API call never holds up the rest. The agent callback is an ordinary HTTP request arriving while the original chat request is still awaiting the agent's answer, and the Tokio runtime serves it on another task. The deadlock was an artifact of a single-process development server, not a flaw in the agent design. Two conditions still apply, and the spike proves them (S5): the agent service stays a separate process (it already is), and the Rust app must not serialize chat turns through a single lock or a single-worker configuration. Neither is hard, but both are worth a regression test, not an assumption.

## 5. Hosting

**Recommendation: Laravel Cloud for the Rust app from Phase 1; keep the Python agent service and the old PHP app on lax until the rewrite proves itself.**

### 5.1 Laravel Cloud for Rust (verified)

Laravel Cloud is now first-party for Laravel Rust. The quickstart (updated Dec 2, 2026) walks through the exact deploy: Cloud detects a Laravel Rust app from the `laravel-rust` dependency in `Cargo.toml`, generates an `APP_KEY`, pre-fills the build command (`npm ci`, `npm run build`, `cargo build --release`), runs the binary from `/var/www/bin/<app>`, attaches a Serverless Postgres database (setting `DATABASE_URL`), and enables a deploy command that runs migrations (`<app> migrate --force`). Managed queues scale workers with the backlog for Laravel Rust apps, and only Laravel Rust (among Rust frameworks on Cloud) works with managed queues. Scale to zero is supported, with a median restore from sleep of 154ms for Laravel Rust in Laravel's benchmark. Preview environments spin up per pull request and tear down on merge. Nine regions are available. Build commands must complete within 15 minutes, and Cloud caches downloaded crates and compiled dependencies between builds of the same environment, so later builds recompile only what changed. The median cold build is about 3 minutes, against 27 seconds for PHP, which is the price of the compile-time checking.

### 5.2 The current servers

The lax server (172.235.37.44) hosts the old PHP app, the preview worktree, the agent service, and other apps. A Rust binary deploy there is simple in shape: copy one binary, run it under systemd, run migrations, point a reverse proxy at it. That is genuinely easy, and it keeps everything Ian already pays for in one place. What it does not give: managed queues, managed Postgres, scale to zero, preview environments per pull request, or anyone else watching the infrastructure. The ops burden stays with Justice, and the server is shared with other apps, so a bad deploy can affect more than Vision Systems.

### 5.3 The call

Cloud wins for the Rust app because it is the deployment Laravel tests the framework against, it removes the queue and database ops, and the preview environment per pull request matches the branch-and-merge discipline in `docs/build-protocol.md`. Lax keeps the Python agent service (it already runs there, and it does not need Cloud) and the old PHP app (the fallback must stay up until a phase gate says otherwise). The two hosts talk over HTTPS with the same internal token the agent service already uses.

Two things Ian must decide or do: Laravel Cloud needs an account and a payment method under Ian's control (only he can do that), and Cloud pricing was not verified for this report, so the cost comparison against the current servers is still open. The spike (S1) deploys a scaffold app to Cloud, which produces a real bill or a real free-tier reading before Phase 1 commits to it.

## 6. Teams and organizations inventory (RW-O05)

Checked against the old codebase on lax, Dec 3, 2026. The old app's model is small, complete, and worth carrying over as-is.

### 6.1 What exists

| Table | Shape | Notes |
| --- | --- | --- |
| `organizations` | UUID id, name, unique slug, JSONB `settings`, timestamps | The tenant. Has users, teams, matters, invitations. |
| `users` | Belongs to one organization (`org_id`); belongs to many teams through `team_user` | One-org-per-user model (014-D02). This is the standing rule until Ian decides multi-org. |
| `teams` | UUID id, `org_id`, name, unique per org | A team is a named group inside one org. No team-level roles, no team settings, no team hierarchy. |
| `team_user` | `team_id`, `user_id`, `created_at`, composite primary key | Membership only. No role on the pivot. |
| `invitations` | Belongs to an organization, has an inviter, optionally belongs to a matter | Invite-only registration. Invitations can be org-scoped or matter-scoped. |
| `roles`, `permissions` | Permission tables (Spatie-style role and permission tables) | Roles and permissions are separate from teams. A user's capabilities come from roles and from matter grants, not from team membership. |
| `matter_grants`, `document_grants` | Per-matter and per-document access grants | Matter-level authorization is grant-based, enforced server-side. |

There is also a well-known system organization (UUID all zeros, named System) that owns audit events no real org can be attributed to, such as login failures for unknown emails. It is never listed and never assignable to users. The rewrite must recreate it, because audit events without an org would otherwise have nowhere to go.

### 6.2 What this means for Phase 3

- **Rebuild, do not reuse.** The old tables live in the old app's Postgres database, and the rewrite starts with a fresh database. The shapes should be rebuilt as Rust models with the same table names and columns where possible, so that a later data migration is a copy, not a redesign. The schema is small enough that this is a few days of work, not a project.
- **Teams are simpler than the name suggests.** A team is a name, an org, and a member list. There are no team roles, no team admins, no nested teams. If Ian wants team roles later, that is a new feature, not something the old app had.
- **The authorization model is the part that matters.** Roles, permissions, matter grants, and document grants are where the real rules live, and they are separate from teams. Phase 3 must port those rules, not just the tables. The policy layer in Laravel Rust is the natural home for them.
- **The one-org model stands.** A user belongs to one organization. Multi-org membership is an open question (014-D02) and is not decided by this report. Nothing in Phase 3 should assume multi-org.
- **Invite-only registration carries over.** The Phase 2 gate already says to confirm the registration rule with Ian and not to reopen registration by default. The invitation model above is what Phase 2 implements.

## 7. Beta risk

Betting the rewrite on a 0.1 beta has a real cost, and it should be named plainly.

**What could go wrong:**

- Laravel slips the stable date past the planned six to eight weeks, and the rewrite builds longer on a moving target.
- A pre-1.0 release breaks an API the rewrite depends on, and a phase's work has to be redone. The install docs warn this can happen.
- A gap Laravel has not listed yet turns out to matter (for example, a missing auth feature or a storage edge case), and the rewrite has to work around it or wait.
- The ecosystem stays thin: few community packages for Rust, so more code is hand-written than in PHP.

**What limits the damage:**

- The old PHP app stays live as the reference and the fallback until a phase gate says otherwise. Nothing is switched off, and no live data moves until a gate approves it.
- The rewrite is phased, and Phase 1 is a landing page. If a breaking change lands, the rework is days, not months, because the surface is small.
- The crate version is pinned in `Cargo.lock`, and the framework bundles version-matched docs in the crate, so the code the agent writes is checked against the version actually installed.
- The framework is MIT licensed and from Laravel itself, not a third party. Abandonment is unlikely, and the code is forkable if it ever happened.

**Recommendation:** build now, but keep the early phases small and do not move live data until stable. If Laravel has not shipped stable by the Phase 4 gate (the dashboard, the first phase with real user data flowing through it), Ian should be asked again whether to proceed on the beta or pause. That is a named checkpoint, not an open-ended bet.

## 8. Phase 0 spike plan

The smallest experiments that retire the biggest risks, in order. Each spike is a throwaway or a branch, not product code, and each has a binary pass or fail. Do them in order, because each one assumes the one before it.

| # | Spike | What it proves | Pass | Fail means |
| --- | --- | --- | --- | --- |
| S1 | Scaffold and deploy | `laravel new --rust`, run locally, deploy the welcome page to Laravel Cloud, run migrations, read the first bill or free-tier usage | App live on Cloud with Postgres attached, migrations run, deploy under 15 minutes | Hosting decision changes, or the deploy model is not as documented |
| S2 | Auth and invite-only registration | Login, registration closed to invite only, email verification, password reset, session handling | A user can register only with a valid invitation, log in, and stay logged in; an uninvited registration is rejected | Auth gap found, or the invite rule cannot be enforced in the framework |
| S3 | Teams, orgs, policies, audit | Organization, team, and user models; matter-level policy; one append-only audit event written through the logger | A user outside an org cannot read its matters (denied and audited); a team member can read what their grants allow | Authorization model cannot be expressed, or audit cannot be made append-only |
| S4 | Storage, queues, OCR | S3-compatible upload, chunked upload, a queue job that calls the OCR provider, per-page results stored | A multi-page document uploads, queues, OCRs, and stores per-page text; a failed page is flagged, not lost | Storage, queue, or OCR integration gap |
| S5 | Agent service and the deadlock | Rust app streams a chat turn through the kept Python agent service; the agent calls back into the Rust app to list matters while the turn is open | The turn completes and the matter list returns, with no timeout, under concurrent load | The callback pattern fails, or the service contract must change |
| S6 | OpenUI render | A three-component library, GLM-4.7 Flash answering in OpenUI Lang, streamed into the Renderer, plus one `Query()` tool call | Three out of three test questions render cleanly, with no invented numbers, and the tool call returns real data; token count recorded versus JSON | Model conformance too low (then test Gemini 3.5 Flash on the same prompts before deciding) |
| S7 | Schema port | The old schema recreated as Rust migrations, including `pg_trgm`, the audit trigger, UUID defaults, and JSONB | All old tables exist, the trigram query returns the same results as the old app on a fixture set, and the audit trigger rejects a direct update | A schema feature cannot be expressed, or the trigger cannot be enforced |
| S8 | Test and deploy gates | `cargo test`, `cargo clippy`, `cargo fmt`, the frontend check, and a CI run on the branch | All gates green from the first commit; the suite rule holds with an empty baseline | Tooling gap, or a gate cannot run in CI |

After S1 through S8, Phase 0 exits with a short addendum to this report recording the results. If any spike fails, the addendum says so, names the fallback, and Ian decides whether to proceed, work around, or wait.

## 9. Decisions needed from Ian

These are the calls only Ian can make, in the order they block work:

1. **Beta appetite:** build now on the 0.1 beta with small early phases, or wait for stable in six to eight weeks? Recommendation: build now.
2. **Hosting:** Laravel Cloud for the Rust app, with lax keeping the agent service and the old app? Recommendation: yes, pending the S1 bill check.
3. **Two-factor and passkeys:** accept that Phase 2 ships without them while the spike confirms whether they exist in Laravel Rust? Recommendation: accept the deferral, but say so explicitly, because the old app has both.
4. **Cloud account:** only Ian can create the Laravel Cloud account and payment method. Needed before S1 can deploy.
5. **Phase 1 go-ahead:** approve the spike plan and the landing page as the first build, after this report.

## 10. Sources

Checked Dec 3, 2026. Official sources first; secondary sources are marked as such.

- Laravel Rust announcement, Dec 1, 2026: https://laravel.com/blog/introducing-laravel-for-rust
- Laravel Rust overview: https://laravel.com/rust
- Laravel Rust documentation, installation: https://laravel.com/rust/docs
- Laravel Rust documentation, migrations: https://laravel.com/rust/docs/migrations
- Laravel Rust and Laravel Cloud for every framework, Dec 2026: https://laravel.com/blog/laravel-rust-and-laravel-cloud-for-every-framework
- Laravel Cloud quickstart (Laravel Rust): https://cloud.mintlify.dev/docs/quickstart
- Laravel Cloud Rust deploy guide: https://laravel.com/cloud/docs/deploy-guides/rust
- OpenUI documentation: https://www.openui.com/docs
- OpenUI integrations (Google ADK listed): https://www.openui.com/docs/integrations
- OpenUI React Lang API reference: https://www.openui.com/docs/api-reference/react-lang
- OpenUI repository: https://github.com/thesysdev/openui
- Google ADK with OpenUI example (community, ag-ui protocol): https://github.com/ksachdeva/adk-openui-example
- ADK-Rust (community, not Google), docs.rs: https://docs.rs/adk-rust/0.1.4/adk_rust/
- Laravel Rust overview, secondary: https://sinaneldem.tr/en/blog/laravel-rust-what-it-offers-and-how-it-differs-from-php
- OpenUI overview, secondary: https://www.ithub.directory/web-frameworks/openui
- Laravel Rust auth guide, secondary: https://rustlaravel.com/ (authentication article, Dec 3, 2026)
- Old codebase, read-only on lax (172.235.37.44): `/opt/vision-law/app/Models/Organization.php`, `Team.php`, `User.php`, `Invitation.php`; `database/migrations/2026_10_07_020000` through `020008`; `app/Services/DocumentQueryService.php`, `DocumentProcessingPipeline.php`; `app/Jobs/`; `agent-service/` (`app.py`, `runners.py`, `tools.py`, `config.py`); `config/filesystems.php`; `.env.example` (`FILESYSTEM_DISK=local`, `QUEUE_CONNECTION=database`).

## 11. What this report does not decide

- The React component mapping (RW-O07), the frontend test runner detail (RW-O08), and the asset pipeline token wiring (RW-O10) are Phase 1 work, not Phase 0 decisions.
- The pgvector decision (RW-O11) is future work. Nothing in the old app uses vectors, so there is nothing to migrate.
- The drafting repository model (RW-O12) is unchanged and still open. No drafting work starts until it is approved.
- The document-processing schema, granularity, and review UX decisions are already made (RW-D03, Dec 2) and are not revisited here.
- Cloud pricing, 2FA and passkey availability, the API token story, and the roles package question are marked unverified above. The spike plan closes them, and the addendum records the answers.
