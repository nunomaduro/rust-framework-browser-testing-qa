import { Head, Link } from '@inertiajs/react';

export default function Login() {
    return (
        <>
            <Head title="Log in" />
            <h1>Log in</h1>
            <Link href="/login" method="post" as="button">Continue as Ada</Link>
        </>
    );
}
