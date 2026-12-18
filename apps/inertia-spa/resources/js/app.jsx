import { createInertiaApp, router } from '@inertiajs/react';
import { createRoot } from 'react-dom/client';

const pages = import.meta.glob('./pages/**/*.jsx', { eager: true });

// Counts the client-side visits, so a test can tell them from full page loads.
window.inertiaVisits = 0;
router.on('navigate', () => {
    window.inertiaVisits++;
});

createInertiaApp({
    title: (title) => (title ? `${title} - Tasks` : 'Tasks'),
    resolve: (name) => pages[`./pages/${name}.jsx`],
    setup({ el, App, props }) {
        createRoot(el).render(<App {...props} />);
    },
});
