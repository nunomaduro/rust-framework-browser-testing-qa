import { Head, Link, usePage } from '@inertiajs/react';

export default function Layout({ title, children }) {
    const { flash, props } = usePage();

    return (
        <>
            <Head title={title} />
            <nav>
                <Link href="/">Home</Link> <Link href="/tasks">Tasks</Link> <Link href="/tasks/create">New task</Link>{' '}
                <Link href="/about" prefetch>About</Link> <a href="/hard">Hard reload</a>
            </nav>
            {typeof flash?.toast === 'string' && (
                <p role="status" className="toast">
                    {flash.toast}
                </p>
            )}
            <p id="app-name">{props.app}</p>
            <main>{children}</main>
        </>
    );
}
