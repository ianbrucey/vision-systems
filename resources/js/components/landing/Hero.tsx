import Button from '../ui/Button';
import Card from '../ui/Card';

const STAGES = [
    { n: '01', t: 'Ingest & OCR', current: false },
    { n: '02', t: 'Page-anchored store', current: true },
    { n: '03', t: 'A corpus you define', current: false },
    { n: '04', t: 'A grounded agent', current: false },
];

export default function Hero() {
    return (
        <div className="wrap hero">
            <div className="hero-grid">
                <div>
                    <p className="eyebrow">Vision Systems</p>
                    <h1>Every document. Every answer. Traceable to the page.</h1>
                    <p className="sub">
                        Vision Systems ingests your documents, anchors every fact to the page it came from, and gives
                        your team an agent on the roadmap that answers from the record — retrieval, never recall. One
                        platform, configured for your field through vertical packs.
                    </p>
                    <div className="hero-ctas">
                        <Button href="#cta">Request access</Button>
                        <Button href="#platform" variant="ghost">
                            See how it works
                        </Button>
                    </div>
                    <p className="live-note">
                        <span className="live-dot" aria-hidden="true" />
                        Vision Law, our legal pack, is live today.
                    </p>
                </div>

                <Card className="vignette">
                    <div className="vignette-head">
                        <span className="vdot" aria-hidden="true" />
                        Illustration
                    </div>
                    <div className="rail">
                        {STAGES.map((stage) => (
                            <div key={stage.n} className={`stage-cell${stage.current ? ' current' : ''}`}>
                                <div className="n">{stage.n}</div>
                                <div className="t">{stage.t}</div>
                            </div>
                        ))}
                    </div>
                    <div className="evidence">
                        <div className="ev-row">
                            <div className="ev-main">
                                <div className="ev-title">Building code — Chapter 15, Egress</div>
                                <div className="ev-meta">142 pages · OCR confidence high</div>
                            </div>
                            <span className="page-chip">p. 87</span>
                        </div>
                        <div className="ev-row">
                            <div className="ev-main">
                                <div className="ev-title">Services agreement — executed copy</div>
                                <div className="ev-meta">38 pages · version 3</div>
                            </div>
                            <span className="page-chip">p. 12</span>
                        </div>
                        <div className="ev-row">
                            <div className="ev-main">
                                <div className="ev-title">Inspection report — March intake</div>
                                <div className="ev-meta">26 pages · 2 pages flagged for review</div>
                            </div>
                            <span className="flag-mark">Flagged</span>
                            <span className="page-chip">p. 4</span>
                        </div>
                    </div>
                    <div className="tiles">
                        <div className="tile">
                            <div className="num">142</div>
                            <div className="lbl">pages anchored</div>
                        </div>
                        <div className="tile">
                            <div className="num">3</div>
                            <div className="lbl">facts cited</div>
                        </div>
                        <div className="tile">
                            <div className="num">1</div>
                            <div className="lbl">gap flagged</div>
                        </div>
                    </div>
                </Card>
            </div>
        </div>
    );
}
