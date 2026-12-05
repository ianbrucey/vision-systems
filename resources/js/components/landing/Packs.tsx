import Card from '../ui/Card';

export default function Packs() {
    return (
        <section id="packs">
            <div className="wrap">
                <div className="sec-head">
                    <p className="eyebrow">Packs</p>
                    <h2>One platform, many fields</h2>
                    <p>
                        A pack gives the platform its corpus, its templates, and its workflow for one field. The engine
                        — ingestion, anchoring, grounding, audit — never changes.
                    </p>
                </div>
                <div className="grid-3">
                    <Card className="pack-card">
                        <span className="pill">Legal</span>
                        <h3>Vision Law</h3>
                        <p>
                            Matter management, document intelligence, deadline rules with citations, and drafting with a
                            human checkpoint — for firms, corporate legal departments, and government agencies.
                        </p>
                        <span className="status-chip live">
                            <span className="sdot" aria-hidden="true" />
                            First pack · live
                        </span>
                    </Card>
                    <Card className="pack-card">
                        <span className="pill">Government</span>
                        <h3>Permitting &amp; Code</h3>
                        <p>
                            Plan review and code questions answered against your municipal code and adopted standards,
                            with the same page-level traceability.
                        </p>
                        <span className="status-chip">
                            <span className="sdot" aria-hidden="true" />
                            In development
                        </span>
                    </Card>
                    <Card className="pack-card">
                        <span className="pill">Packs</span>
                        <h3>Your field</h3>
                        <p>
                            If your work runs on documents and rules, a pack is corpus + templates + workflow on the
                            same platform. Nothing about the engine is legal-specific.
                        </p>
                        <span className="status-chip ghost">
                            <span className="sdot" aria-hidden="true" />
                            The pattern
                        </span>
                    </Card>
                </div>
            </div>
        </section>
    );
}
