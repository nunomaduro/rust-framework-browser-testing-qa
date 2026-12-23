const show = (id, text) => { document.getElementById(id).textContent = text; };

// Notes wait in IndexedDB until the server has them...
const database = new Promise((resolve, reject) => {
    const opening = indexedDB.open('field-notes', 1);
    opening.onupgradeneeded = () => opening.result.createObjectStore('outbox', { keyPath: 'id' });
    opening.onsuccess = () => resolve(opening.result);
    opening.onerror = () => reject(opening.error);
});
const outbox = async (mode, act) => {
    const store = (await database).transaction('outbox', mode).objectStore('outbox');
    return new Promise((resolve, reject) => {
        const request = act(store);
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });
};

const list = (id, notes) => {
    document.getElementById(id).replaceChildren(...notes.map(({ text }) => Object.assign(document.createElement('li'), { textContent: text })));
};
const refresh = async () => {
    const waiting = await outbox('readonly', (store) => store.getAll());
    list('waiting', waiting);
    show('outbox', waiting.length === 0 ? 'Every note is saved.' : `${waiting.length} waiting to be sent.`);
    const response = await fetch('/api/notes').catch(() => null);
    if (response?.ok) list('saved', (await response.json()).notes);
};
const send = async () => {
    for (const note of await outbox('readonly', (store) => store.getAll())) {
        const response = await fetch('/api/notes', {
            method: 'POST',
            headers: { 'content-type': 'application/json', 'x-csrf-token': document.querySelector('meta[name=csrf-token]').content },
            body: JSON.stringify(note),
        }).catch(() => null);
        if (!response?.ok) break;
        await outbox('readwrite', (store) => store.delete(note.id));
    }
    await refresh();
};

document.getElementById('write').addEventListener('submit', async (event) => {
    event.preventDefault();
    const { text } = event.target.elements;
    await outbox('readwrite', (store) => store.add({ id: crypto.randomUUID(), text: text.value }));
    text.value = '';
    await send();
});
document.getElementById('retry').addEventListener('click', send);
addEventListener('online', send);
send();

// The new version waits for the user, then takes over and reloads the page once...
const watch = (registration) => {
    const offer = () => { document.getElementById('update').hidden = registration.waiting === null || navigator.serviceWorker.controller === null; };
    registration.addEventListener('updatefound', () => registration.installing.addEventListener('statechange', offer));
    offer();
    document.getElementById('check').addEventListener('click', () => registration.update());
    document.getElementById('apply').addEventListener('click', () => {
        navigator.serviceWorker.addEventListener('controllerchange', () => location.reload(), { once: true });
        registration.waiting.postMessage('update');
    });
};
navigator.serviceWorker.addEventListener('message', ({ data }) => show('version', `Version ${data.version}`));
navigator.serviceWorker.register('/worker.js', { updateViaCache: 'none' }).then(async (registration) => {
    watch(registration);
    const { active } = await navigator.serviceWorker.ready;
    active.postMessage('version');
    show('worker', 'Ready to work offline.');
});
