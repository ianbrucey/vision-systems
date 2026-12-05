import type { ReactNode } from 'react';

type CardProps = {
    className?: string;
    children: ReactNode;
};

/** Shared glass card primitive. */
export default function Card({ className = '', children }: CardProps) {
    return <div className={`card${className ? ` ${className}` : ''}`}>{children}</div>;
}
