# Vision Systems: Product Intention

**Status:** Sections 1 to 9 are [D] — Ian confirmed this document as the
direction on 2026-12-28 (RW-U02). Each position in section 10 is still ruled on
one at a time, and section 11 stays [O] until Ian decides.

**Visual version:** `docs/product-intention.html` carries the same content for
reading in a browser.

**Built from:** Ian's statements of 2026-12-27; the Battle-Sim reference set
(`docs/reference/battle-sim/` on branch `docs/battle-sim-reference`), in which
`the-process.md` governs; `AGENTS.md`; `docs/product-blueprint.md`;
`docs/decisions.md`; `docs/drafting-architecture.md`; and Justice's
`docs/document-strategy-brief.md` (branch `feat/spike-s3`, awaiting approval).

---

## 1. The intention

Turn a pile of case documents into a disciplined, traceable record that shows
where a legal fight stands and what would change it, then produce a draft the
lawyer can sign without worry.

**The end-state test (Ian).** Opposing counsel writes. Ian says: "We need to
respond, what are the issues, what are our defenses." The system returns a draft
he can trust, with no wrong facts and no wrong case law, ready for his review
and signature.

Work that does not move toward passing that test is support, not the product.

## 2. Where it came from

| When | What happened |
|---|---|
| Two years ago | One question: can a legal draft be built automatically, starting from intake? |
| First version | It worked on small cases, up to a few hundred pages: intake, OCR, the user's narrative to establish intent, strategy protocols, claims broken into their smallest parts, then reassembled into a draft or a response to a motion. |
| What held it back | Hallucinations, inaccuracies, inefficiency. |
| Document handling matured | Raw text files on the machine, then a database: Datalab OCR, documents stored in sections and chunks, semantic search. Somewhat helpful. |
| This repository | The final version, built from scratch. A few thousand pages per case, answers that are accurate, and the disposition of a claim computed. |

## 3. What it is, and what it is not

A legal fight is a battle fought with words: definitions, semantics, loopholes.
Vision Law breaks the evidence, the statutes, and the definitions into their
smallest parts and treats them almost like math, so issues can be fought and
answered faster and with more force. It is **legal warfare technology**.

| It is not | Because |
|---|---|
| An administrative legal app | Matters, calendars, sharing, and storage support the fight. They are not the point. |
| A judge predictor | It computes where a claim stands on the current record. Judge discretion is branched, never scored. |
| An autonomous lawyer | The agent proposes, Ian decides. Nothing is filed, sent, or signed by the system. |
| Chat with your documents | Document processing is the supply chain. It feeds computation and drafting. |
| A drafting shortcut | Drafting is stage 14 because everything before it is what makes the draft trustworthy. |

## 4. The stack

```text
Vision Systems         generic, white-labelable document platform
└─ Vision Law          first vertical pack
   └─ The Brain        agent layer
      ├─ Ross          orchestrator
      └─ Battle-Sim    disposition computation
```

Vision Systems supplies the spine: ingestion, OCR, page-anchored storage,
retrieval with enforced citations, human review, audit. Battle-Sim is the center
of Vision Law, not the whole of it.

## 5. The three problems it solves

| Problem | What solving it means |
|---|---|
| **Case memory** | An event log, a position record, and disciplined structured state the agent must maintain. Any agent can pick up any case cold and know exactly where it stands. |
| **Evidence handling** | Every document classified, tagged, registered, and retrievable, alongside a verbatim narrative with its own provenance tier. |
| **The battlefield model** | Claims, defenses, elements, facts, gates, burdens, fetched law, and judge discretion branched, feeding simulation before drafting. |

## 6. The battlefield model in brief

| Piece | What it is |
|---|---|
| Fact atom | One atomic assertion with a truth state (established, asserted, disputed, unknown, refuted), a credence, and its provenance. A fact never silently graduates. |
| Element | A predicate that must be true for its claim to live. Pinned to fetched authority, with a burden holder and a standard of proof. |
| The burden rule | At decision time, an element still unknown resolves against whoever bears its burden. Ignorance becomes an outcome, and before decision time each unknown can be priced. |
| Claim | The AND of its elements, with OR-groups where the law gives alternative paths, plus a remedy model that computes value. |
| Gates | Limitations, standing, exhaustion, pre-suit demands. Evaluated before the merits. A failed gate ends the computation. |
| Defenses | An element attack, an affirmative defense (their elements, their burden), or a gate. The opponent runs in the same machine. |
| Judge layer | Discretion points are branches with stated bases. Outcomes are reported across branches. |

