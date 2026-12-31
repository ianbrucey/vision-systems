# Vision Systems document strategy: addendum

**Status:** [P] Proposed 2026-12-27. Read with `docs/document-strategy-brief.md`
(Justice, Dec 22). Both await Ian's approval. The brief's core stands: one spine
for every document, paragraphs tied to the page, facts as assertion records
linked to evidence, page-by-page resumable processing. Where this addendum
differs, it says so.

**Why it is needed:** the end-state test is a draft with no wrong facts and no
wrong case law (`docs/product-intention.md`).

## Additions

### A-1. Proof that nothing was skipped

Search returns the best matches, not all of them.

- Every page has a recorded status: pending, read, failed, blank, or reviewed.
- Analysis that asks "what are the issues" or "what are our defenses" goes
  through every page. It does not rely on top search results.
- Every answer or analysis states what it did not cover.

### A-2. One file can hold many documents

A filing may hold a motion, an affidavit, and several exhibits.

- A file is what was uploaded and is never altered. A document is a page range
  within a file, with its own type, date, and author.
- Page numbers of the original file are always kept.
- The data model carries this from the first migration. Automatic and manual
  splitting screens can come later.

### A-3. A second read on critical values

Confidence scores help choose what to review. They do not prove correctness.

- Names, dates, amounts, and case numbers are compared against a second
  independent read. Any disagreement goes to the review queue.
- Where a PDF has its own text layer, a `lite` pass is the cheap second read.
  A scan with no text layer needs a second OCR pass; which one is open.
- Two reads that agree can still both be wrong. A value a draft relies on is
  confirmed against the page image.

### A-4. A test set with numbers

- 50 to 100 hard pages with hand-checked answers: faint and skewed scans,
  tables, handwriting, checkboxes, stamps, faxes, photographs.
- Measure reading accuracy (critical values separately), paragraph boundaries,
  and whether search returns the right passage.
- Rerun whenever the provider, mode, or settings change. Pass marks are set by
  Ian after the first measured run.

### A-5. Citations that survive reprocessing

- Each excerpt has a permanent address: file, OCR run, text unit, character range.
- A re-read creates a new run. It never changes what an old citation points to.
- The provider's raw response is kept for every run.
- A unit may span two pages, with a box on each. The platform joins them in its
  own second pass.

### A-6. Where documents may go

- A written list of which services may receive real case files, and how long
  each keeps them.
- Uploads are scanned for malware before processing.
- Until both exist, only synthetic documents are processed.

## Where this differs from the brief

| Brief | Addendum | Why |
|---|---|---|
| Party and entity registry from day one | Record every mention from the start. Never merge two names automatically; a person confirms | A wrong merge is a wrong fact |
| First slice: discovery response intake | First: upload, read, view, keyword search (`specs/004-document-intake`). Discovery responses second | Response matching depends on the first |

## Evidence so far (2026-12-27, synthetic, 3 pages, mild degradation)

Datalab returned every value correctly and a box for every block. It did not
join a paragraph split across pages with `merge_cross_page` on. Word confidence
was at least 0.999 everywhere, so it has not been shown to flag errors. Details:
`dev-journal/domain-knowledge/datalab-ocr.md`.

## Not covered by either document

Case law and statutes: where authority comes from, how quotations are checked,
and how we know it is still good law. It needs its own brief before any drafting.

## Open [O]

- Which services may receive real case files.
- `pgvector` (RW-O11). Keyword search comes first and does not depend on it.
- The second-read engine for scans.
