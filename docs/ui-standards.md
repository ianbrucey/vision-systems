# Vision Systems - UI & UX Standards

**Status:** [D] Decided - ported Dec 3, 2026 from the old PHP app's UI
standards (decided Oct 7, 2026, approved by Ian with spec 002 brief). The
component inventory and the doors carry over; the component model changed
from Blade to React + TypeScript under Inertia.

**The one rule:** decisions are made once, here. Every screen is composed
from the primitives below. A new pattern gets added to this doc *first*,
implemented as a component *second*, used everywhere *third* (per
`planning-protocol.md`: mockup → `05-ui.md` → build; Freeze folds new
primitives back into this file). If you are copy-pasting classes between
components, stop - extract.

---

## Stack mapping

- Primitives are **React + TypeScript components** (replacing the old
  `<x-ui.*>` Blade family): `UiCard`, `UiChip`, `UiStatus`, and the rest
  below. [O] Open: the exact component directory and naming convention is
  decided when the first component batch lands in Phase 1; record it here
  then. Do not invent the path in a feature spec.
- Tokens live once as CSS variables, wired into Tailwind - never hardcode a
  hex in a component.
- Formatting helpers are the only source of dates, times, and money
  (e.g. `fmtDate()`, `fmtDT()`, `money()`) - never inline formatting in a
  component.
- **No third-party form kit in v1** [P]: form controls are plain React +
  Tailwind wrappers under the `Ui*` family. Keeps the dependency surface
  small; revisit if a kit earns its weight.

## Tokens

Two token families governed this system in the old app:

- **The `--vl-*` family (spec 002)** - the professional legal palette:
  deep navy ink, warm brass for attention, quiet paper background. These
  tokens served the app surfaces built on the `<x-ui.*>` components.
- **The Vision Systems family (spec 013)** - 25 complete theme token sets
  scoped under `[data-vs-theme="<slug>"]`, defined once from spec 013's
  contract. Values are governed by `design/tokens.md` (the implementation
  authority). Ocean Deep is the default set and the `:root` fallback; the
  theme choice is client-side and switchable without a reload. Dark and
  light surfaces alike render from these complete token sets - never from
  per-view dark/light variants (013-D08).

In the rewrite, the Vision Systems family is the token system. The `--vl-*`
family is retained only as archive for the legal pack's light surfaces
until a feature spec re-decides it; no new surface uses it by default.

| Token | Value | Used for |
| --- | --- | --- |
| `--vl-ink` | `#1F2A37` | Primary buttons, headings, dark text |
| `--vl-ink-2` | `#31404F` | Primary button hover |
| `--vl-brass` / `--vl-brass-soft` | `#9A6B23` / `#F6EDD9` | The attention color: decision moments, warnings, "needs review" states |
| `--vl-paper` | `#F7F8FA` | App background |
| `--vl-card` | `#FFFFFF` | Cards, panels |
| `--vl-line` | `#E3E8EE` | Card borders, dividers |
| `--vl-text` / `--vl-mut` | `#1F2A37` / `#5B6B7C` | Body text / secondary text |
| `--vl-ok` / `--vl-ok-soft` | `#2F7D4F` / `#E6F2E9` | Positive, executed, complete |
| `--vl-bad` / `--vl-bad-soft` | `#B23B3B` / `#F8E8E8` | Destructive, overdue, denied |

Typography: **Georgia (serif) for page titles and card headings only** -
everything else is system sans. Base 16px; page title 30px (26px on phones).
Radii: cards 10px, buttons/inputs 8px, chips 999px.

Spacing: base unit 4px; page gutters 16px mobile / 32px desktop; card
padding 20–24px; form rows spaced 16px; section gaps 32px.

## Component inventory (canonical)

The old `<x-ui.*>` names are given in parentheses so the old app's specs
and mockups stay readable; the React names are the ones to build.

