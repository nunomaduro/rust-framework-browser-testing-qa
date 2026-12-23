import { createInertiaApp } from '@inertiajs/react';
import { createRoot, hydrateRoot } from 'react-dom/client';
import { resolve, title } from './pages.jsx';

// A slow phone shows the server's page long before its buttons work...
const wait = Number(document.querySelector('meta[name=hydrate-after]').content);
if (wait > 0) await new Promise((resolve) => setTimeout(resolve, wait));

createInertiaApp({
    resolve,
    title,
    setup({ el, App, props }) {
        window.rendered = el.hasChildNodes() ? 'on the server' : 'in the browser';
        if (el.hasChildNodes()) hydrateRoot(el, <App {...props} />);
        else createRoot(el).render(<App {...props} />);
    },
});
