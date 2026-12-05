# 001 - Landing page - Strategic brief

**Status:** APPROVED — mockup approved by Ian Dec 4, 2026 ("this landing page looks good to me"). Code may start on `feat/landing-page`.
**Date:** Dec 5, 2026
**Source:** conversion of the existing Ticket 3 landing page (Spec 013, old PHP app, `/opt/vl-spec013`), verified live at vision.justicequest.pro Dec 4, 2026. Mockup: Space `vision-systems-landing-page-mockup`. This brief supersedes the Dec 4 draft brief (`~/workspace/vision-systems-landing-page-brief.md`).

## Goal

Rebuild the Vision Systems public landing page on Laravel Rust (Inertia + React + TypeScript + Tailwind), converting the existing page's content, structure, and look — same product story, same sections — not a redesign.

## Claims

| ID | Capability | Verdict | Blueprint anchor |
|---|---|---|---|
| C-01 | Public landing page renders at `/` with all seven sections (nav, hero, platform, packs, trust, CTA, footer) and the mockup's copy verbatim | `GET /` returns 200 and the response contains the hero headline "Every document. Every answer. Traceable to the page." | Product blueprint: public landing |
| C-02 | Page renders in the Ocean Deep theme by default and the theme switcher re-themes the page without a reload | Switching themes changes `data-theme` on the root and the visible accent color changes; default is `ocean` | Style guide: tokens, 013-D08 |
| C-03 | Page is usable at 390px as well as desktop, with no overflow and no touch target under 44px | Headless render at 390px shows no horizontal overflow; nav collapses as in the mockup | Build protocol: mobile-first gate |
| C-04 | "Request access" accepts a name and email, validates them, and confirms receipt without storing or sending anything | Valid POST redirects back and the confirmation is visible; invalid email redirects back with an `email` error | See open item 1: placeholder handler only |
| C-05 | No auth, no database writes, no user data renders on the page | No query runs on `GET /` beyond the framework's own session handling; no audit event is written | Product blueprint: public surface |

## Governing decisions

- [D] RW-D04 (Dec 4): hosting is lax; the Rust build takes over port 3100 later, not in this feature.
- [D] RW-D05 (Dec 4): build now on the Laravel Rust beta.
- [D] RW-D06 (Dec 4): Phase 2 ships without two-factor authentication and passkeys. Consequence for this feature: there is no "Sign in" yet, so the nav ships without it (see decision D-01 below).
- [D] 013-D08: theme token sets are complete; never render from per-view dark/light variants.
- [O] 013-O02: light themes are defined but held out of the production switcher until Ian decides. Consequence: Daylight is NOT in the shipped switcher (see decision D-03 below).
- [O] 013-O06: theme choice stays client-side only; no persistence until Ian decides.

## Decisions made for this feature

- **D-01 (Dec 5): "Sign in" is hidden until Phase 2.** Auth does not exist yet, so a "Sign in" link would 404. The nav ships Platform, Packs, Trust, theme switcher, and "Request access" only. Ian can reverse this; the link returns in Phase 2.
- **D-02 (Dec 5): "Request access" is a simple form posting to a placeholder handler.** Fields: name and work email. The handler validates and flashes a confirmation; it stores nothing and sends no email. The real behavior (waitlist, email, CRM) is open item 1 and is Ian's call.
- **D-03 (Dec 5): the shipped switcher offers the three dark themes from the mockup** (Ocean Deep, Calm Deep Ocean, Earth Grove). Daylight stays held out per 013-O02; the mockup showed it as a preview only. The full 20-theme dark set is open item 2.
- **D-04 (Dec 5): theme choice lives in React state only, default Ocean Deep.** No localStorage, no server write, per 013-O06.

## Security and audit

- Actors: anonymous visitor (no login exists).
- Data classes: none. The page renders no user, org, or session data.
- Allow events: none. Denial events: none. The page is public for everyone, no redirect.
- Leak sentinels: none. The only data the request-access form collects is the visitor's own name and email, which is validated and discarded, never stored or logged.
- The form is CSRF-protected by the framework's `PreventRequestForgery` middleware on the `web` group, as with any Inertia form.

## Evidence and fixtures

- Copy is verbatim from the approved mockup, which took it verbatim from the Spec 013 canonical fixtures (`specs/013-vision-systems-ui-landing/04-fixtures.json`). No copy was invented; no customer names, metrics, testimonials, or pricing appear.
- The hero vignette numbers (142 pages anchored, 3 facts cited, 1 gap flagged) are labelled "Illustration", as in the mockup.
- Section order: nav, hero, platform, packs, trust, CTA, footer.

