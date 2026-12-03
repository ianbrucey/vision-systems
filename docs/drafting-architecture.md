# Vision Systems - Drafting Architecture

**Status:** [O] Open - **stop gate. Does not exist yet. No drafting tickets
until this document is approved.** Ported Dec 3, 2026 from the old PHP
app's `docs/DRAFTING_ARCHITECTURE.md`; the questions are unchanged, and
two of them gained a Rust-specific note.

Drafting is the one area that should not be distributed until its mechanics
are decided. Before creating drafting tickets, approve this document with
answers to the following.

## Source of truth

Choose one canonical editable representation:

- structured sections and blocks in the database;
- a document format in an organization repository;
- or a hybrid with an explicit authority rule.

Git history cannot be treated simultaneously as the authoritative content
store and merely an approval log without defining reconciliation.

**Rust note [O]:** the old app's drafting model assumed a per-organization
git repository orchestrated by the Laravel app. In the rewrite, whether
per-org git repositories still exist, and what orchestrates them from Rust,
is itself undecided. Do not assume the old shape carries over.

## Required boundaries

- **Draft service:** create, revise, compare, approve, reject, and restore
  versions.
- **Template service:** template schema, variables, clauses, validation,
  and version pinning.
- **Renderer:** canonical draft to HTML preview, PDF, and DOCX; rendering
  must not alter content.
- **Citation/provenance service:** every fact or quotation links to a
  source document and location.
- **AI drafting gateway:** exposes narrowly defined tools rather than
  unrestricted filesystem or database access.
- **Approval service:** records who approved which exact version and
  prevents post-approval mutation.
- **Repository adapter:** if Git is retained, defines branch, commit,
  merge, tag, and conflict semantics.

## Questions that must be decided

1. What is the canonical representation of captions, numbered paragraphs,
   tables, signature blocks, exhibits, and inline formatting?
2. Does each organization receive a repository, or does Git track released
   drafts only?
3. How are concurrent human edits merged?
4. What constitutes an immutable approved version?
5. Which edits may AI make without approval, and which require an approval
   event?
6. How are citations preserved through HTML, PDF, and DOCX export?
7. Can a template update affect an existing draft, or is the template
   version pinned at creation?
8. Does the platform own the agent loop, or does it call a separate Python
   ADK service? (Default in the rewrite: the Python ADK service stays
   behind the AgentRunner seam; a port needs its own justification.)
9. Which OCR/search pipeline pieces are ported from the old app and which
   remain a service?
10. What is the failure mode when the model, renderer, repository, or
    search service is unavailable?

No framework or AI SDK decision resolves these questions by itself.
