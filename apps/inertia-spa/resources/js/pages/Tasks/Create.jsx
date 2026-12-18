import { useForm } from '@inertiajs/react';
import Layout from '../Layout';

export default function Create() {
    const { data, setData, post, processing, errors, reset } = useForm({ title: '', priority: 'normal', notes: '' });

    const submit = (event) => {
        event.preventDefault();
        post('/tasks');
    };

    return (
        <Layout title="New task">
            <h1>New task</h1>
            <form onSubmit={submit} noValidate>
                <label htmlFor="title">Title</label>
                <input id="title" name="title" value={data.title} onChange={(event) => setData('title', event.target.value)} />
                {errors.title && <p className="error" id="title-error">{errors.title}</p>}
                <label htmlFor="priority">Priority</label>
                <select id="priority" name="priority" value={data.priority} onChange={(event) => setData('priority', event.target.value)}>
                    <option value="low">Low</option>
                    <option value="normal">Normal</option>
                    <option value="high">High</option>
                    <option value="urgent">Urgent</option>
                </select>
                {errors.priority && <p className="error" id="priority-error">{errors.priority}</p>}
                <label htmlFor="notes">Notes</label>
                <textarea id="notes" name="notes" value={data.notes} onChange={(event) => setData('notes', event.target.value)} />
                {errors.notes && <p className="error" id="notes-error">{errors.notes}</p>}
                <p id="preview">{data.title ? `Preview: ${data.title}` : 'Preview: (untitled)'}</p>
                <button type="submit" disabled={processing}>
                    {processing ? 'Saving…' : 'Create task'}
                </button>
                <button type="button" onClick={() => reset()}>
                    Clear
                </button>
            </form>
        </Layout>
    );
}
