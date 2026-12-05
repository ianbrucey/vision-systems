import { Link, useForm, usePage } from '@inertiajs/react';

import { Notice, primaryButtonClass, secondaryButtonClass } from '../../components/ui';
import Guest from '../../layouts/Guest';
import type { SharedProps } from '../../types';

interface Invitation {
    email: string;
    role: string;
    organizationName: string;
    expiresAt: string;
}

interface Props extends SharedProps {
    invitation: Invitation;
    token: string;
    isSignedInAsInvitee: boolean;
}

export default function Show() {
    const { props } = usePage<Props>();
    const invitation = props.invitation;
    const { post, processing } = useForm({});

    return (
        <Guest>
            <h1 className="text-xl font-semibold">You are invited</h1>

            <div className="mt-4 rounded-lg border border-[#22304d] bg-[#0f1930] p-3 text-sm">
                <p className="font-medium">{invitation.organizationName}</p>
                <p className="text-[#93a4bd]">
                    Invited as {invitation.role} · Expires{' '}
                    {new Date(invitation.expiresAt).toLocaleDateString(undefined, {
                        month: 'long',
                        day: 'numeric',
                        year: 'numeric',
                    })}
                </p>
                <p className="mt-1 text-[#93a4bd]">{invitation.email}</p>
            </div>

            {props.isSignedInAsInvitee ? (
                <div className="mt-6">
                    <p className="text-sm text-[#93a4bd]">
                        You are signed in as {invitation.email}. Accepting joins{' '}
                        {invitation.organizationName} as {invitation.role}.
                    </p>
                    <button
                        type="button"
                        disabled={processing}
                        onClick={() => post(`/invitations/${props.token}/accept`)}
                        className={`${primaryButtonClass} mt-4`}
                    >
                        Accept invitation
                    </button>
                    <button
                        type="button"
                        disabled={processing}
                        onClick={() => post('/logout')}
                        className={`${secondaryButtonClass} mt-3`}
                    >
                        Not you? Sign out
                    </button>
                </div>
            ) : (
                <div className="mt-6">
                    <Notice>
                        To join {invitation.organizationName}, create your account with the
                        invited email address, or sign in if you already have an account.
                    </Notice>
                    <Link
                        href={`/register?token=${props.token}`}
                        className={`${primaryButtonClass} block text-center`}
                    >
                        Create your account
                    </Link>
                    <Link
                        href="/login"
                        className={`${secondaryButtonClass} mt-3 block text-center`}
                    >
                        Sign in
                    </Link>
                </div>
            )}
        </Guest>
    );
}
