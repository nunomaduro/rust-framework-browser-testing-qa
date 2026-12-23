const CACHE = `field-notes-${VERSION}`;
const SHELL = ['/', '/offline', '/app.js'];

addEventListener('install', (event) => event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(SHELL))));

addEventListener('activate', (event) => {
    const forgetOldVersions = async () => {
        for (const name of await caches.keys()) if (name !== CACHE) await caches.delete(name);
        await clients.claim();
    };
    event.waitUntil(forgetOldVersions());
});

addEventListener('message', async ({ data, source }) => {
    if (data === 'update') await skipWaiting();
    if (data === 'version') source.postMessage({ version: VERSION });
});

const fromNetwork = async (request) => {
    const response = await fetch(request);
    if (response.status === 503) throw new Error('offline');
    return response;
};

addEventListener('fetch', (event) => {
    const { request } = event;
    if (request.method !== 'GET' || new URL(request.url).pathname.startsWith('/api/')) return;
    event.respondWith(
        fromNetwork(request).catch(
            async () => (await caches.match(request)) ?? (request.mode === 'navigate' ? caches.match('/offline') : Response.error()),
        ),
    );
});