**Two layers.** Layer 1 is judgment: agents and Ian answer the semantic
questions, and each answer is recorded with its reasoning, credence, evidence,
and authorities. Layer 2 is computation: code combines only those recorded
judgments, so the same inputs give the same output every time. The legal
analogy is the special verdict form. Agents answer the interrogatories. Code
applies the form.

**Posture changes the rules.**

| Posture | How facts are treated | What kills a claim |
|---|---|---|
| Pleading | Our alleged facts are taken as true | An element missing as pleaded, or a gate |
| Summary judgment | Facts must be backed by evidence; genuine disputes survive | An element with no admissible evidence, or undisputed facts against us |
| Trial | Credence against the standard of proof; burden rule live | Any element below its threshold at decision |

A claim can be alive at pleading and dead at summary judgment. The gap between
the two is the discovery plan.

**Simulation.** The attack run finds each claim's center of gravity (the element
whose flip kills it) and the cheapest attack on it. Sensitivity analysis flips
every unknown or disputed fact both ways and ranks them by how far the outcome
moves: a discovery list with prices. The result sets the order of argument
before a word is drafted.

**What the model refuses to compute.** A witness's live credibility. A judge's
temperament. Settlement value as a single number. Anything from law it has not
fetched.

## 7. The process, stages 0 to 15

| # | Stage | What happens | Ian decides |
|---|---|---|---|
| 0 | Case opening | The arena is created: the case position and the event log start. | |
| 1 | Intake | Documents stored, OCR'd, classified, tagged, registered as evidence. Narrative captured verbatim. Failures and conflicts flagged by name. | |
| 2 | Case summary | The case as the system will reason about it. Every section sourced. Holes written as holes. | May correct |
| 3 | Intention and strategy | Posture, objectives, constraints, first theory of the case. | **Confirms posture and objectives** |
| 4 | Claims and defenses | Ours, and the ones expected from the other side, with remedies and prerequisites. | **Confirms, holds, or rejects each** |
| 5 | Controlling law | Fetched from sources with a byte-identical quotation. "No authority found" is a stored result. | |
| 6 | Elements, burdens, gates | Each claim decomposed into elements tied to stored authority. Gates and the remedy formula defined. | |
| 7 | Research | Case law per element: favorable, adverse, and near-fact. Dead ends recorded. | |
| 8 | Fact cartography | Atomic facts extracted with location and provenance tier. States assigned conservatively. | |
| 9 | Fact to element mapping | Facts lined up for and against each element. Every missing piece opened as a gap. | |
| 10 | Layer 1 assessment | Agents answer the semantic questions with reasoning, credence, and sources. An adversary argues the other side. | **Answers gray-zone and split calls** |
| 11 | Layer 2 computation | Code combines the recorded judgments: gates, elements, burden rule, remedy. Stored as reproducible snapshots. | **Reviews gray-zone results** |
| 12 | Simulation and strategy | Attack runs, sensitivity, discretion branches. The theory of the case is revised. | **Confirms or revises strategy** |
| 13 | Outline | Argument order taken from the simulation. Every node traces to elements, facts, and authorities. | **Approves the structure** |
| 14 | Draft | Written section by section from the outline, then four gates: citation, fact, adversarial, prose. | **Waives a finding on the record, or does not** |
| 15 | The opponent moves | A standing parallel track that can start at any time. Their document goes through the same machine. Court rulings are applied, not argued with. | |

Going backward is normal. Assessment sends work back to law. Simulation sends
work back to strategy and to evidence. An opponent's document reopens assessment
and computation. A correction anywhere marks everything built on it as stale.

## 8. The ten rules

1. **Intention and strategy before claims.** Claims serve an intention, and no law is gathered on an unconfirmed posture.
2. **Controlling law is retrieved, never recalled.** Missing facts are notated, never papered over. Every element carries a status.
3. **Adverse authority is hunted with the same energy as favorable authority.**
4. **Judgment is recorded as assessments in Layer 1. Deterministic code combines only those recorded judgments in Layer 2.** Never present an AI case score as computation.
5. **Burdens are the engine.** An element still unknown at decision time resolves against its burden holder, and unknowns are priced by outcome leverage to drive discovery.
6. **The opponent is modeled in the same machine,** and their documents are dissected by the same process. Court rulings are applied to the position, not argued with.
7. **Drafting comes late.** Outline order comes from the simulation, every assertion traces to facts and authorities, and citation, fact, adversarial, and prose verification gates run before Ian sees a draft.
8. **Human checkpoints are constitutional.** The agent proposes, Ian decides. Nothing is filed, sent, or signed by the system.
9. **Supersede, never rewrite.** The case history, including what we used to think, is part of the record.
10. **Document processing is the supply chain.** It exists to feed computation and trustworthy drafting, not as the product by itself.

## 9. The order the intention implies

Organize the information before the agent touches it. Nothing computes on slop.

