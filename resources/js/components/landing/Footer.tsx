export default function Footer() {
    return (
        <footer>
            <div className="wrap">
                <div className="foot-grid">
                    <div className="foot-col">
                        <div className="foot-brand">
                            <span className="brand-mark" aria-hidden="true" />
                            Vision Systems
                        </div>
                    </div>
                    <div className="foot-col">
                        <h4>Platform</h4>
                        <ul>
                            <li>Ingestion &amp; OCR</li>
                            <li>Page-anchored store</li>
                            <li>Grounded agent</li>
                            <li>Audit &amp; retention</li>
                        </ul>
                    </div>
                    <div className="foot-col">
                        <h4>Packs</h4>
                        <ul>
                            <li>Vision Law</li>
                            <li>Permitting &amp; Code</li>
                            <li>Your field</li>
                        </ul>
                    </div>
                    <div className="foot-col">
                        <h4>Company</h4>
                        <ul>
                            <li>About</li>
                            <li>Security</li>
                            <li>Contact</li>
                        </ul>
                    </div>
                    <div className="foot-col">
                        <h4>Legal</h4>
                        <ul>
                            <li>Privacy</li>
                            <li>Terms</li>
                        </ul>
                    </div>
                </div>
                <p className="foot-close">
                    Vision Systems — the document platform that shows its work. Vision Law is a Vision Systems pack.
                </p>
            </div>
        </footer>
    );
}
