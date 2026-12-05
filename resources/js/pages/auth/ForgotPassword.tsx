import { Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, StatusBanner, inputClass, primaryButtonClass } from '../../components/ui';
import Guest from '../../layouts/Guest';
import type { SharedProps } from '../../types';

export default function ForgotPassword() {
    const { props } = usePage<SharedProps>();
    const { data, setData, post, processing, errors } = useForm({ email: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/forgot-password', { errorBag: 'forgot_password' });
    }

    return (
        <Guest>
            <h1 className="text-xl font-semibold">Reset your password</h1>
            <p className="mt-1 text-sm text-[#93a4bd]">
                Enter the email you sign in with and we will send you a reset link.
            </p>

            <div className="mt-6">
                <StatusBanner status={props.status} />
            </div>

            <form onSubmit={submit} noValidate>
                <Field label="Email" htmlFor="email" error={errors.email}>
                    <input
                        id="email"
                        type="email"
                        autoComplete="username"
                        value={data.email}
                        onChange={(event) => setData('email', event.target.value)}
                        className={inputClass}
                    />
                </Field>

                <button type="submit" disabled={processing} className={`${primaryButtonClass} mt-6`}>
                    Email password reset link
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
