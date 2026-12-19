import { createInertiaApp, router } from '@inertiajs/vue3';
import { createApp, h } from 'vue';

const pages = import.meta.glob('./pages/**/*.vue', { eager: true });

// Counts client-side visits, so a test can tell them from full page loads.
window.inertiaVisits = 0;
router.on('navigate', () => {
    window.inertiaVisits++;
});

createInertiaApp({
    title: (title) => (title ? `${title} - Field notes` : 'Field notes'),
    resolve: (name) => pages[`./pages/${name}.vue`],
    setup({ el, App, props, plugin }) {
        createApp({ render: () => h(App, props) }).use(plugin).mount(el);
    },
});
