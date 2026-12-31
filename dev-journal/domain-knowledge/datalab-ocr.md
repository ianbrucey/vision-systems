# Datalab OCR: what we have observed

Tested 2026-12-27 against `POST https://www.datalab.to/api/v1/convert`
(header `X-API-Key`; key is `DATALAB_API_KEY` in `.env`). Docs:
https://docs.datalab.to/api-reference/convert-document

## Test

3 synthetic pages (statement of facts, payment ledger, admissions with
checkboxes), as a born-digital PDF and as a mildly degraded image-only scan.
Five runs, 15 billed pages, 6.75 cents.

| Input | Settings | Reported cost |
|---|---|---|
| scan | `balanced` | 1.20¢ |
| scan | + `exact_transcription`, `word_bboxes` | 1.80¢ |
| scan | + `merge_cross_page` | 1.80¢ |
| clean | `exact_transcription`, `word_bboxes` | 1.80¢ |
| clean | `lite` | 0.15¢ |

## Observed

- All amounts, dates, identifiers, and a deliberate typo came back as printed.
- Every block had a bounding box. Each run took about 4 seconds.
- Checkboxes come back as `<input type="checkbox">` elements (`lite` gives
  `[X]` text). Stripping HTML tags silently loses the ticked state.
- `merge_cross_page` did not join a paragraph split across two pages. The first
  half was labelled a list group, the second plain text.
- Word confidence was at least 0.999 on every word, scan included. Quality
  score was 5.0 on the scan runs and absent on the clean runs.

## Not tested

Handwriting, faxes, photographs, stamps over text, dense multi-column tables,
large files, and any real document.

## Official docs check (2026-12-31)

- **Rate & concurrency limits (`docs.datalab.to`):**
  - Free tier: **25 req/min and 25 concurrent requests** (confirmed live on
    2026-12-31 via HTTP `429`: *"Concurrency exceeded for endpoint marker.
    You can have 25 concurrent requests running at once."*).
  - Launch & Team tiers: 400 req/min / 400 concurrent requests.
  - Page-in-flight concurrency limit is enforced during polling too (do not
    retry 429 in a tight loop — back off and wait for in-flight jobs to drain).
- **Recommended client pattern:**
  - Use larger `page_range` chunks (`CHUNK_PAGES = 25`, 0-indexed inclusive;
    never combine `page_range` with `max_pages`).
  - Always inspect HTTP status **and** `success: false` even on HTTP 200.
  - With `word_bboxes`, per-word confidences appear as inline
    `<span data-bbox="..." data-confidence="...">` attributes in block HTML;
    `ocr.rs` now parses those directly in `derive_confidence()`.
  - Never fan out a 429/401/403 chunk error into per-page retries.
