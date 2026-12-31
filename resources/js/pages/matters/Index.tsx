import { Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, StatusBanner, inputClass, primaryButtonClass } from '../../components/ui';
import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface MatterRow {
    id: string;
    title: string;
    lifecycle_state: string;
    classification: string;
    document_count: number;
    failed_pages: number;
}

interface Props extends SharedProps {
    matters: MatterRow[];
    can_create: boolean;
}

export default function Index() {
    const { props } = usePage<Props>();
    const { data, setData, post, processing, errors, reset } = useForm({
        title: '',
        description: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/matters', { onSuccess: () => reset() });
    }

    return (
        <Authenticated>
            <StatusBanner status={props.status} />
            <h1 className="text-xl font-semibold">Matters</h1>
            <p className="mt-1 text-sm text-mut">
                Every document belongs to a matter. You see the matters you created or were
                given access to.
            </p>

            {props.can_create && (
                <section className="mt-5 rounded-[14px] border border-line bg-glass p-4">
                    <h2 className="text-sm font-semibold">New matter</h2>
                    <form onSubmit={submit} noValidate className="mt-3">
                        <Field label="Title" htmlFor="title" error={errors.title}>
                            <input
                                id="title"
                                type="text"
                                value={data.title}
                                onChange={(event) => setData('title', event.target.value)}
                                className={inputClass}
                            />
                        </Field>
                        <Field label="Description (optional)" htmlFor="description">
                            <input
                                id="description"
                                type="text"
                                value={data.description}
                                onChange={(event) => setData('description', event.target.value)}
                                className={inputClass}
                            />
                        </Field>
                        <button
                            type="submit"
                            disabled={processing}
                            className={`${primaryButtonClass} mt-5 sm:w-auto`}
                        >
                            Create matter
                        </button>
                    </form>
                </section>
            )}

            <section className="mt-5 overflow-hidden rounded-[14px] border border-line bg-glass">
                {props.matters.length === 0 ? (
                    <p className="p-4 text-sm text-mut">
                        No matters yet. Create the first one above, and its documents will live
                        here.
                    </p>
                ) : (
                    props.matters.map((matter) => (
                        <Link
                            key={matter.id}
                            href={`/matters/${matter.id}`}
                            className="flex min-h-[52px] items-center justify-between gap-3 border-b border-line px-4 py-3 last:border-b-0 hover:bg-glass-3"
                        >
                            <span>
                                <span className="block font-medium">{matter.title}</span>
                                <span className="block text-xs text-mut">
                                    {matter.document_count} documents · {matter.lifecycle_state}
                                </span>
                            </span>
                            {matter.failed_pages > 0 && (
                                <span className="flex-none rounded-full border border-bad px-2 py-0.5 text-[11px] font-bold text-bad uppercase">
                                    {matter.failed_pages} pages need attention
                                </span>
                            )}
                        </Link>
                    ))
                )}
            </section>
        </Authenticated>
    );
}