| Component | Semantics |
| --- | --- |
| **Page header** `UiPageHeader` (`<x-ui.page-header>`) | `title` + subtitle + `actions`. Every page starts here; the subtitle explains the page in one line. Optional `crumbs` for hierarchy (e.g. Matters › *Smith v. Jones* › Drafts) |
| **Card** `UiCard` | The container for everything. A card + a heading + one idea |
| **Banner** `UiBanner` (tone) | Tones `info / success / warn / danger`. `warn` = privilege or confidentiality notice ("This matter is marked privileged - do not forward"); `danger` = destructive confirmation context |
| **Chip** `UiChip` (tone) | Tones `ok / warn / bad / neutral / info`. Small metadata labels - never the only signal for a status |
| **Status** `UiStatus` | Renders a matter, document, or draft status from a canonical label+tone map. **Statuses are never rendered as raw enum text** - always through this component |
>
> The `matter` map (spec 006 T-05, frozen 2026-10-07) - 8 lifecycle states,
> tones per the approved mockup badge palette, color never the only signal:
> `INTAKE`→Intake/info · `ACTIVE`→Active/ok · `DISCOVERY`→Discovery/info ·
> `PRE_TRIAL`→Pre-trial/warn · `TRIAL_SETTLEMENT`→Trial / settlement/warn ·
> `CLOSED`→Closed/neutral · `RETENTION_HOLD`→Retention hold/warn ·
> `DISPOSITION`→Disposition/bad. The map extends per feature; new values are
> recorded here first, fail-closed to neutral "Unknown".
| **Button** `UiButton` | Variants `primary / secondary / danger / ghost`; `size` `sm`. **One primary button per view.** `danger` only for irreversible actions, always paired with a plain-language consequence line. Cancellation is a link, never a button |
| **Form field** `UiField` | Uppercase 12px label above the input; optional fields marked "(optional)"; validation errors inline under the field with previous values preserved |
| **Select** `UiSelect` · **Checkbox** `UiCheckbox` · **Textarea** `UiTextarea` | Same label/error/previous-value contract as `field`. The four are the only doors for user-facing form controls (hidden inputs exempt) |
| **Empty state** `UiEmpty` | Dashed-border card with one reassuring sentence - never a blank area |
| **Toast** `UiToast` | Rendered from flash state. Confirms every mutation by naming the consequence ("Draft exported - PDF saved to *Smith v. Jones › Documents*") |
| **KV rows** `UiKv` | Label/value grid for reading a record (matter detail, document metadata) |
| **Table** `UiTable` | Head/body slots; uppercase 11.5px header row, hairline dividers, tinted header; whole-row links where rows navigate; scrolls inside its card on phones |
| **Stat** `UiStat` | Big serif value over a 13px label, inside a card - matter dashboards |
| **Modal** `UiModal` | The only door for dialogs (confirmations, pickers). New modals go through this wrapper - never a hand-rolled dialog |
| **Sub-nav** `UiSubNav` | Section tabs inside a context (e.g. matter: Overview · Documents · Drafts · Timeline). Renders under the page header - v1 has no sidebars |
| **File dropzone** (spec 007) | Dashed-border card ("Drop files here or"), one 44px+ primary CTA ("Choose files"), optional folder/tags pickers, then per-file progress rows: filename · size, progress bar, stage text (`Uploading…` → `Uploading chunk n of m - resumes automatically if interrupted` → `Uploaded - scanning for malware…`). Single-shot (≤100 MiB) and chunked (8 MiB PUTs, resume bitmap, total SHA-256 verify) are one flow - the client picks by size. Scan notice banner below (warn/info): infected → quarantine, never silently clean |
| **Preview toolbar** (spec 007) | Touch-sized control bar over the viewer: prev/next page, page indicator (44px input), zoom out/in + %, find-in-page, thumbnails toggle. Every target ≥44px; toolbar wraps on phones; thumbnail strip hides below 821px. Buttons never shrink below their label |
| **Version timeline** (spec 007) | Newest-first rows: version node (vN, current distinguished), date · author, change note · size, per-row actions (Preview / Download / Diff / Restore…). Row actions are compact but ≥44px. Restore requires a reason; restore creates N+1, never rewrites |
| **Document section tabs** (spec 007 T-10) | Per-document sub-nav: Preview · Versions · Share · Activity. The Share tab renders only for `:manage` actors (everyone else would 403) - tab visibility follows the same access rule as the route |

The Spec 013 Vision Systems family (tokens, buttons, pills, state chips,
bands, stage rail, protocol box, checkpoint card, composer, evidence rows,
count tiles - 013-D06) is a second component family for the agentic
surfaces, governed by `docs/style-guide.md` and `design/tokens.md`. Its
React mapping is decided per feature in Phase 4; see the open question in
`docs/decisions.md`. The two families do not mix on one surface without a
recorded decision.

## Component discipline (the doors)

These are the only legal ways to build UI. Everything else is a smell:

1. Buttons: only `UiButton`.
2. Form controls: only `UiField`, `UiSelect`, `UiCheckbox`, `UiTextarea`
   (hidden inputs exempt).
3. Page titles: only `UiPageHeader`.
4. Dialogs: only `UiModal`.
5. Statuses: only `UiStatus`; chips for metadata, never decoration.

## Markup rules

1. **No inline styles.** No raw hex in components - tokens only (enforced by test).
2. **Accessibility is not optional:** every control gets its label through
   the wrapper; focus-visible styles on all interactive elements; icon-only
   buttons carry an accessible name; color is never the only signal (chip +
   text); heading hierarchy is real (`h1` once, in the page header).
3. **Escape everything:** React escapes by default; raw HTML injection only
   for explicitly sanitized HTML, named and justified in the spec.
4. **Server-render first.** No spinners unless an operation exceeds ~1s;
   loading states are defined per surface, not default.
5. **Formatting helpers only** for dates, times, money, and durations.
6. **Responsive by construction:** mobile-first classes; wide tables scroll
   inside their card; multi-column grids stack below 820px; tap targets ≥ 44px.
