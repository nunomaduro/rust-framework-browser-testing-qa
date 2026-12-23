import { createInertiaApp } from '@inertiajs/react';
import createServer from '@inertiajs/react/server';
import { renderToString } from 'react-dom/server';
import { resolve, title } from './pages.jsx';

createServer(
    (page) => createInertiaApp({ page, render: renderToString, resolve, title, setup: ({ App, props }) => <App {...props} /> }),
    { host: '127.0.0.1', port: Number(process.env.SSR_PORT ?? 13714) },
);
