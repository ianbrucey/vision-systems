import type { ReactNode } from 'react';

type ButtonProps = {
    href?: string;
    variant?: 'primary' | 'ghost';
    type?: 'button' | 'submit';
    disabled?: boolean;
    children: ReactNode;
};

/** Shared button primitive. Renders an anchor for links, a button otherwise. */
export default function Button({ href, variant = 'primary', type = 'button', disabled, children }: ButtonProps) {
    const className = `btn btn-${variant}`;

    if (href) {
        return (
            <a className={className} href={href}>
                {children}
            </a>
        );
    }

    return (
        <button className={className} type={type} disabled={disabled}>
            {children}
        </button>
    );
}
