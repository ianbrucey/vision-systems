<!-- Text version of docs/document-strategy-brief.html (visual original), extracted 2026-12-23 for coding-agent review. Status: drafted Dec 22, 2026, awaiting Ian's approval of the four calls; not yet adopted. -->

Vision Systems Document Strategy Brief

Vision Systems · Document strategy · December 22, 2026

# Decisions before code.

The strategy brief owed since December 2, now written against Zuri's pass-down of your earlier work together. It answers your four pre-code questions, names the first build slice, and says plainly where I would sharpen both you and Zuri. Nothing here is code. Your approval of these calls is the gate.

## The outcome
A case of any type, completely queryable, auditable, traceable, and as deterministic as possible. Ross retrieves and cites, or flags the fact missing. He never recalls.

📥

### Upload
quarantine, hash, dedup

→

🔎

### OCR + clean
per page, confidence + geometry

→

🗂️

### Page-anchored store
the spine, versioned

→

🧭

### Corpus index
keyword + semantic, hybrid

→

🤖

### Grounded agent
cites span IDs or abstains

→

👁️

### Human review
confidence-gated queue

→

🧾

### Audit log
every step, hash-chained

## 1 · Schemas: a spine, then overlays

My call: Zuri is right on storage, you are right on meaning. A separate schema per document type up front is a tar pit, because sections vary by court and counsel and most fields never get computed on. But type meaning cannot wait either, or we re-parse everything later. So: one thin spine every document shares, cheap type and section-role labels from day one, and typed overlays only where a computation needs them.

The spine · every document
### Document → section → paragraph/item
Each unit carries page, bounding box, span, OCR version, confidence, and correction overlay. This fuses the two halves we already own: Vision Law kept confidence and dropped geometry, GovServices Connect kept geometry and dropped confidence. The platform keeps both.

Labels · day one, cheap
### Type + section role
Pleading, motion, affidavit, order, letter, discovery, exhibit. Section roles like parties, jurisdiction, statement of facts, causes of action, argument. Labels, not tables, so a new type is a new label, not a migration.

Overlays · only where computed
### Typed records, in order
- Discovery responses first: item number, matched request, objection, production link
- Pleadings: claims, defenses, elements
- Orders: directives, deadlines
- Affidavits: sworn assertions

One addition to Zuri's version: a party and entity registry from day one. Your December 2 goal names every party a queryable record, and retrofitting identity across thousands of spans later is the expensive version of that decision.

## 2 · Granularity: paragraph by default, fact by need

Finer than paragraph buys cost without determinism. Determinism lives in provenance, not extraction perfection.

MatterParties, claims, defenses, elements, deadlines. The computation layer sits here.

DocumentHash, type label, source, version chain. A re-ingest never destroys prior good state.

PageImage, OCR artifact, per-page and per-word confidence. The unit of processing and resume.

SectionHeading, role label, page range. The unit of navigation and semantic search.

Paragraph / item ★Default retrieval unit. A real piece of the document, never an arbitrary text slice. Page, box, span, confidence, corrections as overlays, never overwriting OCR.

Sentence / factOnly where a fact feeds a computation. See the sharpening below: a fact is not a smaller chunk.

WordKept inside the page OCR artifact for highlighting and confidence, not as database rows.

My main sharpening, for the disposition engine you raised today: a fact is an assertion record, not a sub-sentence chunk. One fact can be supported by spans in three documents and contradicted by a fourth. So facts link to evidence spans with a role (supports, contradicts, mentions), a status (alleged, established, disputed, unknown), actor, and date. Claims break into elements. Statutes and rules attach to elements as the test. Case law attaches as propositions about an element. Discovery requests link to the claim or defense and element they serve, rationale never invented, per your November 5 principle. That graph, fact to element to law, is what disposition computes over. Chunking alone never gets there.

## 3 · Processing: 1,000 pages is 1,000 small jobs

Page-parallel, per-page stored artifacts, resumable at every step. A bad page is quarantined to the review queue, it never blocks the document.

Pipeline
### Idempotent per page
- Split, hash each page, skip pages already done
- OCR behind a provider interface: Datalab default, Mistral OCR 4.1 tested on the same real pages, per-block confidence is what makes the review queue work
- Structure pass builds sections and paragraphs from geometry, not from raw text order
- Index pass: full-text plus embeddings, hybrid search

Failure modes, named
### Nothing fails silently
- Bad OCR page: quarantined with its confidence, document completes without it, queue shows it
- Transient vs terminal errors classified; retries bounded, then a human sees it
- Failed re-ingest never overwrites a good version
- Duplicates caught by hash, near-duplicates flagged, never auto-deleted

Grounding, the big build
### Citations enforced, not hoped for
- Agent tools return span IDs, not loose text
- Every factual claim in an answer must resolve to a span, or the answer flags it missing
- Open call for you: pgvector in our Postgres for the semantic half, my recommendation is yes, one store, one backup story

## 4 · Humans: review by risk, not by page count

Confidence-gated, sorted by downstream importance. Items feeding a computation get reviewed first. Bulk paper gets sampled, not read.

Always reviewed
### Computation inputs
Discovery response matching, order deadlines, claim and element extraction, any span a fact assertion rests on, any page under the confidence threshold.

Spot-checked
### Argument and narrative
Motions, briefs, correspondence. Section roles and paragraph breaks verified on a sample, low-confidence pages pulled into the queue automatically.

Sampled
### Bulk productions
Exhibits and produced documents. Dedup and page surgery available, review only where confidence or a later citation demands it.

The review surface is the one you described: page thumbnails like Mac Preview for delete, drag, and dedup; side-by-side page image against extracted text; corrections in real time, stored as overlays on the OCR with an audit trail, so the original is always recoverable.

## First slice: discovery response intake

The one workflow where you are your own test case, on real documents. It proves the spine, the first overlay, the review queue, and scale behavior in a single build. Pass or fail, no partial credit:

### Pass means all of these

- Every response item extracted and numbered correctly, or explicitly flagged

- Every item matched to its request, or flagged unmatched with a reason

- Every match cites a span that resolves to the page image

- Image and non-text responses handled as first-class items, not dropped

- A deliberately bad page quarantines without blocking the set

- A human correction overlays the OCR and the original still shows

- Re-running intake on the same set changes nothing (idempotent)

### What it needs from you

- Which real set to build against: SnatchMasters or Capital One

- Approval of the four calls above, or your edits to them

- The pgvector call

Sequencing note: this is Phase 5 territory, after S3 and the storage and queue work in S4. Approving the strategy now means S4 gets built to serve it, instead of S4 guessing.

Sources: your December 2, 2026 voice note and TASK-2026-12-02-02; Zuri's December 22 pass-down brief (vision-document-parsing-history-brief.md); your December 2 to 3 decisions recorded as RW-D03; November 13 to 14 Vision Law and GovServices Connect audits. Draft for your decision, not yet filed to the swarm or built. No em dashes were harmed.
