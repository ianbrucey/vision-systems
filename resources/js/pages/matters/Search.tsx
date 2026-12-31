import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface Result {
    unit_id: string;
    document_id: string;
    page_number: number;
    ocr_run_id: string;
    text: string;
}

interface Props extends SharedProps {
    matter: { id: string; title: string };
    q: string;
    results: Result[];
    failed_pages: number;
    reading_pages: number;
    unsearchable_pages: number;
}

export default function Search() {
    const { props } = usePage<Props>();
    const [term, setTerm] = useState(props.q);

    return (
        <Authenticated>
            <p className="text-xs text-mut">
                <Link href={`/matters/${props.matter.id}`} className="hover:text-acc">
                    {props.matter.title}
                </Link>
            </p>
            <h1 className="mt-1 text-xl font-semibold">Search this matter</h1>
            <form
                className="mt-4 flex gap-2"
                onSubmit={(event) => {
                    event.preventDefault();
                    router.get(`/matters/${props.matter.id}/search`, { q: term });
                }}
            >
                <input
                    aria-label="Search words"
                    value={term}
                    onChange={(event) => setTerm(event.target.value)}
                    placeholder="Words in the documents…"
                    className="min-h-[42px] min-w-0 flex-1 rounded-lg border border-line-strong bg-bg-deep px-3 text-base outline-none focus:border-acc-line"
                />
                <button
                    type="submit"
                    className="min-h-[42px] flex-none rounded-lg bg-acc px-4 font-semibold text-btn-txt"
                >
                    Search
                </button>
            </form>

            {props.q && (
                <p className="mt-4 text-sm text-mut">
                    {props.results.length} result{props.results.length === 1 ? '' : 's'} for “
                    {props.q}”.
                    {props.reading_pages > 0 &&
                        ` ${props.reading_pages} page${props.reading_pages === 1 ? ' is' : 's are'} still being read.`}
                    {props.failed_pages > 0 &&
                        ` ${props.failed_pages} page${props.failed_pages === 1 ? '' : 's'} failed and could not be searched.`}
                </p>
            )}
            <div className="mt-3">
                {props.results.map((result) => (
                    <Link
                        key={result.unit_id}
                        href={`/matters/${props.matter.id}/documents/${result.document_id}?page=${result.page_number}&unit=${result.unit_id}&run=${result.ocr_run_id}`}
                        className="mb-2 block rounded-[10px] border border-line bg-glass-3 p-3 text-sm hover:border-acc-line"
                    >
                        <span className="block">{result.text}</span>
                        <span className="mt-1 block text-[11px] text-mut">
                            Page {result.page_number} · open the paragraph highlighted
                        </span>
                    </Link>
                ))}
            </div>
        </Authenticated>
    );
}
