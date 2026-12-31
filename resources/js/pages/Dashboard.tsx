import { Link, usePage } from '@inertiajs/react';

import { StatusBanner } from '../components/ui';
import Authenticated from '../layouts/Authenticated';
import type { SharedProps } from '../types';

interface Props extends SharedProps {
    name: string;
    email: string;
    organizationName: string | null;
    role: string | null;
}

function Pane({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className="flex min-h-0 flex-col overflow-hidden rounded-[14px] border border-line bg-glass">
            <header className="flex min-h-11 items-center border-b border-line bg-glass-3 px-3.5">
                <h2 className="truncate text-[13.5px] font-semibold">{title}</h2>
            </header>
            <div className="flex-1 overflow-auto p-4">{children}</div>
        </section>
    );
}

export default function Dashboard() {
    const { props } = usePage<Props>();

    return (
        <Authenticated>
            <StatusBanner status={props.status} />

            <div className="grid gap-3 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]">
                <Pane title="Ross">
                    <p className="text-[10.5px] font-bold tracking-[0.1em] text-acc uppercase">Ross</p>
                    <p className="mt-1 text-sm">
                        Hello, {props.name}. When Ross is connected, you will ask here — about a matter, a document, or
                        what is waiting on you — and Ross will open it as a pane beside this chat. You can always open
                        matters and documents by hand instead.
                    </p>
                    <p className="mt-3 text-sm text-mut">
                        No conversation yet. Nothing is filed, sent, or decided without you.
                    </p>
                    <form className="mt-4" aria-disabled="true">
                        <div className="flex items-end gap-1.5 rounded-2xl border border-acc-line bg-bg-deep p-1.5 opacity-60">
                            <textarea
                                rows={1}
                                disabled
                                aria-label="Ask Ross"
                                placeholder="Ross isn't connected yet"
                                className="min-w-0 flex-1 resize-none bg-transparent px-2 py-2 text-base outline-none"
                            />
                            <button
                                type="button"
                                disabled
                                aria-label="Send"
                                className="grid h-[42px] w-[42px] flex-none place-items-center rounded-xl bg-acc font-bold text-btn-txt"
                            >
                                ↑
                            </button>
                        </div>
                    </form>
                </Pane>

                <div className="grid gap-3">
                    <Pane title="Matters">
                        <p className="text-sm text-mut">
                            Every document, deadline, and decision belongs to a matter. Create a
                            matter and upload PDFs to start reading them page by page.
                        </p>
                        <p className="mt-3 text-sm text-mut">
                            {props.organizationName ?? 'No organization yet'}
                            {props.role ? ` · ${props.role}` : ''}
                        </p>
                        <p className="mt-3">
                            <Link href="/matters" className="text-sm font-semibold text-acc hover:underline">
                                Open matters
                            </Link>
                        </p>
                    </Pane>

                    <Pane title="Where we stand">
                        <p className="text-sm text-mut">
                            Nothing computed yet. A case position appears here once a matter has documents: where the
                            fight stands, what would change it, and what is still unread — stated plainly, never papered
                            over.
                        </p>
                    </Pane>
                </div>
            </div>
        </Authenticated>
    );
}
