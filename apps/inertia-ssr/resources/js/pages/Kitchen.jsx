import { Head, Link } from '@inertiajs/react';

// The server can't render a page that reads the window...
export default function Kitchen() {
    return (
        <>
            <Head title="Kitchen" />
            <p id="width">Your kitchen is {window.innerWidth} pixels wide.</p>
            <Link href="/">Recipes</Link>
        </>
    );
}
