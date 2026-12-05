import type { ReactNode } from 'react';

export default function Guest({ children }: { children: ReactNode }) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-[#0b1220] px-4 py-10 text-[#e8eef7]">
            <main className="w-full max-w-md rounded-xl border border-[#22304d] bg-[#111c30] p-6 sm:p-8">
                <header className="mb-6">
                    <p className="text-sm font-semibold tracking-wide text-[#93a4bd]">Vision Systems</p>
                </header>
                {children}
            </main>
        </div>
    );
}
