import { Link, useForm, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export default function Authenticated({ children }: { children: ReactNode }) {
    const { props } = usePage<SharedProps>();
    const user = props.auth.user;
    const { post } = useForm({});
    const isOrgAdmin = user?.role === 'org_admin';

    return (
        <div className="min-h-screen bg-[#0b1220] text-[#e8eef7]">
            <header className="flex items-center justify-between border-b border-[#22304d] bg-[#111c30] px-4 py-3 sm:px-6">
                <Link href="/dashboard" className="text-sm font-semibold tracking-wide">
                    Vision Systems
                </Link>
                <div className="flex items-center gap-4 text-sm">
                    {user && (
                        <span className="text-[#93a4bd]">
                            {user.name}
                            {user.organizationName ? ` · ${user.organizationName}` : ''}
                        </span>
                    )}
                    <button
                        type="button"
                        onClick={() => post('/logout')}
                        className="rounded-lg border border-[#22304d] px-3 py-1.5 text-sm font-medium transition hover:border-[#5b8def]"
                    >
                        Sign out
                    </button>
                </div>
            </header>
            <nav className="border-b border-[#22304d] bg-[#0f1930] px-4 py-2 text-sm sm:px-6">
                <div className="mx-auto flex w-full max-w-3xl gap-5">
                    <Link href="/dashboard" className="text-[#93a4bd] hover:text-[#e8eef7]">
                        Dashboard
                    </Link>
                    {isOrgAdmin && (
                        <>
                            <Link
                                href="/admin/teams"
                                className="text-[#93a4bd] hover:text-[#e8eef7]"
                            >
                                Teams
                            </Link>
                            <Link
                                href="/admin/invitations"
                                className="text-[#93a4bd] hover:text-[#e8eef7]"
                            >
                                Invitations
                            </Link>
                            <Link
                                href="/admin/audit-events"
                                className="text-[#93a4bd] hover:text-[#e8eef7]"
                            >
                                Audit log
                            </Link>
                        </>
                    )}
                </div>
            </nav>
            <main className="mx-auto w-full max-w-3xl px-4 py-8 sm:px-6">{children}</main>
        </div>
    );
}
