import { Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field, StatusBanner, inputClass, primaryButtonClass } from '../../components/ui';
import Guest from '../../layouts/Guest';
import type { SharedProps } from '../../types';

export default function Login() {
    const { props } = usePage<SharedProps>();
    const { data, setData, post, processing, errors } = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/login', { errorBag: 'login' });
    }

    return (
        <Guest>
            <h1 className="text-xl font-semibold">Sign in</h1>
            <p className="mt-1 text-sm text-mut">Welcome back to Vision Systems.</p>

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

                <Field label="Password" htmlFor="password" error={errors.password}>
                    <input
                        id="password"
                        type="password"
                        autoComplete="current-password"
                        value={data.password}
                        onChange={(event) => setData('password', event.target.value)}
                        className={inputClass}
                    />
                </Field>

                <div className="mt-4 flex items-center justify-between text-sm">
                    <label className="flex items-center gap-2 text-mut">
                        <input
                            type="checkbox"
                            checked={data.remember}
                            onChange={(event) => setData('remember', event.target.checked)}
                            className="size-4 accent-acc"
                        />
                        Remember me
                    </label>
                    <Link href="/forgot-password" className="text-acc hover:underline">
                        Forgot password?
                    </Link>
                </div>

                <button type="submit" disabled={processing} className={`${primaryButtonClass} mt-6`}>
                    Sign in
                </button>
            </form>

            <p className="mt-6 text-center text-sm text-mut">
                Registration is by invitation only.{' '}
                <Link href="/register" className="text-acc hover:underline">
                    Have an invite?
                </Link>
            </p>
        </Guest>
    );
}