1. **Supply chain.** Documents in, processed, stored with provenance.
2. **Evidence and case memory.** Registered evidence, the narrative, the event log, the position.
3. **Battlefield.** Claims, fetched law, elements, facts mapped.
4. **Judgment, computation, simulation.**
5. **Outline and draft,** behind the four verification gates.

Which piece gets built first is not decided in this document.

## 10. Where the documents disagree: positions

Each position is a recommendation tagged [P]. Ian rules on each one. None is
implementation authority until he does.

### P-1. What the product is

- **Disagreement:** The blueprint describes a document platform whose proving slice is matter → document → deadline → share (D-10) and says "AI is a differentiator, never a dependency." The Battle-Sim rationale says Battle-Sim is the product. Ian (Dec 27) says Vision Law is legal warfare technology with Battle-Sim at its center, not as the whole.
- **Position:** Ian's Dec 27 framing governs. Amend the blueprint: for Vision Law the Brain is the product, not an add-on. Replace D-10 with a proving slice that runs along the supply chain toward the battlefield. Deadlines, sharing, and retention stay real requirements, sequenced as support. Keep the blueprint's rule that AI never substitutes for deterministic logic; that rule is Layer 2.
- **Why:** The end-state test cannot be passed by an app that works fully without the Brain. A slice that proves deadlines and sharing proves the wrong product.

### P-2. Legal content and the generic engine

- **Disagreement:** `AGENTS.md` says nothing legal-specific lives in the engine, and also names the matter as the central object every document attaches to.
- **Position:** The engine owns one generic container that everything attaches to and that is the authorization boundary. Vision Law calls it a matter. Claims, defenses, elements, burdens, gates, authorities, assessments, and simulations belong to the Vision Law pack only.
- **Why:** White-labeling is a stated intention. The test is whether a non-legal pack could use the engine without ever touching a battlefield table.

### P-3. Agent runtime

- **Disagreement:** The rationale file, through the Nov 14 addendum, keeps the Claude Agent SDK runner as baseline and fallback. `docs/decisions.md` 015-D01 (Nov 21) says no Claude in any runner, baseline, or fallback.
- **Position:** 015-D01 governs. ADK behind the AgentRunner seam, GLM-4.7 Flash live, Gemini 3.5 Flash as fallback. Correct the rationale file.
- **Why:** It is the later decision, and it costs the intention nothing. Trust comes from enforcement in the tool layer and from the verification gates, not from any one model. That is why the seam exists.

### P-4. Where the rules are enforced (O-12-3)

- **Disagreement:** The Spec 012 brief leaves open whether the constitution is enforced by stage gates in code, by review agents, or both. The process document already says the tool layer refuses.
- **Position:** Both, with code as the floor. The service and tool layer refuses: no legal proposition without a source, no advance without stored outputs, no draft assertion without a trace. Review agents add judgment on top.
- **Why:** The first version failed on hallucination. A rule that lives only in a prompt is a request. The process document's words: enforcement, not etiquette.

### P-5. Human checkpoints (O-12-4)

- **Disagreement:** The rationale file lists "which transitions require approval" as open. The process document names six and calls them load-bearing.
- **Position:** The six are the constitutional minimum: posture (3), claim enrollment (4), gray-zone and split assessments (10 and 11), strategy (12), outline (13), finding waivers (14). The only open part is whether to add more.
- **Why:** Rule 8. Waiting is a valid state. Improvising past a checkpoint is a defect.

### P-6. Claim strength: score and band

- **Disagreement:** The process stores a per-claim score and band. The battlefield model defines only states (dead, established, open). The reference engine defines the score as the value of the weakest element group and sets the band by rule. Rule 4 forbids presenting an AI case score as computation.
- **Position:** Keep the engine's shape. A claim is as strong as its weakest link, and the band comes from how each element ended up: failed on judgment, failed only by the burden rule, open, or satisfied by default. Never blend or multiply credences into one figure. Ian sees the band, the center of gravity, and the recorded judgments it rests on, never a bare number.
- **Why:** Weakest-link is how a conjunction behaves in law, and it names the element to fight over. A blended number would be an AI opinion dressed as math.
- **Still Ian's:** the constants. See section 11.

### P-7. Credence display (O-M1)

- **Disagreement:** The rationale file lists "numeric in storage, plain bands in display" as locked on Nov 4/5, and also lists O-M1, the same question, as open.
- **Position:** Locked. Close O-M1.
- **Why:** It matches the platform law in `AGENTS.md` (confidence in plain-language bands) and keeps the arithmetic Layer 2 needs.

### P-8. Draft source of truth (O-01, RW-O12)

