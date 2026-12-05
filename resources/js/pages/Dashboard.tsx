import { usePage } from '@inertiajs/react';

import { StatusBanner } from '../components/ui';
import Authenticated from '../layouts/Authenticated';
import type { SharedProps } from '../types';

interface Props extends SharedProps {
    name: string;
    email: string;
    organizationName: string | null;
    role: string | null;
}

export default function Dashboard() {
    const { props } = usePage<Props>();

    return (
        <Authenticated>
            <StatusBanner status={props.status} />

            <h1 className="text-xl font-semibold">Welcome back, {props.name}.</h1>
            <p className="mt-1 text-sm text-[#93a4bd]">
                {props.organizationName ?? 'No organization yet'}
                {props.role ? ` · ${props.role}` : ''}
            </p>
            <p className="mt-6 text-sm text-[#93a4bd]">
                Your matters and documents will appear here.
            </p>
        </Authenticated>
    );
}
