import { router } from '@inertiajs/react';
import { useState } from 'react';
import Layout from './Layout';

export default function Home({ open, done, time }) {
    const [clicks, setClicks] = useState(0);

    return (
        <Layout title="Home">
            <h1>Task board</h1>
            <p id="summary">
                {open} open, {done} done
            </p>
            <p id="time">Server time: {time}</p>
            <p id="clicks">Clicked {clicks} times</p>
            <button onClick={() => setClicks(clicks + 1)}>Click me</button>
            <button onClick={() => router.reload({ only: ['time'] })}>Refresh time</button>
            <button onClick={() => router.reload()}>Reload everything</button>
        </Layout>
    );
}
