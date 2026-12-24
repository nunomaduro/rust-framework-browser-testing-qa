// The event log: what the keyboard and the mouse sent, for the "Event log" panel that support asks people to open.
(() => {
    const events = (window.events = []);
    const KEYBOARD = ['keydown', 'keyup'];
    const TEXT = ['beforeinput', 'input'];
    const MOUSE = ['mousedown', 'mouseup', 'mousemove', 'click', 'dblclick', 'auxclick', 'contextmenu'];
    const CLIPBOARD = ['copy', 'cut', 'paste'];

    const modifiers = (event) => {
        const held = ['ctrl', 'shift', 'alt', 'meta'].filter((name) => event[`${name}Key`]);
        return held.length > 0 ? ` ${held.join('+')}` : '';
    };
    const describe = (event) => {
        if (KEYBOARD.includes(event.type)) {
            const key = event.key === ' ' ? '␣' : event.key;
            return `${event.type} ${key} ${event.code} ${event.location}${event.repeat ? ' repeat' : ''}${modifiers(event)}`;
        }
        if (MOUSE.includes(event.type)) {
            return `${event.type} button=${event.button} buttons=${event.buttons} detail=${event.detail}${modifiers(event)}`;
        }
        if (TEXT.includes(event.type)) {
            return `${event.type} ${event.inputType || 'script'}${event.data == null ? '' : ` ${JSON.stringify(event.data)}`}`;
        }
        return event.type;
    };
    const nameOf = (target) => (target instanceof Element ? (target.closest('[id]')?.id ?? target.localName) : 'window');

    const show = (entry) => {
        const list = document.querySelector('#event-log ol');
        if (!list) return;
        const item = document.createElement('li');
        item.textContent = `${entry.text} on ${entry.on}`;
        list.append(item);
        while (list.children.length > 50) list.firstElementChild.remove();
    };

    const entries = new WeakMap();
    for (const type of [...KEYBOARD, ...TEXT, ...MOUSE, ...CLIPBOARD]) {
        // Listen first, so the log has the event even when the page stops it...
        window.addEventListener(
            type,
            (event) => {
                const entry = { type, text: describe(event), on: nameOf(event.target), prevented: false };
                entries.set(event, entry);
                events.push(entry);
                show(entry);
            },
            { capture: true },
        );
        // ...and look again last, to learn whether the page took the key from the browser.
        window.addEventListener(type, (event) => {
            const entry = entries.get(event);
            if (entry) entry.prevented = event.defaultPrevented;
        });
    }

    const of = (types) => events.filter((entry) => types.length === 0 || types.includes(entry.type));
    window.logged = (...types) => of(types).map((entry) => entry.text);
    window.loggedOn = (...types) => of(types).map((entry) => `${entry.text} on ${entry.on}`);
    window.prevented = (...types) => of(types).filter((entry) => entry.prevented).map((entry) => entry.text);
    window.forget = () => {
        events.length = 0;
        document.querySelector('#event-log ol')?.replaceChildren();
    };
})();
