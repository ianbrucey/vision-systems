import { useForm, usePage } from '@inertiajs/react';

import { StatusBanner, primaryButtonClass, secondaryButtonClass } from '../../components/ui';
import Guest from '../../layouts/Guest';
import type { SharedProps } from '../../types';

interface Props extends SharedProps {
    email: string;
}

export default function VerifyEmail() {
    const { props } = usePage<Props>();
    const { post, processing } = useForm({});

    return (
        <Guest>
            <h1 className="text-xl font-semibold">Verify your email</h1>
            <p className="mt-2 text-sm text-[#93a4bd]">
                Thanks for creating your account. Before you continue, please check your email
                for a verification link.
            </p>
            <p className="mt-2 text-sm text-[#93a4bd]">
                We sent the link to <span className="text-[#e8eef7]">{props.email}</span>. If you
                did not receive it, we can send it again.
            </p>

            <div className="mt-6">
                <StatusBanner status={props.status} />
            </div>

            <button
                type="button"
                disabled={processing}
                onClick={() => post('/verify-email')}
                className={primaryButtonClass}
            >
                Resend verification email
            </button>
            <button
                type="button"
                disabled={processing}
                onClick={() => post('/logout')}
                className={`${secondaryButtonClass} mt-3`}
            >
                Sign out
            </button>
        </Guest>
    );
}