- **Disagreement:** The process says drafts are structured JSON blocks rendered to HTML. `AGENTS.md` and the blueprint say drafting follows a git working-copy pattern where merge is approval. `docs/drafting-architecture.md` says the canonical representation is undecided and blocks drafting work.
- **Position:** The canonical draft is structured blocks in the database. Each block carries the ids of the facts and authorities it rests on. Versions supersede, never overwrite. Keep the git pattern as the approval semantics: the agent works on a proposed version, Ian's approval is the merge, approved versions are immutable, filed and sent versions are tagged. Do not make a git repository the source of truth.
- **Why:** Rule 7 requires every assertion to trace to facts and authorities. Only links stored as data can be enforced and checked by the verification gates. The process also says files are never case state, and that re-rendering never re-drafts.
- **The stop gate stands:** `docs/drafting-architecture.md` still needs its questions answered and approved before any drafting ticket.

### P-9. Document granularity

- **Disagreement:** RW-D03 (Dec 2) records "schema per type as a type layer that grows." The Dec 22 parsing brief calls schema-per-type up front a tar pit. The rationale file says that was rejected, and also says the four pre-code document decisions are still outstanding. Justice's brief answering them exists on `feat/spike-s3`, awaiting approval.
- **Position:** Adopt the synthesis in Justice's brief. One thin spine for every document (document, section, paragraph or item) keeping page, position, and confidence. Cheap type and section-role labels from day one. Typed overlays only where a computation needs them. A fact is an assertion record linked to the spans that support or contradict it, not a smaller chunk.
- **Why:** Rule 10. Processing exists to feed computation, so depth goes where computation needs it. Determinism lives in provenance, not in perfect extraction.

### P-10. Two logs

- **Disagreement:** The process defines an append-only case event log as the case's memory. The platform defines an append-only audit trail for every sensitive read and write. No document says whether these are one thing.
- **Position:** Two records with two jobs. The audit trail answers who touched what. The case event log answers what we believed, when, and why it changed. Both are append-only.
- **Why:** Case memory is one of the three problems the product exists to solve. It has to carry reasons an agent can work from, which an access log does not.

### P-11. Open model decisions where the intention points one way

| ID | Question | Position | Why |
|---|---|---|---|
| O-M2 | Judge layer scope | Branches only. | Discretion is branched, never given a probability. |
| O-M3 | Posture modes | Posture is an input from day one. Pleading and summary judgment first, trial when a case nears it. | The gap between pleading and summary judgment is the discovery plan. |
| O-M4 | Attack simulation depth | One move deep, ranked. | Depth follows evidence of need. |
| O-M5 | Who sees results | A hard rule, not a setting: results inherit the matter's confidentiality and gray-zone review is mandatory. | Work product, and rule 8. |

## 11. Left open [O]

These are Ian's calls. The intention does not answer them, so this document does not.

| Open item | What is known |
|---|---|
| **Research sources at launch (O-12-1)** | CourtListener is reachable. Whether to acquire a licensed source is a purchasing decision. One constraint follows from rule 2: where no reputable source can be reached, the result is a stored authority gap, never a recalled citation. |
| **What real case material may leave the server** | RW-M01 (Nov 23) makes GLM-4.7 Flash the live model. The Nov 14 runtime addendum carries a Nov 5 ruling that hosted Chinese models are plumbing-test only, sample data only. If GLM falls under that ruling, the two conflict as soon as real case material is involved. Cloud OCR raises the same question, since document bytes leave the server. This needs deciding before any real case material is processed. |
| **Modeling constants** | The adversary discount (C1), the value of a by-default satisfaction (C4), the band edges (C5), the proof thresholds (0.50, 0.75, 0.90), and the gray zone (0.40 to 0.65) are conventions. The reference engine flags them as awaiting Ian's ratification. |
| **Tenancy (014-D02)** | One organization per user stands until Ian decides. |
| **Concurrent human edits to a draft (O-02)** | Undecided. Part of the drafting stop gate. |
| **When the administrative features land (O-12-6)** | Retention, sharing, and integrations are support (P-1). Their sequencing is Ian's. |

## 12. Corrections owed to the source documents

The originals in `docs/reference/battle-sim/` stay unchanged. These belong in
the rationale file, which governs how the folder is read.

- The rationale file keeps Claude as baseline and fallback. Superseded by 015-D01 (P-3).
- The rationale file lists O-M1 as open. It is locked (P-7).
- The rationale file says Justice's document strategy brief is outstanding. It exists, dated Dec 22, on `feat/spike-s3`.
- `the-process.md` stages 0 and 1 refer to an existing matter model and a document pipeline that is already built. That was the old PHP app. Here everything is built from scratch.
- `battlefield-model.md` section 2.1 says "three-valued truth state" and lists five states. It is five.

