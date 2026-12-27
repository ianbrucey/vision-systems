import { Link, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, StatusBanner, inputClass, primaryButtonClass } from '../../components/ui';
import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface TeamRow {
    id: string;
    name: string;
    member_count: number;
    created_at: string;
}

interface Props extends SharedProps {
    teams: TeamRow[];
    orgName: string | null;
}

export default function Teams() {
    const { props } = usePage<Props>();
    const { data, setData, post, processing, errors, reset } = useForm({
        name: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/admin/teams', {
            errorBag: 'create_team',
            onSuccess: () => reset('name'),
        });
    }

    function remove(id: string, name: string) {
        if (window.confirm(`Delete team ${name}? Its members keep their accounts.`)) {
            router.delete(`/admin/teams/${id}`);
        }
    }

    return (
        <Authenticated>
            <h1 className="text-xl font-semibold">Teams</h1>
            <p className="mt-1 text-sm text-[#93a4bd]">
                {props.orgName ?? 'Your organization'} · Teams group people inside your
                organization. Team names are unique.
            </p>

            <div className="mt-6">
                <StatusBanner status={props.status} />
            </div>

            <section className="rounded-xl border border-[#22304d] bg-[#111c30] p-5">
                <h2 className="font-medium">Create a team</h2>
                <form onSubmit={submit} noValidate className="mt-4">
                    <Field label="Name" htmlFor="name" error={errors.name}>
                        <input
                            id="name"
                            type="text"
                            placeholder="Discovery"
                            value={data.name}
                            onChange={(event) => setData('name', event.target.value)}
                            className={inputClass}
                        />
                    </Field>

                    <button
                        type="submit"
                        disabled={processing}
                        className={`${primaryButtonClass} mt-6`}
                    >
                        Create team
                    </button>
                </form>
            </section>

            <section className="mt-6 overflow-x-auto rounded-xl border border-[#22304d] bg-[#111c30]">
                <table className="w-full text-left text-sm">
                    <thead>
                        <tr className="border-b border-[#22304d] text-xs uppercase tracking-wide text-[#93a4bd]">
                            <th className="px-4 py-3 font-medium">Name</th>
                            <th className="px-4 py-3 font-medium">Members</th>
                            <th className="px-4 py-3 font-medium">Created</th>
                            <th className="px-4 py-3 font-medium">
                                <span className="sr-only">Actions</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {props.teams.length === 0 && (
                            <tr>
                                <td colSpan={4} className="px-4 py-6 text-center text-[#93a4bd]">
                                    No teams yet.
                                </td>
                            </tr>
                        )}
                        {props.teams.map((team) => (
                            <tr key={team.id} className="border-b border-[#22304d] last:border-0">
                                <td className="px-4 py-3">
                                    <Link
                                        href={`/admin/teams/${team.id}`}
                                        className="text-[#5b8def] hover:underline"
                                    >
                                        {team.name}
                                    </Link>
                                </td>
                                <td className="px-4 py-3">{team.member_count}</td>
                                <td className="px-4 py-3 text-[#93a4bd]">
                                    {new Date(team.created_at).toLocaleDateString(undefined, {
                                        month: 'short',
                                        day: 'numeric',
                                        year: 'numeric',
                                    })}
                                </td>
                                <td className="px-4 py-3 text-right">
                                    <button
                                        type="button"
                                        onClick={() => remove(team.id, team.name)}
                                        className="text-[#e8a0a0] hover:underline"
                                    >
                                        Delete
                                    </button>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </section>
        </Authenticated>
    );
}
