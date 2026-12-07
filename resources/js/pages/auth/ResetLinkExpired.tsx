import { Link } from '@inertiajs/react';

import { Notice, secondaryButtonClass } from '../../components/ui';
import Guest from '../../layouts/Guest';

export default function ResetLinkExpired() {
    return (
        <Guest>
            <h1 className="text-xl font-semibold">This reset link has expired</h1>
            <div className="mt-6">
                <Notice>
                    Password reset links work once and expire after 60 minutes. Request a new
                    one and try again.
                </Notice>
            </div>
            <Link href="/forgot-password" className={`${secondaryButtonClass} block text-center`}>
                Request a new reset link
            </Link>
        </Guest>
    );
}
