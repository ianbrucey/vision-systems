import Card from '../ui/Card';

const STEPS = [
    {
        n: '01',
        title: 'Ingest & OCR',
        body: "Bulk uploads are scanned, validated, and read — every page OCR'd with per-page confidence, low-confidence pages flagged for a human instead of silently trusted.",
    },
    {
        n: '02',
        title: 'Page-anchored store',
        body: 'Documents live as immutable, versioned pages. A fact is never just text — it carries the document, the version, and the page it sits on.',
    },
    {
        n: '03',
        title: 'A corpus you define',
        body: 'Your codes, statutes, manuals, and records form the corpus the platform answers from — scoped per organization, fenced by permissions.',
    },
    {
        n: '04',
        title: 'A grounded agent',
        body: 'On the roadmap: an agent that retrieves from that corpus and cites its pages. What it cannot ground, it marks as a gap — it never fills silence with invention.',
    },
    {
        n: '05',
        title: 'Drafts a human approves',
        body: 'Generated documents are assembled from your templates and the record, then published as immutable, gapless versions that a person reviews in the workflow.',
    },
    {
        n: '06',
        title: 'Audit over everything',
        body: 'Every view, edit, share, and export lands in an append-only audit trail — enforced by the database, not by policy.',
    },
];

export default function Platform() {
    return (
        <section id="platform">
            <div className="wrap">
                <div className="sec-head">
                    <p className="eyebrow">Platform</p>
                    <h2>One pipeline, from paper to proof.</h2>
                </div>
                <div className="grid-3">
                    {STEPS.map((step) => (
                        <Card key={step.n}>
                            <div className="step-num">{step.n}</div>
                            <h3>{step.title}</h3>
                            <p>{step.body}</p>
                        </Card>
                    ))}
                </div>
            </div>
        </section>
    );
}
