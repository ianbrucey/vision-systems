export interface AuthUser {
    id: number;
    name: string;
    email: string;
    organizationName: string | null;
    role: string | null;
}

export interface SharedProps {
    [key: string]: unknown;
    name: string;
    status: string | null;
    auth: { user: AuthUser | null };
    invitationAcceptUrl: string | null;
}
