# Progress: product intention and document intake planning

Date: 2026-12-27. Branch: `feat/document-intake`.

## Done

- `docs/product-intention.md` and `.html`: intention plus 11 proposed positions.
- `feat/spike-s3` and `docs/battle-sim-reference` merged to `main` and pushed
  (68624af) on Ian's go-ahead. 54 tests, fmt, clippy, types, build passed.
- Local setup: Rust updated to 1.101, Homebrew `postgresql@14`, database
  `vision_systems`, `npm run dev` serves http://localhost:8000.
- `specs/004-document-intake/`: brief and UI mockup (both DRAFT).
- `docs/document-strategy-addendum.md`: additions to Justice's strategy brief.
- First Datalab test: `domain-knowledge/datalab-ocr.md`.

## In progress

- Waiting on Ian's approval. No feature code written.

## Next

1. Ian approves or changes: the intention document, the strategy brief with its
   addendum, the 004 brief, and the mockup.
2. 004 archaeology (includes reading the search docs and checking `qpdf` on the
   server), schema delta, contract, fixtures, `05-ui.md`, plan.
3. Build.
4. Separate brief for case law and statutes, before any drafting.

## Open threads

- Which services may receive real case files. Synthetic only until decided.
- `npm run check` flags formatting in 17 files (7 from before the merge).
- Nothing from today's planning is committed.
- Storage: nothing stores documents yet. `.env` has `FILESYSTEM_DISK=local`;
  MinIO runs on this Mac but the app does not use it.
