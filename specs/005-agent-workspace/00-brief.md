# 005 - Agent workspace - Brief

**Status:** APPROVED by Ian, 2026-12-28. Ian approved revision 2 of
`05-ui-mockup.html` as the workspace vibe ("this needs to be the vibe") and
confirmed the product intention as the direction in the same session. The
mockup is the visual contract; code follows it. Approval recorded in
`05-ui.md` and `docs/decisions.md` (RW-U02, RW-U03).

## Goal

One workspace, phone first, where Ross takes you anywhere you ask and everything
opens as a pane you can also reach by hand.

## Design

| | Desktop (821px and wider) | Phone |
|---|---|---|
| Navigate | Ask Ross, activity rail, or sidebar | Ask Ross, bottom tabs, or drawer |
| Panes | Up to 3 side by side; resize, maximize, close | One at a time |
| Chat | A pane with a main chat and side chats | A tab; the input stays on every screen |
| Decisions | Amber cards with fixed buttons | Same, plus a "Needs you" tab with a count |
| Case position | Status bar | Shown in the case pane (not yet in mockup) |

Borrowed from Meta's Muse: one continuing chat with side chats, visible activity,
fixed approval cards for consequential steps (https://introducing-muse.com/).
Borrowed from VS Code: rail, sidebar, panes, status bar.

## Claims

| ID | Capability | Verdict |
|---|---|---|
| W1 | Every view is reachable by asking and by tapping | Each view opens both ways at 390px and desktop |
| W2 | A citation opens its source | Tapping it shows the document with that paragraph highlighted |
| W3 | Only the user decides | A decision changes only from its card button, never from chat text |
| W4 | Access follows the matter | Ross and every pane show only what the user may open |

## Effect on 004

004 keeps its data, permissions, and processing. Its screens become panes here:
matters, documents, document viewer, search, people. Build order: this shell with
the 004 panes first. Battle-Sim and draft panes are design intent only, and no
shell control for them ships until they work.

## Open [O]

- Ross is not built. Until the agent service is connected, asking can only
  navigate and search. Whether the first release connects the agent is open.
- "Mobile apps": installable web app first, or native wrappers. Not decided.
- Voice input is shown in the mockup; nothing is built for it.

## Not in this brief

Saved layouts and layout presets (013-O01), theme switching, notifications.