7. Components render only what the feature contract (`03-contract.md`)
   exposes - no reaching past the page props.

## Behavior laws

1. **Every list has an empty state** - reassurance + what will make it
   non-empty ("No documents yet. Uploaded files and generated drafts will
   appear here.").
2. **Every mutation flashes a toast that names the consequence**, not the action.
3. **Irreversible actions** use the `danger` variant plus a plain-language
   consequence line beside them ("Deleting this draft removes all 4 versions
   permanently."), behind a confirmation modal.
4. **Exclusions and decisions show their reasons** - a denied request, a
   rejected draft version, a conflicted document always says why.
5. **Statuses always render via `UiStatus`.**
6. **Screens handling privileged or confidential material carry the `warn`
   banner** stating the handling rule; privilege is also a chip on the record
   itself. Toasts never repeat confidential content - they name the consequence.
7. **One primary button per view.** Navigation is links; cancellation is a link.
8. **Color is never the only signal** - chip + text, icon + label.
9. **AI-generated content is always labeled as a draft** - through the banner
   or a dedicated chip, never implied as final. No AI output is presented as
   legal advice; the drafting disclaimer lives with the output, not in a
   footnote three screens away.

## Layout

**Signed-in app (RW-U01, 2026-12-27):** an agent-first workspace. At 821px and
wider: activity rail, sidebar, and resizable panes. At 820px and narrower: one
pane at a time, a drawer for the sidebar, bottom tabs, and the chat input always
reachable. Component details are set when `specs/005-agent-workspace` is
approved.

**Public and sign-in pages:** single column, `max-width: 1120px`, generous top
offset under a fixed top bar.

## Mobile is required

Every screen, component, and pattern must work at **390px wide** as well as
desktop; this is part of "done", not polish (already required by
`planning-protocol.md`'s mockup gate).

- Design mobile-first: base classes target phones, `sm:`/`lg:` add desktop layout.
- No horizontal page scroll. Wide tables scroll inside their card; grids stack.
- Tap targets ≥ 44px; primary actions go full-width on phones.
- Nav collapses to a drawer; page titles drop to 26px.
- A new view or component is not finished until checked at 390px and desktop
  width (screenshot or browser check).

## Governance

- This doc is versioned with the code. A UI change without a standards
  change is a code smell; a standards change without code is vapor.
- The approved feature mockup (`specs/<NNN>/05-ui-mockup.html`) is the visual
  reference for that feature - when a primitive is ambiguous, build it like
  the approved mockup built it.
- Recommended [P]: a `/_patterns` catalogue route rendering every `Ui*`
  primitive in all tones/variants, so drift is visible at a glance. Add it
  with the first component batch.

## Enforced doors - architecture tests

Laws above are enforced by architecture tests (see `docs/testing.md`):

1. **No raw hex in components** - regex `/#[0-9a-fA-F]{6}\b/` fails the
   suite; use the tokens.
2. **Buttons only via `UiButton`** - raw `<button>` markup and any
   third-party button component fail outside the `Ui*` component files
   (mail templates exempt).
3. **Form controls only via the four wrappers** - raw `<input>` (except
   `type="hidden"`), `<select>`, `<textarea>`, or kit controls fail outside
   the `Ui*` component files.
4. **Page titles only via `UiPageHeader`** - raw `<h1>` fails outside the
   `Ui*` component files and the public marketing views.
5. **Modals only via `UiModal`** - hand-rolled dialogs fail.
6. **Theme token sets only** - every surface renders from a complete theme
   token set named in the contract (25 sets; Ocean Deep the default;
   user-switchable): dark and light themes alike come from tokens, never
   from per-view `dark:` variants or a `class="dark"` toggle.
   (013-D08, approved by Ian 2026-11-14.)
7. **Leak sentinels** - restricted strings named in a feature's
   `00-brief.md` (client PII, privilege markers, secrets) must never appear
   in rendered views.

### Door exemptions

Exemptions from the old app's Blade views do **not** carry over
automatically: the views no longer exist. A surface that needs an exemption
in the rewrite records it here, with the reason and the date, and the
exemption names the new component path. The old exemptions (public landing
hero heading, layout nav drawer, the two document-preview toolbar inputs,
the Spec 012 Glass/Aurora workspace and front-desk and dashboard surfaces)
are archived in `docs/decisions.md` as the pattern to follow, not as live
exemptions.

---

## Source record

Ported Dec 3, 2026 from the old PHP app's `docs/UI_Standards.md`
(`/opt/vl-spec013`). Blade component names were translated to React
component names (old names kept in parentheses for cross-reference);
Livewire polling door was dropped (no Livewire in the rewrite; the
replacement for live surfaces is an open question in `docs/decisions.md`).
The RFI-era marketing token exception (003-D01) was retired by 013-D11 and
is not carried over.
