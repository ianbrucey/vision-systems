# Progress: workspace shell conformance and document intake resume

Date: 2026-12-28. Branch: `feat/document-intake`.

## Done

- Approvals recorded: product intention sections 1-9 are decided direction
  (RW-U02); Spec 005 mockup revision 2 approved as the workspace vibe (RW-U03).
  The brief and `05-ui.md` in `specs/005-agent-workspace/` carry the approval.
- Signed-in shell rebuilt to the approved mockup: the
  [Authenticated layout](/Users/ianbruce/code/vision-systems/resources/js/layouts/Authenticated.tsx)
  is now rail + sidebar + status bar on desktop, drawer + bottom tabs on the
  phone. The dashboard is honest panes (Ross not connected, no matters,
  nothing computed) instead of the scaffold placeholder.
- Every signed-in page moved onto the Ocean Deep token utilities; zero raw
  hex remains in `resources/js`. A new architecture test
  (`react_components_use_theme_tokens_not_raw_hex`) enforces door 1.
- Spec 004 resumed where the Dec 27 planning stopped:
  `specs/004-document-intake/01-archaeology.md` written. One conflict found:
  framework search is an optional Cargo feature this app has not enabled, so
  C12 needs a one-line `Cargo.toml` change, recorded for the schema delta.
  `qpdf` 12.3.2 verified on this Mac, still unchecked on lax.

## Gates

- `cargo test` 55 passed, 0 failed (54 baseline + the new door test).
- `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings` clean.
- `npm run types:check` clean; `npm run build` green. Formatting fixed on the
  files this work touched; the wider `npm run check` still flags pre-existing
  files outside this change (docs HTML, reference fixtures, older mockups).

## Next

1. 004: `02-schema-delta.md` → `03-contract.md` → `04-fixtures.json` →
   `05-ui.md` (panes against the approved mockup) → `06-plan.md`.
2. Ian's open calls still standing: 004-O01 (real material to Datalab's
   cloud; synthetic only until decided), the intention's section 10 positions
   one at a time, and section 11.

## Open threads

- Nothing is committed. All of the Dec 27 planning plus this work sits
  uncommitted on `feat/document-intake`; merges stay Ian's act.
- No staging queue worker yet; 004's deploy adds one.
- Run `cargo run -- migrate` after any merge touching migrations (guard from
  the Dec 27 bug-fix note), before using the app locally.
