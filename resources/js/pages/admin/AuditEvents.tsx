import { Link, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, StatusBanner, inputClass, primaryButtonClass } from '../../components/ui';
import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface AuditEventRow {
    id: string;
    event: string;
    actor_id: number | null;
    actor_email: string | null;
    auditable_type: string | null;
    auditable_id: string | null;
    ip: string | null;
    payload: Record<string, unknown>;
    created_at: string;
}

interface Props extends SharedProps {
    events: AuditEventRow[];
    filters: { event: string; actor: string };
    pagination: {
        current_page: number;
        last_page: number;
        total: number;
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    orgName: string | null;
}

export default function AuditEvents() {
    const { props } = usePage<Props>();
    const { data, setData } = useForm({
        event: props.filters.event,
        actor: props.filters.actor,
    });

    function applyFilters(event: FormEvent) {
        event.preventDefault();
        router.get('/admin/audit-events', { event: data.event, actor: data.actor });
    }

    return (
        <Authenticated>
            <h1 className="text-xl font-semibold">Audit log</h1>
            <p className="mt-1 text-sm text-mut">
                {props.orgName ?? 'Your organization'} · {props.pagination.total}{' '}
                {props.pagination.total === 1 ? 'event' : 'events'} · Append-only: rows are never edited or deleted.
            </p>

            <div className="mt-6">
                <StatusBanner status={props.status} />
            </div>

            <section className="rounded-xl border border-line-strong bg-glass-2 p-5">
                <form onSubmit={applyFilters} noValidate>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label="Event" htmlFor="event">
                            <input
                                id="event"
                                type="text"
                                placeholder="team.created"
                                value={data.event}
                                onChange={(event) => setData('event', event.target.value)}
                                className={inputClass}
                            />
                        </Field>
                        <Field label="Actor email" htmlFor="actor">
                            <input
                                id="actor"
                                type="text"
                                placeholder="colleague@example.com"
                                value={data.actor}
                                onChange={(event) => setData('actor', event.target.value)}
                                className={inputClass}
                            />
                        </Field>
                    </div>
                    <div className="mt-6 flex items-center gap-4">
                        <button type="submit" className={primaryButtonClass}>
                            Apply filters
                        </button>
                        {(props.filters.event !== '' || props.filters.actor !== '') && (
                            <Link href="/admin/audit-events" className="text-sm text-acc hover:underline">
                                Clear filters
                            </Link>
                        )}
                    </div>
                </form>
            </section>

            <section className="mt-6 overflow-x-auto rounded-xl border border-line-strong bg-glass-2">
                <table className="w-full text-left text-sm">
                    <thead>
                        <tr className="border-b border-line-strong text-xs uppercase tracking-wide text-mut">
                            <th className="px-4 py-3 font-medium">When</th>
                            <th className="px-4 py-3 font-medium">Event</th>
                            <th className="px-4 py-3 font-medium">Actor</th>
                            <th className="px-4 py-3 font-medium">About</th>
                            <th className="px-4 py-3 font-medium">Details</th>
                        </tr>
                    </thead>
                    <tbody>
                        {props.events.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-4 py-6 text-center text-mut">
                                    No events match these filters.
                                </td>
                            </tr>
                        )}
                        {props.events.map((event) => (
                            <tr key={event.id} className="border-b border-line-strong last:border-0">
                                <td className="whitespace-nowrap px-4 py-3 text-mut">
                                    {new Date(event.created_at).toLocaleString(undefined, {
                                        month: 'short',
                                        day: 'numeric',
                                        hour: 'numeric',
                                        minute: '2-digit',
                                    })}
                                </td>
                                <td className="px-4 py-3 font-mono text-xs">{event.event}</td>
                                <td className="px-4 py-3">
                                    {event.actor_email ?? 'System'}
                                    {event.ip && <span className="block text-xs text-mut">{event.ip}</span>}
                                </td>
                                <td className="px-4 py-3 text-mut">
                                    {event.auditable_type
                                        ? `${event.auditable_type} · ${event.auditable_id?.slice(0, 8)}`
                                        : '—'}
                                </td>
                                <td className="px-4 py-3">
                                    <details>
                                        <summary className="cursor-pointer text-acc hover:underline">Payload</summary>
                                        <pre className="mt-2 max-w-xs overflow-x-auto rounded bg-bg-deep p-2 font-mono text-xs text-mut">
                                            {JSON.stringify(event.payload, null, 2)}
                                        </pre>
                                    </details>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </section>

            {props.pagination.last_page > 1 && (
                <div className="mt-4 flex items-center justify-between text-sm">
                    <span className="text-mut">
                        Page {props.pagination.current_page} of {props.pagination.last_page}
                    </span>
                    <div className="flex gap-3">
                        {props.pagination.prev_page_url ? (
                            <Link href={props.pagination.prev_page_url} className="text-acc hover:underline">
                                Previous
                            </Link>
                        ) : (
                            <span className="text-mut-2">Previous</span>
                        )}
                        {props.pagination.next_page_url ? (
                            <Link href={props.pagination.next_page_url} className="text-acc hover:underline">
                                Next
                            </Link>
                        ) : (
                            <span className="text-mut-2">Next</span>
                        )}
                    </div>
                </div>
            )}
        </Authenticated>
    );
}
