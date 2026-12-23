import Echo from 'laravel-echo';
import Pusher from 'pusher-js';

const page = document.body.dataset;
const reverb = new URL(page.reverbEndpoint);
const $ = (selector) => document.querySelector(selector);

const echo = new Echo({
    broadcaster: 'reverb',
    Pusher,
    key: page.reverbKey,
    wsHost: reverb.hostname,
    wsPort: reverb.port,
    forceTLS: false,
    enabledTransports: ['ws'],
    namespace: false,
});
window.echo = echo;

const status = () => ($('#connection').dataset.status = echo.connectionStatus());
echo.connector.onConnectionChange(status);
status();

// Pusher's client waits 15 seconds after a refused connection, so try again every 2 seconds...
const { pusher } = echo.connector;
setInterval(() => {
    if (['connecting', 'unavailable'].includes(pusher.connection.state)) {
        pusher.disconnect();
        pusher.connect();
    }
}, 2000);

function item(list, text, id) {
    const li = document.createElement('li');
    li.textContent = text;
    li.dataset.id = id ?? '';
    $(list).append(li);
}

if ($('#announcements')) {
    echo.channel('announcements')
        .listen('AnnouncementMade', ({ text }) => item('#announcements', text))
        .subscribed(() => ($('#subscribed').textContent = 'Listening for announcements.'));
}

if (page.user) {
    echo.private(`users.${page.user}`)
        .listen('.user.mentioned', ({ by, room }) => item('#mentions', `${by} mentioned you in ${room}`));
}

if (page.room) {
    room(page.room, page.name);
}

function room(name, me) {
    const members = new Map();
    let last = 0;

    const show = (message) => {
        if (message.id <= last) return;
        last = message.id;
        item('#messages', `${message.author}: ${message.body}`, message.id);
    };
    const online = () => {
        $('#online').textContent = [...members.values()].sort().join(', ');
    };
    const quiet = () => ($('#typing').textContent = '');

    // Every subscription, the first and each after a reconnection, reads what the page missed.
    const channel = echo.join(`rooms.${name}`)
        .here(async (present) => {
            members.clear();
            present.forEach(({ id, name }) => members.set(id, name));
            online();
            const response = await fetch(`/rooms/${name}/messages?after=${last}`);
            (await response.json()).forEach(show);
            $('#room').dataset.state = 'joined';
        })
        .joining(({ id, name }) => { members.set(id, name); online(); })
        .leaving(({ id }) => { members.delete(id); online(); })
        .listen('MessageSent', ({ message }) => { show(message); quiet(); })
        .listenForWhisper('typing', ({ name }) => ($('#typing').textContent = `${name} is typing…`))
        .listenForWhisper('stopped', quiet)
        .error(() => ($('#room').dataset.state = 'refused'));

    $('#send [name=body]').addEventListener('input', (event) => {
        channel.whisper(event.target.value ? 'typing' : 'stopped', { name: me });
    });

    $('#send').addEventListener('submit', async (event) => {
        event.preventDefault();
        const input = event.target.elements.body;
        const response = await fetch(`/rooms/${name}/messages`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                'X-CSRF-TOKEN': $('meta[name=csrf-token]').content,
                'X-Socket-ID': echo.socketId() ?? '',
            },
            body: JSON.stringify({ body: input.value }),
        });
        if (response.ok) {
            input.value = '';
            show(await response.json());
        }
    });
}
