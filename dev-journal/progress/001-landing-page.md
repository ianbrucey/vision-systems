# Progress: 001 Landing page (Phase 1)

Date: 2026-12-05. Branch: `feat/landing-page`. Spec: `specs/001-landing-page/`
(mockup approved by Ian Dec 4, 2026).

## Done

- Brief (`00-brief.md`, APPROVED) and archaeology/docs-review table
  (`01-archaeology.md`) per the planning protocol, with the Laravel Rust
  docs checked version-matched (0.2.0) for every framework feature used.
- Landing page built as real code from the approved mockup: `Landing.tsx`
  plus section components under `resources/js/components/landing/` (Nav,
  Hero, Platform, Packs, Trust, Cta form, Footer, ThemeSwitcher) and shared
  primitives under `resources/js/components/ui/` (Button, Card).
- Theme tokens from `design/tokens.md` wired once as CSS variables and
  mapped into Tailwind (`@theme --color-*: var(--*)`). Ocean Deep default;
  switcher offers the three dark themes only (Daylight held out per
  013-O02); theme choice lives in React state only (013-O06).
- "Request access" is a placeholder form (name + work email) posting to
  `POST /request-access`; handler validates, flashes a confirmation, stores
  nothing, sends no email (decision D-02).
- "Sign in" hidden until Phase 2 (decision D-01). Welcome page, terrain
  demo files, and scaffold images deleted.
- Gates green: `cargo test` 4 passed, `cargo fmt --check`, `cargo clippy`,
  `npm run types:check`, `npm run check`, `npm run build`.
- Verified live at desktop 1440px and 390px (Playwright headless):
  no horizontal overflow at either width, nav links collapse at 390px,
  theme switcher changes `data-theme`, form submits and shows the
  confirmation. Screenshots in /tmp (landing-desktop.png,
  landing-mobile.png).

## Decisions

- D-01 "Sign in" hidden until Phase 2 (no dead link).
- D-02 "Request access" is a validate-and-confirm placeholder; real
  behavior is Ian's call.
- D-03 shipped switcher offers three dark themes only.
- D-04 theme choice in React state only, no persistence.

## Open threads

- Open item 1 (for Ian): what "Request access" really does (waitlist,
  email, something else). The placeholder must not be extended into a
  waitlist without a new brief and Ian's decision.
- Open item 2: theme switcher scope, three shipped vs the full 20-theme
  dark set.
- Open item 3: confirm "Sign in" stays hidden until Phase 2.
- Note: the sandbox's bundled Chromium
  (`/opt/meta-chromium/chrome`) refuses to start without a Hatch WebGL
  domain policy file (signed contract format, not guessable); verification
  used a Playwright-downloaded Chromium headless shell in /tmp instead.
  The Bunny Fonts CDN request fails in the sandbox (tunnel error); the
  page falls back to system fonts there.
- Note: Inertia renders client-side (SSR off), so `cargo test` asserts
  the Landing component payload, not the headline; the headline is
  verified in the headless-browser check.

## Next

- Ian's call on open item 1, then the real Request access behavior as its
  own brief.
- S2 (auth) lands separately; the nav "Sign in" link returns with Phase 2.
