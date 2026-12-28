# Vision UI design reference

This folder preserves the visual source material behind the futuristic Vision
interface so a coding agent working in `vision-systems` can see what Ian
approved, not just read token values.

It is reference material only. Nothing here is served by the app, and none of
the HTML mockups is a production component library.

## Authority order

Read the current authorities in this repository first:

1. [`docs/style-guide.md`](../../style-guide.md) for the current Glass/Aurora
   rules, color discipline, typography, state language, motion, and layout.
2. [`docs/ui-standards.md`](../../ui-standards.md) for the current component
   inventory, React and TypeScript mapping, markup rules, and enforced doors.
3. [`design/tokens.md`](../../../design/tokens.md) for the complete values of
   all 25 themes. This is the token implementation authority.
4. [`docs/decisions.md`](../../decisions.md) for decisions carried into this
   repository, including the Spec 013 decisions that remain open.

Then use this folder for the visual and historical record:

- `vision-systems-ui-mockups.html` is the expanded decision mockup: the
  panel-based workspace, Ross in the agent panel, layout presets, component
  set, and all 25 switchable themes. Open it in a browser.
- `original-glass-aurora/` is the original October 30, 2026 design package
  from `ianbrucey/vision-law`: the first style guide, component library,
  desktop agent-workflow mockup, and mobile-workspace mockup.
- `spec-013/` is the November 14, 2026 Vision Systems UI and landing-page
  specification chain from the `spec/013-vision-systems-ui` branch of
  `ianbrucey/vision-law`.

If a historical file disagrees with a current authority above, the current
authority governs until Ian deliberately changes it.

## What Ian locked

- Keep the futuristic Glass/Aurora direction: dark glass surfaces, an aurora
  wash, violet for the agent and actionable elements, and amber only where a
  human decision or unresolved risk needs attention.
- Use a calm, panel-based workspace in the shape of a code editor, with
  resizable panels and Ross in the agent panel. The agent and the record
  coexist; chat is not a detached modal with separate context.
- Keep all 25 themes and let the user choose. **Ocean Deep is the default.**
  The light themes ship in the switcher too. A theme changes token values,
  never the meaning of the signal colors.
- Do not force one layout preset. Standard, Review, and Focus remain user
  choices.
- Americana and Earth ship as the named **Heritage** family.
- The approved component set is tokens, buttons, pills, state chips, bands,
  stage rail, protocol box, checkpoint card, composer, evidence rows, and
  count tiles.
- Motion is Apple-soft: graceful transitions on one shared ease curve, with
  reduced-motion settings honored. Nothing should abruptly pop onto screen.
- Mobile-first is a gate. A surface is not finished until it works at 390px
  and desktop width, is correct at first load, and has been checked visually.
- Mockups are raw single-file HTML with assets baked in, never screenshots.
- Product UI carries no development, preview, spec, or internal-codename text.
- Components consume tokens only. Do not hard-code colors in components or
  create per-view dark/light variants.

## Decisions still open

Do not resolve these by implementation choice. Their stop conditions are in
[`docs/decisions.md`](../../decisions.md) and `spec-013/decisions.md`:

- `013-O03`: whether the Calm Series is the house direction for new surfaces.
- `013-O05`: the generic landing page's public home or domain.
- `013-O06`: whether theme choice persists server-side. Until Ian decides, it
  stays client-side and no schema or settings write is added for it.
- `RW-O07`: the exact React component directory, naming, and mapping from the
  old component families, to be decided when the first component batch lands.

Three older Spec 013 items were resolved after that package was written and
must not be treated as open, even though `spec-013/decisions.md` and the
carried-forward list in `docs/decisions.md` still show their old stop
conditions:

- `013-O01` was resolved November 15, 2026: no single forced layout preset.
- `013-O02` was resolved by the same direction: all 25 themes ship as user
  choices, including the light themes.
- `013-O04` was resolved November 15, 2026: Americana and Earth are the named
  Heritage family. Ian delegated that naming call, and the recorded decision
  was yes.

Reconciling `docs/decisions.md` and the related light-theme note in
`docs/style-guide.md` with those November 15 decisions is separate cleanup.
Until that lands, this note is the warning not to implement the stale stop
conditions for `013-O01`, `013-O02`, or `013-O04`.

## How to use the historical material

Spec 013 was written for the old Laravel application in `vision-law`. Its
design decisions, token contract, component inventory, and approval history
carry forward. Its Blade paths, old routes, test names, and framework-specific
implementation instructions do not transfer literally to this repository.
Translate them through `docs/ui-standards.md` and a current spec before coding.

The token values embedded in `spec-013/05-ui-mockup.html` are illustrative and
do not match the approved decision mockup. Never implement from those values.
Use `design/tokens.md`.

Two deliberate omissions keep one home for each fact:

- `spec-013/tokens.md` was not copied because this repository already carries
  it as `design/tokens.md`, with its December 3, 2026 porting note.
- Spec 013's `07-evidence/` folder was not copied. It remains on the
  `spec/013-vision-systems-ui` branch of `ianbrucey/vision-law`; its baseline
  evidence file alone is about 3.4 MB and is not needed to understand or
  implement the design.

## Provenance

- Original Glass/Aurora package: `ianbrucey/vision-law`, `design/`, approved
  October 30, 2026 and merged to that repository's main branch.
- Expanded decision mockup: Muse artifact `vision-systems-ui-mockups`,
  reviewed and expanded November 13-14, 2026.
- Spec 013 package: `ianbrucey/vision-law`,
  `specs/013-vision-systems-ui-landing/`, branch
  `spec/013-vision-systems-ui`; brief and landing mockup approved by Ian on
  November 14, 2026.
- This reference set was added to `vision-systems` on December 27, 2026 for
  Ian's local coding-agent handoff.