## Documentation review

Checked Dec 5, 2026 against the installed Laravel Rust 0.2.0 docs (bundled in the crate, matching `Cargo.lock`) and the Dec 4 brief's review. Anything the docs do not cover is listed as [O], not guessed.

| Framework feature | Doc URL and version | What the docs say | Verified? |
|---|---|---|---|
| New app scaffold (Inertia + React + TypeScript + Tailwind + Vite Plus) | https://laravel.com/rust/docs (Installation; beta) | `laravel new` ships Inertia, React, TypeScript, Tailwind, and Vite Plus pre-configured | Yes (S1) |
| Rendering an Inertia page with no handler | https://laravel.com/rust/docs/inertia (beta, installed copy `laravel-rust-0.2.0/docs/inertia.md`) and `routing.md` | `route.inertia("/pricing", "Pricing")` registers a page with no handler and no props | Yes |
| Rendering an Inertia page from a handler | Installed `inertia.md` | `inertia::render("Page", props! { ... })`; pass `()` when no props are needed | Yes |
| Root view | Installed `inertia.md` | Default root view is `resources/views/app.html` (MiniJinja), with `{{ vite(...) }}`, `{{ inertia }}`, `{{ inertia_head }}` | Yes |
| Forms (`<Form>`, validation, flash, redirect) | Installed `inertia.md` (Forms, Validation errors, Flash data) and `validation.md` | `<Form action method="post">` submits to a handler; handler validates with `Valid<T>` (`#[laravel::input]`, `#[validate(anyone)]` for a public form); validation failure redirects back with errors; `inertia::flash` delivers a one-time message | Yes |
| Testing (feature tests, form posts, redirect assertions) | Installed `testing.md` | `.form([...])`, `.from(...)`, `assert_redirect_back_with_errors`, `follow_redirects` + `assert_see` | Yes |
| Production build | https://laravel.com/rust/docs (Installation; beta) | `npm run build` then `cargo run --release`; SSR off by default (`INERTIA_SSR=false`) | Yes (S1) |
| Tailwind token wiring in Laravel Rust | Tailwind v4 `@theme` in the scaffold's own `resources/css/app.css` (fonts already wired this way) + `docs/style-guide.md` §1 | Tokens live once as CSS variables under `html[data-theme="..."]` (values from `design/tokens.md`, the authority) and are mapped into Tailwind with `@theme --color-*: var(--*)`; no hex is hardcoded in a component | Yes, verified by the passing `npm run build` and the rendered page |
| Theme switching without reload | `docs/ui-standards.md` (Vision Systems family) + the approved mockup | Theme choice is client-side; `data-theme` on the root re-themes the whole page; Ocean Deep is the default | Yes |

## Pre-mortem

- Failure: the Tailwind `@theme` mapping of `var(--*)` values does not resolve at runtime and the page renders unstyled. Mitigation: verify by rendering the built page headlessly at desktop and 390px before calling the feature done; fall back to plain CSS classes using the same variables if the mapping fails.
- Assumption: the mockup's copy is verbatim from the Spec 013 fixtures. It was checked by the brief author Dec 4; this feature does not re-audit every word.
- Unknown: whether Ian wants the full 20-theme dark set in the switcher, or the three shipped here (open item 2). The page is built so adding themes is a data change, not a redesign.
- Mitigation: the "Request access" placeholder is clearly marked as a placeholder in code and in this brief, so nobody mistakes it for a working waitlist.

## Non-goals

- Any real waitlist, email sending, or CRM behind "Request access" (open item 1).
- The dashboard, login, and any app screens (Phases 2 and 4).
- Light themes in the switcher (013-O02, undecided).
- New copy, new sections, pricing, testimonials, customer logos.
- SSR (off by default in the scaffold; the landing page does not need it).

## Open items (for Ian — not guessed)

1. **What "Request access" really does.** Placeholder form ships now (validates, confirms, stores nothing). Real behavior needs Ian: waitlist storage, email notification, something else?
2. **Theme switcher scope.** Shipped: three dark themes. The old app offers the full dark set (20 themes). Ship the full set, or keep the three?
3. **Sign in before auth exists.** Hidden for Phase 1 (D-01). Confirm, or ship the link early?

## Approval

- [x] Product owner (Ian) approved the mockup Dec 4, 2026 — "this landing page looks good to me"
- [ ] Mockup approved at desktop and 390px — done in the mockup's own review (width toggle); re-verified on the real page in this feature
- [x] Brief approved for code — mockup approval covers it; open items 1–3 do not block the build
