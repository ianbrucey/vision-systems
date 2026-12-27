import { router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, StatusBanner, inputClass, primaryButtonClass } from '../../components/ui';
import Authenticated from '../../layouts/Authenticated';
import type { SharedProps } from '../../types';

interface InvitationRow {
    id: string;
    email: string;
    role: string;
    matter_id: string | null;
    status: 'pending' | 'accepted' | 'revoked' | 'expired';
    expires_at: string;
    created_at: string;
}

interface Props extends SharedProps {
    invitations: InvitationRow[];
    roleOptions: string[];
    orgName: string | null;
}

const statusClass: Record<InvitationRow['status'], string> = {
    pending: 'bg-[#1c2c47] text-[#a9c2ec]',
    accepted: 'bg-[#123524] text-[#8fd7ae]',
    revoked: 'bg-[#3a1d1d] text-[#e8a0a0]',
    expired: 'bg-[#3a1d1d] text-[#e8a0a0]',
};

export default function Invitations() {
    const { props } = usePage<Props>();
    const { data, setData, post, processing, errors, reset } = useForm({
        email: '',
        // Never default to org_admin: an admin must choose that role
        // deliberately, not inherit it from option ordering.
        role: props.roleOptions.includes('attorney')
            ? 'attorney'
            : (props.roleOptions.find((role) => role !== 'org_admin') ?? 'attorney'),
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/admin/invitations', {
            errorBag: 'create_invitation',
            onSuccess: () => reset('email'),
        });
    }

    function revoke(id: string) {
        if (window.confirm('Revoke this invitation? The link will stop working.')) {
            router.delete(`/admin/invitations/${id}`);
        }
    }

    return (
        <Authenticated>
            <h1 className="text-xl font-semibold">Invitations</h1>
            <p className="mt-1 text-sm text-[#93a4bd]">
                {props.orgName ?? 'Your organization'} · Invitations last 7 days and can only be
                used once.
            </p>

            <div className="mt-6">
                <StatusBanner status={props.status} />
            </div>

            {props.invitationAcceptUrl && (
                <div className="mb-6 rounded-lg border border-dashed border-[#22304d] bg-[#0f1930] p-3">
                    <p className="text-sm font-medium">Invitation link (shown once)</p>
                    <p className="mt-1 break-all font-mono text-xs text-[#93a4bd]">
                        {props.invitationAcceptUrl}
                    </p>
                </div>
            )}

            <section className="rounded-xl border border-[#22304d] bg-[#111c30] p-5">
                <h2 className="font-medium">Invite someone</h2>
                <form onSubmit={submit} noValidate className="mt-4">
                    <Field label="Email" htmlFor="email" error={errors.email}>
                        <input
                            id="email"
                            type="email"
                            placeholder="colleague@example.com"
                            value={data.email}
                            onChange={(event) => setData('email', event.target.value)}
                            className={inputClass}
                        />
                    </Field>

                    <Field label="Role" htmlFor="role" error={errors.role}>
                        <select
                            id="role"
                            value={data.role}
                            onChange={(event) => setData('role', event.target.value)}
                            className={inputClass}
                        >
                            {props.roleOptions.map((role) => (
                                <option key={role} value={role}>
                                    {role}
                                </option>
                            ))}
                        </select>
                    </Field>

                    <button
                        type="submit"
                        disabled={processing}
                        className={`${primaryButtonClass} mt-6`}
                    >
                        Send invitation
                    </button>
                </form>
            </section>

            <section className="mt-6 overflow-x-auto rounded-xl border border-[#22304d] bg-[#111c30]">
                <table className="w-full text-left text-sm">
                    <thead>
                        <tr className="border-b border-[#22304d] text-xs uppercase tracking-wide text-[#93a4bd]">
                            <th className="px-4 py-3 font-medium">Email</th>
                            <th className="px-4 py-3 font-medium">Role</th>
                            <th className="px-4 py-3 font-medium">Status</th>
                            <th className="px-4 py-3 font-medium">Expires</th>
                            <th className="px-4 py-3 font-medium">
                                <span className="sr-only">Actions</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {props.invitations.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-4 py-6 text-center text-[#93a4bd]">
                                    No invitations yet.
                                </td>
                            </tr>
                        )}
                        {props.invitations.map((invitation) => (
                            <tr key={invitation.id} className="border-b border-[#22304d] last:border-0">
                                <td className="px-4 py-3">{invitation.email}</td>
                                <td className="px-4 py-3">{invitation.role}</td>
                                <td className="px-4 py-3">
                                    <span
                                        className={`inline-block rounded-full px-2 py-0.5 text-xs ${statusClass[invitation.status]}`}
                                    >
                                        {invitation.status}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-[#93a4bd]">
                                    {new Date(invitation.expires_at).toLocaleDateString(undefined, {
                                        month: 'short',
                                        day: 'numeric',
                                        year: 'numeric',
                                    })}
                                </td>
                                <td className="px-4 py-3 text-right">
                                    {invitation.status === 'pending' && (
                                        <button
                                            type="button"
                                            onClick={() => revoke(invitation.id)}
                                            className="text-[#5b8def] hover:underline"
                                        >
                                            Revoke
                                        </button>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </section>
        </Authenticated>
    );
}
