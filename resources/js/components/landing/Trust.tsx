import { usePage } from '@inertiajs/react';

import Card from '../ui/Card';
import RequestAccessForm from './RequestAccessForm';

export default function Trust() {
    const { access_requested } = usePage().flash;

    return (
        <section id="trust">
            <div className="wrap">
                <div className="sec-head">
                    <p className="eyebrow">Trust</p>
                    <h2>Built to be believed.</h2>
                </div>
                <div className="grid-4">
                    <Card className="trust-card">
                        <h3>Append-only audit</h3>
                        <p>
                            Every action is recorded in a hash-chained log the database itself refuses to rewrite. If it
                            isn&apos;t logged, it didn&apos;t happen.
                        </p>
                    </Card>
                    <Card className="trust-card">
                        <h3>Retention that holds</h3>
                        <p>
                            Versioned retention policies with legal holds that block deletion and disposition — and a
                            tombstone when destruction is approved under dual control.
                        </p>
                    </Card>
                    <Card className="trust-card">
                        <h3>Access with fences</h3>
                        <p>
                            Organizations, teams, and per-record grants. People see exactly what they are granted —
                            denial never leaks existence.
                        </p>
                    </Card>
                    <Card className="trust-card">
                        <h3>Your data stays yours</h3>
                        <p>
                            Full export of your original files at any time, delivered as an encrypted package with a
                            signed manifest. No lock-in, no hostage data.
                        </p>
                    </Card>
                </div>

                <Card className="cta-card">
                    <div id="cta">
                        <h2>Put your documents to work.</h2>
                        <p>
                            Tell us about your field and your corpus. We will show you the platform running on material
                            shaped like yours.
                        </p>
                        {typeof access_requested === 'string' ? (
                            <p className="access-confirm" role="status">
                                {access_requested}
                            </p>
                        ) : (
                            <RequestAccessForm />
                        )}
                    </div>
                </Card>
            </div>
        </section>
    );
}
