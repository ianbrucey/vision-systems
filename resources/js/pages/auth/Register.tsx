import { Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, Notice, inputClass, primaryButtonClass, secondaryButtonClass } from '../../components/ui';
import Guest from '../../layouts/Guest';
import type { SharedProps } from '../../types';

interface Invitation {
    email: string;
    role: string;
    organizationName: string;
    expiresAt: string;
}

interface Props extends SharedProps {
    invitation: Invitation | null;
    token: string;
}

export default function Register() {
    const { props } = usePage<Props>();
    const invitation = props.invitation;

    const { data, setData, post, processing, errors } = useForm({
        name: '',
        email: invitation?.email ?? '',
        password: '',
        password_confirmation: '',
        invitation_token: props.token,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/register', { errorBag: 'register' });
    }

    if (!invitation) {
        return (
            <Guest>
                <h1 className="text-xl font-semibold">Registration is by invitation only</h1>
                <div className="mt-6">
                    <Notice>
                        Vision Systems accounts are created by invitation. If you were invited,
                        open the link in your invitation email. If you expected an invitation,
                        ask your organization admin.
                    </Notice>
                </div>
                <Link href="/login" className={`${secondaryButtonClass} block text-center`}>
                    Back to sign in
                </Link>
            </Guest>
        );
    }

    return (
        <Guest>
            <h1 className="text-xl font-semibold">Create your account</h1>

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
            </div>

            <form onSubmit={submit} noValidate className="mt-6">
                <Field label="Name" htmlFor="name" error={errors.name}>
                    <input
                        id="name"
                        type="text"
                        autoComplete="name"
                        value={data.name}
                        onChange={(event) => setData('name', event.target.value)}
                        className={inputClass}
                    />
                </Field>

                <Field label="Email" htmlFor="email" error={errors.email}>
                    <input
                        id="email"
                        type="email"
                        autoComplete="username"
                        value={data.email}
                        readOnly
                        className={inputClass}
                    />
                </Field>

                <Field label="Password" htmlFor="password" error={errors.password}>
                    <input
                        id="password"
                        type="password"
                        autoComplete="new-password"
                        placeholder="At least 8 characters"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        className={inputClass}
                    />
                </Field>

                <Field
                    label="Confirm password"
                    htmlFor="password_confirmation"
                    error={errors.password_confirmation}
                >
                    <input
                        id="password_confirmation"
                        type="password"
                        autoComplete="new-password"
                        placeholder="Repeat your password"
                        value={data.password_confirmation}
                        onChange={(event) => setData('password_confirmation', event.target.value)}
                        className={inputClass}
                    />
                </Field>

                {errors.invitation_token && (
                    <p className="mt-4 text-sm text-[#e06565]">{errors.invitation_token}</p>
                )}

                <button type="submit" disabled={processing} className={`${primaryButtonClass} mt-6`}>
                    Create account
                </button>
            </form>

            <p className="mt-4 text-sm text-[#93a4bd]">
                After creating your account, check your inbox to verify your email before signing
                in.
            </p>
        </Guest>
    );
}
