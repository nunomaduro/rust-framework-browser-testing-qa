import { Deferred, Link } from '@inertiajs/react';
import Layout from '../Layout';

export default function Show({ task, history }) {
    return (
        <Layout title={task.title}>
            <h1 id="title">{task.title}</h1>
            <p id="priority">Priority: {task.priority}</p>
            <p id="state">{task.done ? 'Done' : 'Open'}</p>
            <p id="notes">{task.notes || 'No notes'}</p>
            <Deferred data="history" fallback={<p id="history-loading">Loading history…</p>}>
                <ul id="history">{history?.map((entry, index) => <li key={index}>{entry}</li>)}</ul>
            </Deferred>
            <Link href="/tasks">All tasks</Link>
        </Layout>
    );
}
