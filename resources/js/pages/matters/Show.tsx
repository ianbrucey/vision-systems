import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent } from 'react';

import { Field, Notice, StatusBanner, inputClass, primaryButtonClass } from '../../components/ui';
import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface DocumentRow {
    id: string;
    title: string;
    kind: string | null;
    pages_total: number;
    pages_read: number;
    pages_failed: number;
    pages_processing: number;
    pages_stored: number;
}

interface Person {
    grant_id: string;
    user_id: number;
    name: string;
    email: string;
    role: string | null;
}

interface AvailablePerson {
    user_id: number;
    name: string;
    email: string;
    role: string | null;
}

interface Props extends SharedProps {
    matter: {
        id: string;
        title: string;
        description: string | null;
        lifecycle_state: string;
        classification: string;
    };
    documents: DocumentRow[];
    people: Person[];
    available_people: AvailablePerson[];
    coverage: {
        total_pages: number;
        failed_pages: number;
        reading_pages: number;
        unsearchable_pages: number;
    };
    can_write: boolean;
    can_manage_people: boolean;
}

export default function Show() {
    const { props } = usePage<Props>();
    const matter = props.matter;
    const [selectedFiles, setSelectedFiles] = useState<File[]>([]);
    const [uploadProgress, setUploadProgress] = useState<{
        current: number;
        total: number;
        name: string;
    } | null>(null);
    const [uploadError, setUploadError] = useState<string | null>(null);
    const fileInputRef = useRef<HTMLInputElement>(null);
    const grant = useForm({ user_id: '' });
    const [documents, setDocuments] = useState<DocumentRow[]>(props.documents);
    const [coverage, setCoverage] = useState(props.coverage);

    useEffect(() => {
        setDocuments(props.documents);
        setCoverage(props.coverage);
    }, [props.documents, props.coverage]);

    const hasProcessing = documents.some((document) => document.pages_processing > 0);

    useEffect(() => {
        if (!hasProcessing) return;
        let cancelled = false;
        const timer = window.setInterval(async () => {
            try {
                const response = await fetch(`/matters/${matter.id}/progress`, {
                    headers: { Accept: 'application/json' },
                    credentials: 'same-origin',
                });
                if (!response.ok || cancelled) return;
                const data: {
                    documents: Array<Omit<DocumentRow, 'title'>>;
                    coverage: Props['coverage'];
                } = await response.json();
                if (cancelled) return;
                const byId = new Map(data.documents.map((row) => [row.id, row]));
                setDocuments((current) =>
                    current.map((doc) => {
                        const next = byId.get(doc.id);
                        return next ? { ...doc, ...next } : doc;
                    }),
                );
                setCoverage(data.coverage);
            } catch {
                // Keep polling silently on transient network hiccups.
            }
        }, 1500);
        return () => {
            cancelled = true;
            window.clearInterval(timer);
        };
    }, [hasProcessing, matter.id]);

    async function uploadFiles(event: FormEvent) {
        event.preventDefault();
        if (selectedFiles.length === 0 || uploadProgress) return;
        setUploadError(null);
        const files = [...selectedFiles];
        for (let i = 0; i < files.length; i++) {
            const file = files[i];
            setUploadProgress({ current: i + 1, total: files.length, name: file.name });
            try {
                await new Promise<void>((resolve, reject) => {
                    router.post(
                        `/matters/${matter.id}/documents`,
                        { file },
                        {
                            forceFormData: true,
                            preserveScroll: true,
                            onSuccess: () => resolve(),
                            onError: (errors) => {
                                const msg = Object.values(errors)[0];
                                reject(
                                    new Error(
                                        typeof msg === 'string'
                                            ? msg
                                            : `Could not upload ${file.name}.`,
                                    ),
                                );
                            },
                            onCancel: () => resolve(),
                        },
                    );
                });
            } catch (err) {
                setUploadError(
                    err instanceof Error ? err.message : `Could not upload ${file.name}.`,
                );
            }
        }
        setUploadProgress(null);
        setSelectedFiles([]);
        if (fileInputRef.current) {
            fileInputRef.current.value = '';
        }
    }

    function addPerson(event: FormEvent) {
        event.preventDefault();
        grant.post(`/matters/${matter.id}/people`, { onSuccess: () => grant.reset() });
    }

    return (
        <Authenticated>
            <StatusBanner status={props.status} />
            <p className="text-xs text-mut">
                <Link href="/matters" className="hover:text-acc">
                    Matters
                </Link>{' '}
                · {matter.lifecycle_state}
            </p>
            <h1 className="mt-1 text-xl font-semibold">{matter.title}</h1>
            {matter.description && <p className="mt-1 text-sm text-mut">{matter.description}</p>}
            <div className="mt-3">
                <Notice>
                    {matter.classification === 'privileged'
                        ? 'Privileged. Access is limited to the people on this matter.'
                        : 'Confidential. Access is limited to the people on this matter.'}
                </Notice>
            </div>

            <section className="mt-4 rounded-[14px] border border-line bg-glass p-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <h2 className="text-sm font-semibold">Documents</h2>
                    <Link
                        href={`/matters/${matter.id}/search`}
                        className="text-sm text-acc hover:underline"
                    >
                        Search this matter
                    </Link>
                </div>
                <p className="mt-1 text-xs text-mut">
                    {coverage.total_pages} pages
                    {coverage.reading_pages > 0 && (
                        <span className="text-acc"> · {coverage.reading_pages} reading now</span>
                    )}
                    {coverage.failed_pages > 0 && (
                        <span className="text-bad">
                            {' '}
                            · {coverage.failed_pages} failed — could not be searched
                        </span>
                    )}
                    {coverage.reading_pages === 0 &&
                        coverage.failed_pages === 0 &&
                        coverage.total_pages > 0 && (
                            <span className="text-ok"> · all pages ready to search</span>
                        )}
                </p>
                {documents.length === 0 ? (
                    <p className="mt-3 text-sm text-mut">
                        No documents yet. Add the first PDF below and it will be read page by
                        page.
                    </p>
                ) : (
                    <div className="mt-2">
                        {documents.map((document) => (
                            <div
                                key={document.id}
                                className="flex min-h-[52px] items-center justify-between gap-3 border-b border-line py-3 last:border-b-0"
                            >
                                <Link
                                    href={`/matters/${matter.id}/documents/${document.id}`}
                                    className="flex min-w-0 flex-1 items-center justify-between gap-3 rounded-md py-1 hover:bg-glass-3"
                                >
                                    <span className="min-w-0 flex-1">
                                        <span className="block truncate font-medium">
                                            {document.title}
                                        </span>
                                        {document.pages_processing > 0 &&
                                            document.pages_total > 0 && (
                                                <span className="mt-1.5 block h-1 w-full max-w-[220px] overflow-hidden rounded-full bg-bg-deep">
                                                    <span
                                                        className="block h-full rounded-full bg-acc transition-all duration-300"
                                                        style={{
                                                            width: `${Math.round(((document.pages_read + document.pages_failed) / document.pages_total) * 100)}%`,
                                                        }}
                                                    />
                                                </span>
                                            )}
                                    </span>
                                    <span className="flex flex-none gap-1.5">
                                        {document.pages_failed > 0 && (
                                            <span className="rounded-full border border-bad px-2 py-0.5 text-[11px] font-bold text-bad uppercase">
                                                {document.pages_failed} failed
                                            </span>
                                        )}
                                        {document.pages_processing > 0 && (
                                            <span className="flex items-center gap-1.5 rounded-full border border-acc-line px-2 py-0.5 text-[11px] font-bold text-acc uppercase">
                                                <span
                                                    aria-hidden
                                                    className="h-1.5 w-1.5 animate-pulse rounded-full bg-acc"
                                                />
                                                Reading {document.pages_read} of{' '}
                                                {document.pages_total}
                                            </span>
                                        )}
                                        {document.pages_failed === 0 &&
                                            document.pages_processing === 0 &&
                                            document.pages_stored > 0 && (
                                                <span className="rounded-full border border-line-strong px-2 py-0.5 text-[11px] font-bold text-mut uppercase">
                                                    Stored
                                                </span>
                                            )}
                                        {document.pages_failed === 0 &&
                                            document.pages_processing === 0 &&
                                            document.pages_stored === 0 && (
                                                <span className="rounded-full border border-ok px-2 py-0.5 text-[11px] font-bold text-ok uppercase">
                                                    Ready
                                                </span>
                                            )}
                                    </span>
                                </Link>
                                {props.can_write && (
                                    <button
                                        type="button"
                                        className="flex-none text-sm text-bad hover:underline"
                                        onClick={() => {
                                            if (
                                                window.confirm(
                                                    `Remove “${document.title}” from this matter? It will be hidden from the list and search (history is preserved in the audit log).`,
                                                )
                                            ) {
                                                router.post(
                                                    `/matters/${matter.id}/documents/${document.id}/archive`,
                                                );
                                            }
                                        }}
                                    >
                                        Remove
                                    </button>
                                )}
                            </div>
                        ))}
                    </div>
                )}
                {props.can_write && (
                    <form onSubmit={uploadFiles} className="mt-4 border-t border-line pt-4">
                        <Field
                            label="Add files (PDF, Word, Excel/CSV, Markdown/Text, Images, Audio/Video, or other — up to 100 MB each)"
                            htmlFor="file"
                            error={uploadError ?? undefined}
                        >
                            <input
                                ref={fileInputRef}
                                id="file"
                                type="file"
                                multiple
                                accept=".pdf,.doc,.docx,.csv,.xls,.xlsx,.md,.markdown,.txt,.jpg,.jpeg,.png,.tif,.tiff,.bmp,.m4a,.mp3,.wav,.ogg,.flac,.webm,.mp4,*/*"
                                onChange={(event) => {
                                    setUploadError(null);
                                    setSelectedFiles(Array.from(event.target.files ?? []));
                                }}
                                className={inputClass}
                            />
                        </Field>
                        {selectedFiles.length > 1 && (
                            <p className="mt-2 text-xs text-mut">
                                {selectedFiles.length} files selected:{' '}
                                {selectedFiles.map((f) => f.name).join(', ')}
                            </p>
                        )}
                        {uploadProgress && (
                            <p className="mt-2 flex items-center gap-2 text-xs text-acc">
                                <span
                                    aria-hidden
                                    className="h-1.5 w-1.5 animate-pulse rounded-full bg-acc"
                                />
                                Uploading {uploadProgress.current} of {uploadProgress.total}:{' '}
                                {uploadProgress.name}…
                            </p>
                        )}
                        <button
                            type="submit"
                            disabled={uploadProgress !== null || selectedFiles.length === 0}
                            className={`${primaryButtonClass} mt-4 sm:w-auto`}
                        >
                            {uploadProgress
                                ? `Uploading ${uploadProgress.current} of ${uploadProgress.total}…`
                                : selectedFiles.length > 1
                                  ? `Upload ${selectedFiles.length} files`
                                  : 'Upload and read'}
                        </button>
                    </form>
                )}
            </section>

            <section className="mt-4 rounded-[14px] border border-line bg-glass p-4">
                <h2 className="text-sm font-semibold">People on this matter</h2>
                {props.people.map((person) => (
                    <div
                        key={person.grant_id}
                        className="flex min-h-[52px] items-center justify-between gap-3 border-b border-line py-2.5 last:border-b-0"
                    >
                        <span className="text-sm">
                            {person.name} · {person.email}
                            {person.role ? ` · ${person.role}` : ''}
                        </span>
                        {props.can_manage_people && (
                            <button
                                type="button"
                                className="flex-none text-sm text-bad hover:underline"
                                onClick={() => {
                                    if (
                                        window.confirm(
                                            `Remove ${person.name} from this matter? Their access ends on their next request.`,
                                        )
                                    ) {
                                        router.delete(
                                            `/matters/${matter.id}/people/${person.grant_id}`,
                                        );
                                    }
                                }}
                            >
                                Remove
                            </button>
                        )}
                    </div>
                ))}
                {props.can_manage_people &&
                    (props.available_people.length === 0 ? (
                        <p className="mt-3 text-xs text-mut">
                            Everyone in your organization already has access to this matter.
                        </p>
                    ) : (
                        <form onSubmit={addPerson} className="mt-3 flex flex-wrap items-end gap-2">
                            <div className="min-w-[200px] flex-1">
                                <Field
                                    label="Add a person (same organization)"
                                    htmlFor="user_id"
                                    error={grant.errors.user_id}
                                >
                                    <select
                                        id="user_id"
                                        value={grant.data.user_id}
                                        onChange={(event) =>
                                            grant.setData('user_id', event.target.value)
                                        }
                                        className={inputClass}
                                    >
                                        <option value="">Choose a person…</option>
                                        {props.available_people.map((person) => (
                                            <option key={person.user_id} value={person.user_id}>
                                                {person.name} ({person.email})
                                                {person.role ? ` · ${person.role}` : ''}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                            </div>
                            <button
                                type="submit"
                                disabled={grant.processing || !grant.data.user_id}
                                className="min-h-[42px] rounded-lg border border-line-strong px-4 font-semibold hover:border-acc-line disabled:opacity-50"
                            >
                                Add
                            </button>
                        </form>
                    ))}
            </section>
        </Authenticated>
    );
}
