import { Head, Link } from '@inertiajs/react';

export default function Error({ error }) {
    return (
        <main>
            <Head title={`Error ${error.status}`} />
            <h1 id="status">{error.status}</h1>
            <p id="message">{error.message}</p>
            <Link href="/">Back home</Link>
        </main>
    );
}
