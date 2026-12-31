import type { ReactNode } from 'react';

export default function Guest({ children }: { children: ReactNode }) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-bg px-4 py-10 text-txt">
            <main className="w-full max-w-md rounded-[14px] border border-line-strong bg-glass-2 p-6 sm:p-8">
                <header className="mb-6">
                    <p className="text-sm font-semibold tracking-wide text-mut">Vision Systems</p>
                </header>
                {children}
            </main>
        </div>
    );
}
