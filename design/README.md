# Vision Systems - Design

This folder is the source of truth for the look.

- **`tokens.md`** - the complete theme token table (all 25 themes), copied
  verbatim from the Spec 013 token authority. Implementation authority for
  the token values. Ocean Deep is the default.
- The readable style guide (tokens, color discipline, typography, state
  language, layout principles, what not to do) lives in
  `docs/style-guide.md`. The component inventory and doors live in
  `docs/ui-standards.md`.

Rules:
- Mockups ship as raw single-file HTML with assets baked in (never
  screenshots).
- Mobile-first: 390px is a first-class gate.
- When a mockup introduces a component that earns its place, add it to the
  component inventory in `docs/ui-standards.md` and, if it changes a rule,
  to `docs/style-guide.md` - in the same commit.
- This folder is design reference only; it is not served by the app.
