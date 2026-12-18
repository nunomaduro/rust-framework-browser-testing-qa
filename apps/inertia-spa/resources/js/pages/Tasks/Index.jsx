import { Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import Layout from '../Layout';

export default function Index({ tasks, filters }) {
    const [search, setSearch] = useState(filters.search ?? '');
    const first = useRef(true);

    // Searches 250 ms after the last key, keeping the input's state and focus...
    useEffect(() => {
        if (first.current) {
            first.current = false;
            return;
        }
        const timer = setTimeout(() => {
            router.get('/tasks', { ...filters, search: search || undefined }, { preserveState: true, replace: true });
        }, 250);
        return () => clearTimeout(timer);
    }, [search]);

    const status = (value) => router.get('/tasks', { ...filters, status: value || undefined }, { preserveState: true });

    return (
        <Layout title="Tasks">
            <h1>Tasks</h1>
            <label htmlFor="search">Search</label>
            <input id="search" name="search" value={search} onChange={(event) => setSearch(event.target.value)} />
            <label htmlFor="status">Status</label>
            <select id="status" name="status" value={filters.status ?? ''} onChange={(event) => status(event.target.value)}>
                <option value="">All</option>
                <option value="open">Open</option>
                <option value="done">Done</option>
            </select>
            <p id="count">{tasks.length} tasks</p>
            <ul id="tasks">
                {tasks.map((task) => (
                    <li key={task.id} data-test={`task-${task.id}`} className={task.done ? 'done' : 'open'}>
                        <Link href={`/tasks/${task.id}`}>{task.title}</Link> <span className="priority">{task.priority}</span>{' '}
                        <Link href={`/tasks/${task.id}/toggle`} method="patch" as="button" preserveScroll>
                            {task.done ? 'Reopen' : 'Complete'}
                        </Link>{' '}
                        <Link
                            href={`/tasks/${task.id}`}
                            method="delete"
                            as="button"
                            data-test={`delete-${task.id}`}
                            onBefore={() => confirm(`Delete “${task.title}”?`)}
                        >
                            Delete
                        </Link>
                    </li>
                ))}
            </ul>
            {tasks.length === 0 && <p id="empty">Nothing to do.</p>}
            <Link href="/tasks/999">A missing task</Link>
        </Layout>
    );
}
