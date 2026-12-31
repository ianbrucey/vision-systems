import { Link, useForm, usePage } from '@inertiajs/react';
import { useState, type ReactNode, type SVGProps } from 'react';

import type { SharedProps } from '../types';

const iconProps = {
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.8,
    strokeLinecap: 'round',
    strokeLinejoin: 'round',
    'aria-hidden': true,
} satisfies SVGProps<SVGSVGElement>;

function ChatIcon() {
    return (
        <svg {...iconProps} className="h-5 w-5">
            <path d="M21 12a8 8 0 0 1-8 8H4l2-3a8 8 0 1 1 15-5z" />
        </svg>
    );
}

function TeamsIcon() {
    return (
        <svg {...iconProps} className="h-5 w-5">
            <circle cx="9" cy="8" r="3.5" />
            <path d="M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6M16 4.6a3.5 3.5 0 0 1 0 6.8M21 20c0-2.8-1.9-5.1-4.5-5.8" />
        </svg>
    );
}

function InviteIcon() {
    return (
        <svg {...iconProps} className="h-5 w-5">
            <rect x="3" y="5" width="18" height="14" rx="2" />
            <path d="m3 7 9 6 9-6" />
        </svg>
    );
}

function AuditIcon() {
    return (
        <svg {...iconProps} className="h-5 w-5">
            <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" />
            <path d="M14 3v5h5M9 13h6M9 17h4" />
        </svg>
    );
}

function MenuIcon() {
    return (
        <svg {...iconProps} className="h-5 w-5">
            <path d="M4 6h16M4 12h16M4 18h16" />
        </svg>
    );
}

interface NavItem {
    href: string;
    label: string;
    icon: () => ReactNode;
    adminOnly?: boolean;
}

const NAV_ITEMS: NavItem[] = [
    { href: '/dashboard', label: 'Ross', icon: ChatIcon },
    { href: '/matters', label: 'Matters', icon: AuditIcon },
    { href: '/admin/teams', label: 'Teams', icon: TeamsIcon, adminOnly: true },
    { href: '/admin/invitations', label: 'Invitations', icon: InviteIcon, adminOnly: true },
    { href: '/admin/audit-events', label: 'Audit log', icon: AuditIcon, adminOnly: true },
];

