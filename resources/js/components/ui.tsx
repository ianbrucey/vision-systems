import type { ReactNode } from 'react';

export const inputClass =
    'w-full rounded-lg border border-line-strong bg-bg-deep px-3 py-2.5 text-txt placeholder:text-mut-2 focus:border-acc-line focus:outline-2 focus:outline-acc disabled:opacity-60';

export const primaryButtonClass =
    'w-full rounded-lg bg-acc px-4 py-2.5 font-semibold text-btn-txt transition hover:bg-acc-2 focus:outline-2 focus:outline-acc disabled:opacity-60';

export const secondaryButtonClass =
    'w-full rounded-lg border border-line-strong bg-transparent px-4 py-2.5 font-semibold text-txt transition hover:border-acc-line focus:outline-2 focus:outline-acc disabled:opacity-60';

export function Field({
    label,
    htmlFor,
    error,
    children,
}: {
    label: string;
    htmlFor: string;
    error?: string;
    children: ReactNode;
}) {
    return (
        <div className="mt-4 first:mt-0">
            <label htmlFor={htmlFor} className="mb-1 block text-sm text-mut">
                {label}
            </label>
            {children}
            {error && <p className="mt-1 text-sm text-bad">{error}</p>}
        </div>
    );
}

export function StatusBanner({ status }: { status: string | null | undefined }) {
    if (!status) return null;
    return <div className="mb-4 rounded-lg border border-ok bg-ok-soft px-3 py-2.5 text-sm text-ok">{status}</div>;
}

export function Notice({ children }: { children: ReactNode }) {
    return (
        <div className="mb-4 rounded-lg border border-warn-line bg-warn-soft px-3 py-2.5 text-sm text-warn">
            {children}
        </div>
    );
}
