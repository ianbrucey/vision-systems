import { Form } from '@inertiajs/react';

/**
 * Request-access form (spec 001, decision D-02). Placeholder: the handler
 * validates and confirms receipt; nothing is stored and no email is sent.
 * The real behavior is an open item for Ian (brief open item 1).
 */
export default function RequestAccessForm() {
    return (
        <Form action="/request-access" method="post" className="access-form">
            {({ errors, processing }) => (
                <>
                    <div className="field">
                        <label htmlFor="access-name">Your name</label>
                        <input id="access-name" name="name" type="text" autoComplete="name" required />
                        {errors.name && <p className="field-error">{errors.name}</p>}
                    </div>
                    <div className="field">
                        <label htmlFor="access-email">Work email</label>
                        <input id="access-email" name="email" type="email" autoComplete="email" required />
                        {errors.email && <p className="field-error">{errors.email}</p>}
                    </div>
                    <div className="submit-row">
                        <button className="btn btn-primary" type="submit" disabled={processing}>
                            {processing ? 'Sending…' : 'Request access'}
                        </button>
                    </div>
                </>
            )}
        </Form>
    );
}
