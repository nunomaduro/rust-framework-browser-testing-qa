import { Head, Link } from '@inertiajs/react';

export default function Account({ secret }) {
    return (
        <>
            <Head title="Account" />
            <p id="secret">{secret}</p>
            <Link href="/">Recipes</Link> <Link href="/logout" method="post" as="button">Log out</Link>
        </>
    );
}
