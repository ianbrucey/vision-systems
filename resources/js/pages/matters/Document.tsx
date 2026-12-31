import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { StatusBanner } from '../../components/ui';
import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface Unit {
    id: string;
    sequence: number;
    kind: string;
    text: string;
    html_content: string | null;
    external_ref: string | null;
    section_id: string | null;
    corrected_text: string | null;
    bbox: { x: number; y: number; w: number; h: number };
    confidence: number | null;
    needs_check: boolean;
    cross_page_group: string | null;
    ocr_run_id: string;
}

interface SectionRow {
    id: string;
    parent_id: string | null;
    heading_level: number;
    title: string;
    page_start: number;
    page_end: number | null;
    block_count: number;
    heading_chain: string[];
}

interface PageRow {
    id: string;
    page_number: number;
    status: string;
    failure_reason: string | null;
    units: Unit[];
    page_url: string;
    thumb_url: string;
}

interface Props extends SharedProps {
    matter: { id: string; title: string; classification: string };
    document: {
        id: string;
        title: string;
        kind: string;
        page_start: number;
        page_end: number;
    };
    sections: SectionRow[];
    pages: PageRow[];
    initial_page: number | null;
    initial_unit: string | null;
    can_write: boolean;
}

function Thumbnail({
    row,
    active,
    isPdf,
    onClick,
}: {
    row: PageRow;
    active: boolean;
    isPdf: boolean;
    onClick: () => void;
}) {
    const [imgFailed, setImgFailed] = useState(false);
    const dotClass =
        row.status === 'failed'
            ? 'bg-bad'
            : row.status === 'read'
              ? 'bg-ok'
              : row.status === 'pending' || row.status === 'processing'
                ? 'animate-pulse bg-acc'
                : 'bg-mut';

    return (
        <button
            type="button"
            onClick={onClick}
            className={`relative flex aspect-[3/4] w-16 flex-none flex-col items-center justify-center overflow-hidden rounded-lg border text-xs transition lg:w-full ${
                active
                    ? 'border-acc-line bg-acc-soft text-acc'
                    : 'border-line bg-glass-3 text-mut hover:border-line-strong hover:bg-glass-2'
            }`}
            aria-label={`Page ${row.page_number} (${row.status})`}
        >
            {isPdf && !imgFailed ? (
                <img
                    src={row.thumb_url}
                    alt={`Page ${row.page_number}`}
                    loading="lazy"
                    onError={() => setImgFailed(true)}
                    className="h-full w-full object-cover object-top"
                />
            ) : (
                <span className="font-medium">p.{row.page_number}</span>
            )}
            <span className="absolute right-1 bottom-1 left-1 flex items-center justify-between rounded bg-bg-deep/85 px-1.5 py-0.5 text-[10px] font-semibold text-txt">
                <span>{row.page_number}</span>
                <span aria-hidden className={`h-1.5 w-1.5 rounded-full ${dotClass}`} />
            </span>
        </button>
    );
}

function parseStartSeconds(html: string | null): number | null {
    if (!html) return null;
    const match = html.match(/data-start="([0-9.]+)"/);
    return match ? Number(match[1]) : null;
}

