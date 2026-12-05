import { Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, inputClass, primaryButtonClass } from '../../components/ui';
import Guest from '../../layouts/Guest';
import type { SharedProps } from '../../types';

interface Props extends SharedProps {
    token: string;
    email: string;
}

export default function ResetPassword() {
    const { props } = usePage<Props>();
    const { data, setData, post, processing, errors } = useForm({
        token: props.token,
        email: props.email,
        password: '',
        password_confirmation: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/reset-password', { errorBag: 'reset_password' });
    }

    return (
        <Guest>
            <h1 className="text-xl font-semibold">Set a new password</h1>

            <form onSubmit={submit} noValidate className="mt-6">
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

                <Field label="New password" htmlFor="password" error={errors.password}>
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
                    label="Confirm new password"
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

                <button type="submit" disabled={processing} className={`${primaryButtonClass} mt-6`}>
                    Reset password
                </button>
            </form>

            <p className="mt-6 text-center text-sm text-[#93a4bd]">
                <Link href="/login" className="text-[#5b8def] hover:underline">
                    Back to sign in
                </Link>
            </p>
        </Guest>
    );
}
