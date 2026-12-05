# 001 - Landing page - Archaeology

**Date:** Dec 5, 2026
**Base:** `feat/spike-s1` at `d092236` (scaffold, no product code yet).

## What already exists

| Thing | Location | Verdict | Constraint |
|---|---|---|---|
| Scaffold app (Laravel Rust 0.2.0, Inertia + React + TS + Tailwind + Vite Plus) | repo root, `src/`, `resources/` | REUSE | Do not restructure; the landing page is the first product code on top of it |
| Welcome page and terrain demo | `resources/js/pages/Welcome.tsx`, `resources/js/welcome/`, `src/http/handlers/welcome.rs`, `tests/welcome.rs` | CONFLICT | The Welcome page owns `/` today. It is scaffold demo code, not product. Remove it and its handler, test, and unused images as part of this feature |
| Root view (MiniJinja) | `resources/views/app.html` | EXTEND | Add `data-theme="ocean"` to `<html>`; nothing else changes |
| Web routes | `src/routes/web.rs` | EXTEND | `/` becomes `route.inertia("/", "Landing")`; add `POST /request-access` |
| Tailwind entry | `resources/css/app.css` | EXTEND | Add the four theme token blocks (verbatim from `design/tokens.md`) and the `@theme` color mapping; keep the existing font tokens |
| Inertia client entry | `resources/js/app.tsx` | REUSE | Unchanged, except the progress color moves to the Ocean Deep accent |
| HandleInertiaRequests middleware | `src/http/middleware/handle_inertia_requests.rs` | REUSE | Shared props and flash already work; no change needed for a prop-less page |
| Validation input pattern | Installed `validation.md`, `inertia.md` (Forms) | REUSE | `#[laravel::input]` + `#[validate(anyone)]` + `Valid<T>`; no new pattern invented |
| Old PHP landing page (reference only) | `/opt/vl-spec013`, `resources/views/landing/*`, Spec 013 fixtures | REUSE (copy and structure only) | Read-only. Copy comes from the approved mockup, which took it verbatim from the fixtures. Do not copy Blade structure as architecture |
| Theme token table (authority) | `design/tokens.md` | REUSE | Ocean Deep, Calm Deep Ocean, Earth Grove, Daylight values verbatim. The mockup's own token values were compared and agree for these four themes |
| Component conventions | `docs/ui-standards.md` | NEW (first batch) | This feature decides the component layout: shared primitives in `resources/js/components/ui/`, page sections in `resources/js/components/landing/`. Recorded here per ui-standards.md |
| Auth, database writes, audit | — | NEW (not in this feature) | Nothing to reuse; the landing page needs none of it |

## Documentation review table

See the brief's documentation review table for the full list. Archaeology confirms each item against the installed docs and the scaffold on disk:

| Framework feature | Doc URL and version | What the docs say | Verified? |
|---|---|---|---|
| `route.inertia` (prop-less page) | Installed `routing.md`, laravel-rust 0.2.0 | `route.inertia("/pricing", "Pricing")`; page receives only shared props | Yes — implemented and tested |
| `inertia::render` with `()` props | Installed `inertia.md` | Pass `()` when a page needs no props beyond shared data | Yes — not needed here; `route.inertia` covers it |
| `<Form>` + `Valid<T>` + `inertia::flash` | Installed `inertia.md` (Forms, Flash data), `validation.md` | As briefed | Yes — implemented and tested |
| Tailwind `@theme` color mapping to CSS variables | Tailwind v4 (scaffold's own `app.css` already maps `--font-sans` this way) | `@theme { --color-x: var(--x); }` generates utilities that resolve at runtime | Yes — verified by `npm run build` and the headless render |
| `data-theme` switching | `docs/ui-standards.md`, mockup | Client-side `data-theme` attribute on the root re-themes the page | Yes — verified in the headless render |

Nothing in this feature depends on an undocumented framework behavior. The one item the Dec 4 brief left open (how the 25-theme token table is wired into Tailwind) is closed by this archaeology: tokens live once as CSS variables under `html[data-theme="..."]` and are mapped into Tailwind with `@theme`, per `docs/style-guide.md` §1.

## Files to touch

| File | Action | Owner | Reason |
|---|---|---|---|
| `specs/001-landing-page/00-brief.md` | create | Justice | This feature's brief |
| `specs/001-landing-page/01-archaeology.md` | create | Justice | This file |
| `src/routes/web.rs` | edit | Justice | `/` becomes the Landing page; add `POST /request-access` |
| `src/http/handlers/access.rs` | create | Justice | Placeholder request-access handler (validate, flash, redirect; no storage) |
| `src/http/handlers/mod.rs` | edit | Justice | Register the new handler module |
| `resources/views/app.html` | edit | Justice | `data-theme="ocean"` on `<html>` |
| `resources/css/app.css` | edit | Justice | Theme token blocks + `@theme` mapping + landing styles |
| `resources/js/app.tsx` | edit | Justice | Progress color to the Ocean Deep accent |
| `resources/js/pages/Landing.tsx` | create | Justice | Page component composing the sections |
| `resources/js/components/landing/Nav.tsx` | create | Justice | Nav section |
| `resources/js/components/landing/Hero.tsx` | create | Justice | Hero + vignette |
| `resources/js/components/landing/Platform.tsx` | create | Justice | Platform section |
| `resources/js/components/landing/Packs.tsx` | create | Justice | Packs section |
| `resources/js/components/landing/Trust.tsx` | create | Justice | Trust section + CTA card |
| `resources/js/components/landing/Footer.tsx` | create | Justice | Footer |
| `resources/js/components/landing/ThemeSwitcher.tsx` | create | Justice | Theme switcher (three dark themes) |
| `resources/js/components/landing/RequestAccessForm.tsx` | create | Justice | Request-access form (Inertia `<Form>`) |
| `resources/js/components/ui/Button.tsx` | create | Justice | Shared primary/ghost button primitive |
| `resources/js/components/ui/Card.tsx` | create | Justice | Shared glass card primitive |
| `resources/js/pages/Welcome.tsx` | delete | Justice | Scaffold demo page, replaced by Landing |
| `resources/js/welcome/terrain.ts`, `terrain.wgsl` | delete | Justice | Only used by Welcome |
| `resources/images/laravel.svg`, `resources/images/sky.webp` | delete | Justice | Only used by Welcome |
| `src/http/handlers/welcome.rs` | delete | Justice | Scaffold demo handler, replaced by `route.inertia` |
| `tests/welcome.rs` | delete | Justice | Replaced by `tests/landing.rs` |
| `tests/landing.rs` | create | Justice | Feature tests for the page and the form |

## Protected files

- `AGENTS.md`, `CLAUDE.md` (mirrors; not touched by this feature)
- `docs/*` (standing law; this feature does not amend protocols)
- `design/tokens.md` (token authority; read, never edited here)
- `database/migrations/*` (no schema change in this feature)
- `src/app.rs`, `src/config/*` (no config change in this feature)

## Baseline

- Tests: `cargo test` 2 passed, 0 failed (S1 scaffold, on lax; re-run locally in this feature)
- `cargo fmt --check`: clean (S1)
- `cargo clippy --all-targets -- -D warnings`: clean (S1)
- Asset build: `npm run build` green (S1)
- Local Postgres started Dec 5 for `cargo test` (cluster 16, role `postgres` with CREATEDB); test databases are per-test and roll back automatically
