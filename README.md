# Vision Systems

A generic AI document platform, rebuilt from zero on Laravel Rust. One
engine (ingestion and OCR, a page-anchored document store, a corpus the
platform answers from, a grounded agent that retrieves and cites, document
generation, a human review checkpoint, an audit trail over everything).
Vision Law is the first vertical pack. The agent is Ross.

## Product intention

Turn a pile of case documents into a disciplined, traceable record that shows
where a legal fight stands and what would change it, then produce a draft the
lawyer can sign without worry. (Direction **[D]**, confirmed 2026-12-28; full
text in `docs/product-intention.md` and `docs/product-intention.html`.)

**The end-state test:** Opposing counsel writes. The lawyer asks: *"We need to
respond, what are the issues, what are our defenses."* The system returns a
draft they can trust — no wrong facts, no wrong case law — ready for review
and signature. Work that does not move toward passing that test is support,
not the product.

Vision Law breaks evidence, statutes, and definitions into their smallest
parts and models them like math (**legal warfare technology**). It is **not**
an administrative legal app, a judge predictor, an autonomous lawyer, "chat
with your documents," or a drafting shortcut.

```text
Vision Systems         generic, white-labelable document platform
└─ Vision Law          first vertical pack
   └─ The Brain        agent layer
      ├─ Ross          orchestrator
      └─ Battle-Sim    disposition computation
```

### The three problems it solves

- **Case memory:** an event log, a position record, and structured state so
  any agent can pick up a case cold and know where it stands.
- **Evidence handling:** every document classified, tagged, registered, and
  retrievable, alongside a verbatim narrative with its own provenance tier.
- **The battlefield model:** claims, defenses, elements, facts, gates,
  burdens, fetched law, and judge discretion branched — feeding simulation
  before drafting.

### Core rules

1. Intention and strategy before claims; no law gathered on an unconfirmed posture.
2. Controlling law is retrieved, never recalled; missing facts are noted, never papered over.
3. Adverse authority is hunted with the same energy as favorable authority.
4. Judgment is recorded as assessments (Layer 1); deterministic code combines only those recorded judgments (Layer 2).
5. Burdens are the engine: unknowns resolve against their burden holder at decision time and are priced by leverage before then.
6. The opponent is modeled in the same machine; court rulings are applied, not argued with.
7. Drafting comes late, ordered from simulation, behind citation, fact, adversarial, and prose verification gates.
8. Human checkpoints are constitutional: the agent proposes, the human decides; nothing is filed, sent, or signed by the system.
9. Supersede, never rewrite.
10. Document processing is the supply chain that feeds computation and trustworthy drafting, not the product by itself.

### Build sequence

1. **Supply chain** — documents in, processed, stored with provenance.
2. **Evidence and case memory** — registered evidence, narrative, event log, position.
3. **Battlefield** — claims, fetched law, elements, facts mapped.
4. **Judgment, computation, simulation.**
5. **Outline and draft** — behind the four verification gates.

*(In `docs/product-intention.md`, sections 1–9 are decided **[D]**; section 10 positions remain **[P]** pending individual rulings, and section 11 items remain open **[O]**.)*

## Status

**Spike S1 (scaffold and deploy) is done on this branch (`feat/spike-s1`):** the Laravel Rust 0.2.0 scaffold builds, passes all gates, and runs on lax on staging port 3101 (systemd `vision-rust-s1.service`, Postgres `vision_rust_s1`). No product code yet. The Phase 0 gap report is merged on main; see `docs/phase-0-gap-report.md` and the S1 result in `docs/decisions.md`. Nothing merges to main without Ian's go-ahead.

- The rewrite roadmap (phases 0–6): `~/workspace/goals/vision-systems-agent-and-dashboard/files/vision-systems-rewrite-roadmap-2026-12-02.md`
- The old PHP app stays live and untouched as the reference implementation
  (`ianbrucey/vision-law`, on the lax server at `/opt/vision-law`).

## Start here

Read `AGENTS.md` first (mirrored in `CLAUDE.md`), then the docs in `docs/`:

| Doc | What it is |
| --- | --- |
| `docs/product-intention.md` | Product intention (sections 1–9 **[D]**, 10 **[P]**, 11 **[O]**; browser version at `docs/product-intention.html`). |
| `docs/product-blueprint.md` | The platform definition; system-level standing law. |
| `docs/decisions.md` | Carried decisions, superseded items, open questions. |
| `docs/build-protocol.md` | Build discipline: brief → archaeology → council artifacts → tickets → review → freeze. |
| `docs/planning-protocol.md` | How a feature moves through the states, and the mockup gate. |
| `docs/style-guide.md` | Tokens, color discipline, typography, state language. |
| `docs/ui-standards.md` | Component inventory and the doors that enforce it. |
| `docs/testing.md` | Testing strategy, quality gates, the suite rule. |
| `docs/drafting-architecture.md` | Stop gate: no drafting tickets until approved. |

Design tokens (verbatim from the Spec 013 authority) live in
`design/tokens.md`. Feature specs live in `specs/<NNN>-<slug>/`, following
the template in `specs/_template/`. The dev journal lives in `dev-journal/`.

## The order of work

Brief, then mockup, then Ian's approval, then code. Mobile-first is a gate
(verify at 390px before Ian sees anything). Work happens on `feat/<slug>`
branches; the builder never approves its own merge; nothing merges to main
without Ian's go-ahead.