export default function Document() {
    const { props } = usePage<Props>();
    const kind = props.document.kind ?? 'pdf';
    const isPdf = kind === 'pdf';
    const isImage = kind === 'image';
    const isAudio = kind === 'audio';
    const hasMultiPages = props.pages.length > 1;

    const defaultPage =
        props.initial_page && props.pages.some((row) => row.page_number === props.initial_page)
            ? props.initial_page
            : (props.pages[0]?.page_number ?? 1);

    const [pageNumber, setPageNumber] = useState(defaultPage);
    const [unitId, setUnitId] = useState<string | null>(props.initial_unit);
    const [editingUnitId, setEditingUnitId] = useState<string | null>(null);
    const [draftCorrection, setDraftCorrection] = useState('');
    const [showToc, setShowToc] = useState(false);
    const [tab, setTab] = useState<'page' | 'text'>(
        props.initial_unit || (!isPdf && !isImage && !isAudio) ? 'text' : 'page',
    );
    const audioRef = useRef<HTMLAudioElement>(null);

    const page = props.pages.find((row) => row.page_number === pageNumber) ?? props.pages[0];
    const highlighted = page?.units.find((unit) => unit.id === unitId);

    const activeCount = props.pages.filter(
        (row) => row.status === 'pending' || row.status === 'processing',
    ).length;
    const readCount = props.pages.filter((row) => row.status === 'read').length;
    const failedCount = props.pages.filter((row) => row.status === 'failed').length;
    const lastReadRef = useRef(`${readCount}:${failedCount}:${activeCount}`);

    // Live polling inside the viewer when opened mid-processing.
    useEffect(() => {
        if (activeCount === 0) return;
        let cancelled = false;
        const timer = window.setInterval(async () => {
            try {
                const resp = await fetch(
                    `/matters/${props.matter.id}/documents/${props.document.id}/progress`,
                    { headers: { Accept: 'application/json' }, credentials: 'same-origin' },
                );
                if (!resp.ok || cancelled) return;
                const data: {
                    pages_read: number;
                    pages_failed: number;
                    pages_processing: number;
                } = await resp.json();
                const signature = `${data.pages_read}:${data.pages_failed}:${data.pages_processing}`;
                if (signature !== lastReadRef.current && !cancelled) {
                    lastReadRef.current = signature;
                    router.reload({ only: ['pages', 'sections'] });
                }
            } catch {
                // Ignore transient network hiccups during background polling.
            }
        }, 2000);
        return () => {
            cancelled = true;
            window.clearInterval(timer);
        };
    }, [activeCount, props.matter.id, props.document.id]);

    function startCorrect(unit: Unit) {
        setEditingUnitId(unit.id);
        setDraftCorrection(unit.corrected_text ?? unit.text);
    }

    function saveCorrect(unit: Unit) {
        const trimmed = draftCorrection.trim();
        if (!trimmed || trimmed === (unit.corrected_text ?? unit.text)) {
            setEditingUnitId(null);
            return;
        }
        router.post(
            `/matters/${props.matter.id}/documents/${props.document.id}/units/${unit.id}/correction`,
            { corrected_text: trimmed },
            { onSuccess: () => setEditingUnitId(null) },
        );
    }

    function seekAudio(seconds: number) {
        if (audioRef.current) {
            audioRef.current.currentTime = seconds;
            void audioRef.current.play();
        }
    }

    const showOriginalPane = isPdf || isImage || isAudio || page?.status === 'stored';

    return (
        <Authenticated>
            <StatusBanner status={props.status} />

            {/* Persistent workspace header bar: explicit Back, breadcrumb, actions */}
            <header className="flex flex-wrap items-center justify-between gap-2 border-b border-line pb-3">
                <div className="flex min-w-0 flex-wrap items-center gap-2">
                    <Link
                        href={`/matters/${props.matter.id}`}
                        className="inline-flex min-h-9 flex-none items-center gap-1.5 rounded-lg border border-line-strong px-3 text-xs font-medium text-txt hover:border-acc-line"
                    >
                        ← {props.matter.title}
                    </Link>
                    <span className="hidden text-xs text-mut sm:inline">
                        <Link href="/matters" className="hover:text-acc">
                            Matters
                        </Link>{' '}
                        / {props.matter.title} /
                    </span>
                    <span className="truncate text-sm font-semibold">{props.document.title}</span>
                    <span className="rounded-full border border-line-strong px-2 py-0.5 text-[10px] font-bold text-mut uppercase">
                        {kind}
                    </span>
                </div>

                <div className="flex flex-none items-center gap-2">
                    {props.sections.length > 0 && (
                        <button
                            type="button"
                            onClick={() => setShowToc((open) => !open)}
                            className={`min-h-9 rounded-lg border px-3 text-xs font-medium transition ${
                                showToc
                                    ? 'border-acc-line bg-acc-soft text-acc'
                                    : 'border-line-strong text-txt hover:border-acc-line'
                            }`}
                        >
                            Sections ({props.sections.length})
                        </button>
                    )}
                    {page && (
                        <a
                            href={page.page_url}
                            className="inline-flex min-h-9 items-center rounded-lg border border-line-strong px-3 text-xs font-medium text-txt hover:border-acc-line"
                        >
                            Download
                        </a>
                    )}
                    {props.can_write && (
                        <button
                            type="button"
                            className="inline-flex min-h-9 items-center rounded-lg border border-bad px-3 text-xs font-medium text-bad hover:bg-bad-soft"
                            onClick={() => {
                                if (
                                    window.confirm(
                                        `Remove “${props.document.title}” from this matter? It will be hidden from the list and search (history is preserved in the audit log).`,
                                    )
                                ) {
                                    router.post(
                                        `/matters/${props.matter.id}/documents/${props.document.id}/archive`,
                                    );
                                }
                            }}
                        >
                            Remove
                        </button>
                    )}
                </div>
            </header>

            {activeCount > 0 && (
                <div className="mt-3 flex items-center gap-2 rounded-lg border border-acc-line bg-acc-soft px-3 py-2 text-xs text-acc">
                    <span aria-hidden className="h-2 w-2 animate-pulse rounded-full bg-acc" />
                    Reading in background: {readCount} of {props.pages.length} pages ready
                    {failedCount > 0 ? ` · ${failedCount} failed` : ''} — this view updates
                    automatically.
                </div>
            )}

            {showToc && props.sections.length > 0 && (
                <nav
                    aria-label="Document sections"
                    className="mt-3 max-h-56 overflow-auto rounded-[14px] border border-line bg-glass p-3"
                >
                    <p className="mb-2 text-[10.5px] font-bold tracking-[0.1em] text-acc uppercase">
                        Table of contents
                    </p>
                    <div className="flex flex-col gap-1">
                        {props.sections.map((sec) => (
                            <button
                                key={sec.id}
                                type="button"
                                onClick={() => {
                                    setPageNumber(sec.page_start);
                                    setUnitId(null);
                                    setShowToc(false);
                                }}
                                style={{ paddingLeft: `${Math.min(sec.heading_level, 4) * 12 + 8}px` }}
                                className="flex min-h-8 items-center justify-between gap-3 rounded-md py-1 pr-2 text-left text-xs text-txt hover:bg-glass-2"
                            >
                                <span className="truncate">{sec.title}</span>
                                <span className="flex-none text-[11px] text-mut">
                                    p.{sec.page_start}
                                </span>
                            </button>
                        ))}
                    </div>
                </nav>
            )}

            {!page ? (
                <p className="mt-4 text-sm text-mut">This document has no pages yet.</p>
            ) : (
                <div
                    className={`mt-4 grid items-start gap-3 ${
                        hasMultiPages
                            ? showOriginalPane
                                ? 'lg:grid-cols-[84px_minmax(0,1.08fr)_minmax(0,1fr)]'
                                : 'lg:grid-cols-[84px_minmax(0,1fr)]'
                            : showOriginalPane
                              ? 'lg:grid-cols-[minmax(0,1.08fr)_minmax(0,1fr)]'
                              : 'lg:grid-cols-1'
                    }`}
                >
                    {hasMultiPages && (
                        <nav
                            className="flex max-h-[72vh] gap-2 overflow-auto lg:flex-col"
                            aria-label="Pages"
                        >
                            {props.pages.map((row) => (
                                <Thumbnail
                                    key={row.id}
                                    row={row}
                                    active={row.page_number === page.page_number}
                                    isPdf={isPdf}
                                    onClick={() => {
                                        setPageNumber(row.page_number);
                                        setUnitId(null);
                                    }}
                                />
                            ))}
                        </nav>
                    )}

                    {showOriginalPane && (
                        <div className="flex gap-1 lg:hidden" role="tablist" aria-label="View">
                            {(['page', 'text'] as const).map((value) => (
                                <button
                                    key={value}
                                    type="button"
                                    role="tab"
                                    aria-selected={tab === value}
                                    onClick={() => setTab(value)}
                                    className={`min-h-10 flex-1 rounded-lg border text-sm ${
                                        tab === value
                                            ? 'border-acc-line bg-acc-soft text-acc'
                                            : 'border-line text-mut'
                                    }`}
                                >
                                    {value === 'page'
                                        ? isAudio
                                            ? 'Player'
                                            : isImage
                                              ? 'Image'
                                              : 'Original'
                                        : isAudio
                                          ? 'Transcript'
                                          : 'Extracted text'}
                                </button>
                            ))}
                        </div>
                    )}

                    {showOriginalPane && (
                        <section
                            className={`overflow-hidden rounded-[14px] border border-line bg-glass ${tab === 'text' ? 'hidden lg:block' : ''}`}
                            aria-label="Original file"
                        >
                            <div className="flex items-center justify-between border-b border-line bg-glass-3 px-3.5 py-2.5">
                                <h2 className="text-[10.5px] font-bold tracking-[0.1em] text-acc uppercase">
                                    {isAudio
                                        ? 'Audio recording'
                                        : isImage
                                          ? 'Original image'
                                          : `Original · page ${page.page_number} of ${props.pages.length}`}
                                </h2>
                                <span className="text-[11px] text-mut capitalize">
                                    {page.status}
                                </span>
                            </div>

                            {isPdf ? (
                                /* Dedicated viewport wrapper keeps highlight box strictly inside the page area */
                                <div className="relative h-[68vh] w-full bg-bg-deep">
                                    <iframe
                                        title={`Page ${page.page_number}`}
                                        src={`${page.page_url}#page=1`}
                                        className="h-full w-full bg-white"
                                    />
                                    {highlighted && (
                                        <div
                                            aria-hidden
                                            className="pointer-events-none absolute rounded border-2 border-acc-2 bg-acc/10"
                                            style={{
                                                left: `${highlighted.bbox.x * 100}%`,
                                                top: `${highlighted.bbox.y * 100}%`,
                                                width: `${highlighted.bbox.w * 100}%`,
                                                height: `${highlighted.bbox.h * 100}%`,
                                            }}
                                        />
                                    )}
                                </div>
                            ) : isImage ? (
                                <div className="relative flex max-h-[68vh] items-center justify-center overflow-auto bg-bg-deep p-3">
                                    <img
                                        src={page.page_url}
                                        alt={props.document.title}
                                        className="max-h-[64vh] w-auto rounded-md object-contain"
                                    />
                                </div>
                            ) : isAudio ? (
                                <div className="p-4">
                                    <audio
                                        ref={audioRef}
                                        controls
                                        src={page.page_url}
                                        className="w-full"
                                    />
                                    <p className="mt-2 text-xs text-mut">
                                        Click any timestamped line in the transcript to jump right
                                        to that moment.
                                    </p>
                                </div>
                            ) : (
                                <div className="p-4">
                                    <p className="text-sm text-mut">
                                        This {kind} file is stored safely with its SHA-256 digest
                                        and is available to download above.
                                    </p>
                                </div>
                            )}

                            {page.status === 'failed' && page.failure_reason && (
                                <p className="border-t border-bad/40 bg-bad-soft px-3.5 py-2 text-xs text-bad">
                                    {page.failure_reason}
                                </p>
                            )}
                        </section>
                    )}

                    <section
                        className={`overflow-hidden rounded-[14px] border border-line bg-glass ${showOriginalPane && tab === 'page' ? 'hidden lg:block' : ''}`}
                        aria-label="Extracted text"
                    >
                        <div className="flex items-center justify-between border-b border-line bg-glass-3 px-3.5 py-2.5">
                            <h2 className="text-[10.5px] font-bold tracking-[0.1em] text-acc uppercase">
                                {isAudio
                                    ? 'Transcript'
                                    : isPdf
                                      ? 'Extracted text · tap to locate'
                                      : 'Structured text'}
                            </h2>
                            <span className="text-[11px] text-mut">
                                {page.units.length}{' '}
                                {page.units.length === 1 ? 'block' : 'blocks'}
                            </span>
                        </div>
                        <div className="max-h-[68vh] overflow-auto p-3">
                            {page.status === 'failed' ? (
                                <>
                                    <p className="text-sm text-bad">
                                        This page could not be read. {page.failure_reason ?? ''}
                                    </p>
                                    {props.can_write && isPdf && (
                                        <button
                                            type="button"
                                            className="mt-3 min-h-[42px] rounded-lg border border-line-strong px-4 font-semibold hover:border-acc-line"
                                            onClick={() =>
                                                router.post(
                                                    `/matters/${props.matter.id}/documents/${props.document.id}/pages/${page.id}/retry`,
                                                )
                                            }
                                        >
                                            Retry this page
                                        </button>
                                    )}
                                </>
                            ) : page.units.length === 0 ? (
                                <p className="text-sm text-mut">
                                    {page.status === 'blank'
                                        ? 'This page looks blank.'
                                        : page.status === 'stored'
                                          ? 'Stored without extracted text — preview or download the original file.'
                                          : 'Still being read…'}
                                </p>
                            ) : (
                                page.units.map((unit) => {
                                    const startSecs = isAudio
                                        ? parseStartSeconds(unit.html_content)
                                        : null;
                                    return (
                                        <div
                                            key={unit.id}
                                            className={`mb-2 rounded-[10px] border p-3 text-sm transition ${
                                                unit.id === unitId
                                                    ? 'border-acc-line bg-acc-soft'
                                                    : 'border-line bg-glass-3'
                                            }`}
                                        >
                                            <button
                                                type="button"
                                                className={`w-full text-left leading-relaxed ${
                                                    unit.kind === 'heading'
                                                        ? 'font-semibold text-txt'
                                                        : 'text-txt'
                                                }`}
                                                onClick={() => {
                                                    setUnitId(unit.id);
                                                    if (startSecs !== null) {
                                                        seekAudio(startSecs);
                                                    }
                                                }}
                                            >
                                                {unit.corrected_text ?? unit.text}
                                            </button>
                                            <p className="mt-1.5 text-[11px] text-mut">
                                                {unit.kind !== 'paragraph' ? `${unit.kind} · ` : ''}
                                                #{unit.sequence}
                                                {isPdf ? ` · p.${page.page_number}` : ''}
                                                {unit.cross_page_group && (
                                                    <span> · continues across page</span>
                                                )}
                                                {unit.needs_check && (
                                                    <span className="font-bold text-warn">
                                                        {' '}
                                                        · Check this text
                                                    </span>
                                                )}
                                            </p>
                                            {unit.corrected_text && (
                                                <p className="mt-1 text-xs text-mut">
                                                    Original: {unit.text}
                                                </p>
                                            )}
                                            <div className="mt-1.5 flex flex-wrap items-center gap-3">
                                                {props.can_write && editingUnitId !== unit.id && (
                                                    <button
                                                        type="button"
                                                        className="text-xs text-acc hover:underline"
                                                        onClick={() => startCorrect(unit)}
                                                    >
                                                        Correct this text
                                                    </button>
                                                )}
                                                <Link
                                                    href={`/matters/${props.matter.id}/documents/${props.document.id}?page=${page.page_number}&unit=${unit.id}&run=${unit.ocr_run_id}`}
                                                    className="text-xs text-mut hover:text-acc hover:underline"
                                                >
                                                    Permalink
                                                </Link>
                                            </div>
                                            {editingUnitId === unit.id && (
                                                <div className="mt-2 border-t border-line pt-2">
                                                    <p className="mb-1 text-xs text-mut">
                                                        Original stays visible: {unit.text}
                                                    </p>
                                                    <textarea
                                                        rows={3}
                                                        aria-label="Corrected text"
                                                        value={draftCorrection}
                                                        onChange={(event) =>
                                                            setDraftCorrection(event.target.value)
                                                        }
                                                        className="w-full rounded-lg border border-line-strong bg-bg-deep px-2.5 py-2 text-sm outline-none focus:border-acc-line"
                                                    />
                                                    <div className="mt-2 flex gap-2">
                                                        <button
                                                            type="button"
                                                            className="min-h-9 rounded-lg bg-acc px-3 text-xs font-semibold text-btn-txt"
                                                            onClick={() => saveCorrect(unit)}
                                                        >
                                                            Save correction
                                                        </button>
                                                        <button
                                                            type="button"
                                                            className="min-h-9 rounded-lg border border-line-strong px-3 text-xs text-mut hover:border-acc-line"
                                                            onClick={() => setEditingUnitId(null)}
                                                        >
                                                            Cancel
                                                        </button>
                                                    </div>
                                                </div>
                                            )}
                                        </div>
                                    );
                                })
                            )}
                        </div>
                    </section>
                </div>
            )}
        </Authenticated>
    );
}
