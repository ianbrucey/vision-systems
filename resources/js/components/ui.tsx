import type { ReactNode } from 'react';

export const inputClass =
    'w-full rounded-lg border border-[#22304d] bg-[#0f1930] px-3 py-2.5 text-[#e8eef7] placeholder:text-[#93a4bd]/60 focus:border-[#5b8def] focus:outline-2 focus:outline-[#5b8def] disabled:opacity-60';

export const primaryButtonClass =
    'w-full rounded-lg bg-[#5b8def] px-4 py-2.5 font-semibold text-white transition hover:bg-[#4a7de0] focus:outline-2 focus:outline-[#5b8def] disabled:opacity-60';

export const secondaryButtonClass =
    'w-full rounded-lg border border-[#22304d] bg-transparent px-4 py-2.5 font-semibold text-[#e8eef7] transition hover:border-[#5b8def] focus:outline-2 focus:outline-[#5b8def] disabled:opacity-60';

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
            <label htmlFor={htmlFor} className="mb-1 block text-sm text-[#93a4bd]">
                {label}
            </label>
            {children}
            {error && <p className="mt-1 text-sm text-[#e06565]">{error}</p>}
        </div>
    );
}

export function StatusBanner({ status }: { status: string | null | undefined }) {
    if (!status) return null;
    return (
        <div className="mb-4 rounded-lg border border-[#1f5c3d] bg-[#123524] px-3 py-2.5 text-sm text-[#8fd7ae]">
            {status}
        </div>
    );
}

export function Notice({ children }: { children: ReactNode }) {
    return (
        <div className="mb-4 rounded-lg border border-[#5c4a1f] bg-[#2a2113] px-3 py-2.5 text-sm text-[#e8c88a]">
            {children}
        </div>
    );
}