export default function Authenticated({ children }: { children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const user = props.auth.user;
    const { post } = useForm({});
    const [drawerOpen, setDrawerOpen] = useState(false);
    const isOrgAdmin = user?.role === 'org_admin';
    const items = NAV_ITEMS.filter((item) => !item.adminOnly || isOrgAdmin);
    const initials = (user?.name ?? '?')
        .split(' ')
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join('');

    const isActive = (href: string) => (href === '/dashboard' ? url === '/dashboard' : url.startsWith(href));

    const sidebar = (
        <div className="flex h-full flex-col overflow-y-auto px-3 py-3">
            <p className="px-2 text-sm font-semibold tracking-wide">Vision Systems</p>
            {user?.organizationName && <p className="px-2 pt-0.5 text-xs text-mut">{user.organizationName}</p>}
            <p className="mt-5 px-2 text-[10.5px] font-bold tracking-[0.11em] text-mut uppercase">Workspace</p>
            <nav className="mt-1.5 flex flex-col gap-1" aria-label="Workspace">
                {items.map((item) => (
                    <Link
                        key={item.href}
                        href={item.href}
                        onClick={() => setDrawerOpen(false)}
                        className={`flex min-h-10 items-center gap-2.5 rounded-lg px-2.5 text-sm transition ${
                            isActive(item.href) ? 'bg-acc-soft text-acc' : 'text-txt hover:bg-glass-2'
                        }`}
                    >
                        <item.icon />
                        {item.label}
                    </Link>
                ))}
            </nav>
            <div className="mt-auto border-t border-line pt-3">
                {user && (
                    <p className="px-2 text-sm">
                        <span className="font-medium">{user.name}</span>
                        {user.role && <span className="block text-xs text-mut">{user.role}</span>}
                    </p>
                )}
                <button
                    type="button"
                    onClick={() => post('/logout')}
                    className="mt-2 min-h-10 w-full rounded-lg border border-line-strong px-3 text-left text-sm font-medium transition hover:border-acc-line"
                >
                    Sign out
                </button>
            </div>
        </div>
    );

    return (
        <div className="min-h-dvh bg-bg text-txt lg:grid lg:grid-cols-[54px_266px_minmax(0,1fr)]">
            {/* Activity rail (desktop) */}
            <nav
                className="sticky top-0 hidden h-dvh flex-col items-center gap-1 border-r border-line bg-bg-deep py-2 lg:flex"
                aria-label="Views"
            >
                {items.map((item) => (
                    <Link
                        key={item.href}
                        href={item.href}
                        title={item.label}
                        aria-label={item.label}
                        aria-current={isActive(item.href) ? 'page' : undefined}
                        className={`grid h-11 w-11 place-items-center rounded-[10px] transition ${
                            isActive(item.href) ? 'bg-acc-soft text-acc' : 'text-mut hover:bg-glass-2 hover:text-txt'
                        }`}
                    >
                        <item.icon />
                    </Link>
                ))}
                <span className="flex-1" />
                <span
                    className="grid h-8 w-8 place-items-center rounded-full border border-acc-line bg-acc-soft text-xs font-bold text-acc"
                    title={user?.name}
                    aria-label={user ? `Signed in as ${user.name}` : undefined}
                >
                    {initials || '?'}
                </span>
            </nav>

            {/* Sidebar (desktop) */}
            <aside className="sticky top-0 hidden h-dvh border-r border-line bg-bg lg:block">{sidebar}</aside>

            {/* Sidebar drawer (phone) */}
            {drawerOpen && (
                <>
                    <button
                        type="button"
                        aria-label="Close menu"
                        className="fixed inset-0 z-30 bg-black/60 lg:hidden"
                        onClick={() => setDrawerOpen(false)}
                    />
                    <aside className="fixed inset-y-0 left-0 z-40 w-[min(86vw,330px)] border-r border-line bg-bg lg:hidden">
                        {sidebar}
                    </aside>
                </>
            )}

            <div className="flex min-w-0 flex-col">
                {/* Top bar (phone) */}
                <header className="flex min-h-[54px] items-center gap-1 border-b border-line bg-bg px-2 lg:hidden">
                    <button
                        type="button"
                        aria-label="Menu"
                        className="grid h-11 w-11 place-items-center text-mut"
                        onClick={() => setDrawerOpen(true)}
                    >
                        <MenuIcon />
                    </button>
                    <div className="min-w-0 flex-1 leading-tight">
                        <p className="truncate text-[13.5px] font-semibold">
                            {user?.organizationName ?? 'Vision Systems'}
                        </p>
                        <p className="truncate text-[11.5px] text-mut">Ask Ross, or open a view</p>
                    </div>
                </header>

                <main className="mx-auto w-full max-w-6xl flex-1 px-3 py-4 sm:px-4 lg:p-4">{children}</main>

                {/* Status bar (desktop) */}
                <footer className="sticky bottom-0 hidden items-center gap-5 overflow-hidden border-t border-line bg-bg px-3 py-1.5 text-xs whitespace-nowrap text-mut lg:flex">
                    <span>
                        <b className="font-semibold text-txt">{user?.name}</b>
                        {user?.organizationName ? ` · ${user.organizationName}` : ''}
                    </span>
                    <span>Ross opens matters, documents, and what needs you</span>
                </footer>

                {/* Bottom tabs (phone) */}
                <nav
                    className="sticky bottom-0 grid grid-cols-4 border-t border-line bg-bg-deep pb-[env(safe-area-inset-bottom)] lg:hidden"
                    aria-label="Views"
                >
                    {items.slice(0, 4).map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            aria-current={isActive(item.href) ? 'page' : undefined}
                            className={`flex min-h-[58px] flex-col items-center justify-center gap-0.5 text-[11px] ${
                                isActive(item.href) ? 'text-acc' : 'text-mut'
                            }`}
                        >
                            <item.icon />
                            {item.label}
                        </Link>
                    ))}
                </nav>
            </div>
        </div>
    );
}
