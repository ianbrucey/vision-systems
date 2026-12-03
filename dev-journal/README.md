# dev-journal

The working journal. Formal decisions stay in the system and feature
documents; the journal links to them rather than replacing them. Scan it
before starting work.

```text
dev-journal/
  bug-fixes/          symptom → root cause → fix → the recurrence guard
                      No guard, no completed fix.
  domain-knowledge/   topic-named, durable findings not already in formal docs
  progress/           done / in progress / next / decisions and open threads
```

Ported from the old app's journal structure (`/opt/vl-spec013/dev-journal/`).
The old app's per-feature progress entries stay in the old repo as archive;
this journal starts empty.
