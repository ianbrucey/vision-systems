# Login returned 500 after merging S3 locally

**Symptom:** `POST /login` failed with `relation "audit_events" does not exist`.

**Root cause:** the dev server rebuilt with the merged code at once, but the new
migrations had not been run. Login now writes an audit event.

**Fix:** `cargo run -- migrate`. No code change.

**Guard:** procedural only. After any pull or merge that touches
`database/migrations/`, run `cargo run -- migrate` before using the app.
`npm run dev` does not migrate. No automated guard exists yet.
