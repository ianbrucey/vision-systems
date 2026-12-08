import { router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    Field,
    StatusBanner,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
} from '../../components/ui';
import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface MemberRow {
    id: number;
    name: string;
    email: string;
    role: string | null;
}

interface Props extends SharedProps {
    team: { id: string; name: string };
    members: MemberRow[];
    candidates: MemberRow[];
}

export default function TeamDetail() {
    const { props } = usePage<Props>();
    const rename = useForm({ name: props.team.name });
    const addMember = useForm({ user_id: '' });

    function submitRename(event: FormEvent) {
        event.preventDefault();
        rename.patch(`/admin/teams/${props.team.id}`, { errorBag: 'update_team' });
    }

    function submitAddMember(event: FormEvent) {
        event.preventDefault();
        addMember.post(`/admin/teams/${props.team.id}/members`, {
            errorBag: 'add_member',
            onSuccess: () => addMember.reset('user_id'),
        });
    }

    function removeMember(member: MemberRow) {
        if (window.confirm(`Remove ${member.name} from ${props.team.name}?`)) {
            router.delete(`/admin/teams/${props.team.id}/members/${member.id}`);
        }
    }

    function deleteTeam() {
        if (
            window.confirm(
                `Delete team ${props.team.name}? Its members keep their accounts.`,
            )
        ) {
            router.delete(`/admin/teams/${props.team.id}`);
        }
    }

    return (
        <Authenticated>
            <h1 className="text-xl font-semibold">{props.team.name}</h1>
            <p className="mt-1 text-sm text-[#93a4bd]">
                {props.members.length} {props.members.length === 1 ? 'member' : 'members'}
            </p>

            <div className="mt-6">
                <StatusBanner status={props.status} />
            </div>

            <section className="rounded-xl border border-[#22304d] bg-[#111c30] p-5">
                <h2 className="font-medium">Rename</h2>
                <form onSubmit={submitRename} noValidate className="mt-4">
                    <Field label="Name" htmlFor="name" error={rename.errors.name}>
                        <input
                            id="name"
                            type="text"
                            value={rename.data.name}
                            onChange={(event) => rename.setData('name', event.target.value)}
                            className={inputClass}
                        />
                    </Field>
                    <button
                        type="submit"
                        disabled={rename.processing}
                        className={`${primaryButtonClass} mt-6`}
                    >
                        Save name
                    </button>
                </form>
            </section>

            <section className="mt-6 rounded-xl border border-[#22304d] bg-[#111c30] p-5">
                <h2 className="font-medium">Add a member</h2>
                {props.candidates.length === 0 ? (
                    <p className="mt-4 text-sm text-[#93a4bd]">
                        Everyone in your organization is already on this team.
                    </p>
                ) : (
                    <form onSubmit={submitAddMember} noValidate className="mt-4">
                        <Field label="Person" htmlFor="user_id" error={addMember.errors.user_id}>
                            <select
                                id="user_id"
                                value={addMember.data.user_id}
                                onChange={(event) =>
                                    addMember.setData('user_id', event.target.value)
                                }
                                className={inputClass}
                            >
                                <option value="" disabled>
                                    Choose someone
                                </option>
                                {props.candidates.map((candidate) => (
                                    <option key={candidate.id} value={candidate.id}>
                                        {candidate.name} · {candidate.email}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <button
                            type="submit"
                            disabled={addMember.processing}
                            className={`${primaryButtonClass} mt-6`}
                        >
                            Add member
                        </button>
                    </form>
                )}
            </section>

            <section className="mt-6 overflow-x-auto rounded-xl border border-[#22304d] bg-[#111c30]">
                <table className="w-full text-left text-sm">
                    <thead>
                        <tr className="border-b border-[#22304d] text-xs uppercase tracking-wide text-[#93a4bd]">
                            <th className="px-4 py-3 font-medium">Name</th>
                            <th className="px-4 py-3 font-medium">Email</th>
                            <th className="px-4 py-3 font-medium">Role</th>
                            <th className="px-4 py-3 font-medium">
                                <span className="sr-only">Actions</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {props.members.length === 0 && (
                            <tr>
                                <td colSpan={4} className="px-4 py-6 text-center text-[#93a4bd]">
                                    No members yet.
                                </td>
                            </tr>
                        )}
                        {props.members.map((member) => (
                            <tr key={member.id} className="border-b border-[#22304d] last:border-0">
                                <td className="px-4 py-3">{member.name}</td>
                                <td className="px-4 py-3 text-[#93a4bd]">{member.email}</td>
                                <td className="px-4 py-3">{member.role ?? '—'}</td>
                                <td className="px-4 py-3 text-right">
                                    <button
                                        type="button"
                                        onClick={() => removeMember(member)}
                                        className="text-[#e8a0a0] hover:underline"
                                    >
                                        Remove
                                    </button>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </section>

            <section className="mt-6 rounded-xl border border-[#3a1d1d] bg-[#111c30] p-5">
                <h2 className="font-medium text-[#e8a0a0]">Delete this team</h2>
                <p className="mt-1 text-sm text-[#93a4bd]">
                    Memberships go with the team. Member accounts are untouched.
                </p>
                <button
                    type="button"
                    onClick={deleteTeam}
                    className={`${secondaryButtonClass} mt-4`}
                >
                    Delete team
                </button>
            </section>
        </Authenticated>
    );
}
