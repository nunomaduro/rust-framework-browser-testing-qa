// The files page: every question it asks is one of the browser's own dialogs.
const main = $('#main');
const tbody = $('#files tbody');
const rows = () => [...tbody.rows];
const quoted = (name) => `“${name}”`;

// The search and the sort only arrange the rows that the server sent.
function arrange() {
    const wanted = $('#search').value.trim().toLowerCase();
    const by = {
        added: (a, b) => a.dataset.id - b.dataset.id,
        name: (a, b) => a.dataset.name.localeCompare(b.dataset.name),
        size: (a, b) => b.dataset.size - a.dataset.size,
    }[$('#sort').value];

    for (const row of rows().sort(by)) {
        row.hidden = !row.dataset.name.toLowerCase().includes(wanted);
        tbody.append(row);
    }
    $('#no-match').hidden = rows().some((row) => !row.hidden);
}

const selected = () => rows().filter((row) => $('[name=selected]', row).checked);

function showSelection() {
    const count = selected().length;
    $('#bulk').hidden = count === 0;
    $('#selected-count').textContent = `${count} selected`;
    $('#select-all').checked = count > 0 && count === rows().length;
    $('#select-all').indeterminate = count > 0 && count < rows().length;
}

async function reload() {
    tbody.innerHTML = await (await fetch('/rows')).text();
    arrange();
    showSelection();
}

// The server refuses a name that the prompt let through, and an alert says why.
async function attempt(request, failed) {
    try {
        return await request();
    } catch (error) {
        alert(error.message);
        toast(failed);

        return undefined;
    }
}

async function newFolder() {
    const name = prompt('Name the new folder:', 'Untitled folder');
    if (name === null) return;

    const folder = await attempt(() => send('POST', '/folders', { name }), 'No folder was created.');
    if (folder === undefined) return;
    await reload();
    toast(`Created ${quoted(folder.name)}.`);
}

async function rename(row) {
    const { id, name: old } = row.dataset;
    const name = prompt(`Rename ${quoted(old)} to:`, old);
    if (name === null) return;
    if (name === old) return toast('The name is the same.');

    const renamed = await attempt(() => send('PUT', `/files/${id}`, { name }), 'Nothing was renamed.');
    if (renamed === undefined) return;
    await reload();
    toast(`Renamed to ${quoted(renamed.name)}.`);
}

// Holding Shift skips the trash, which is worth a sterner question.
async function trash(row, forever) {
    const { id, name } = row.dataset;
    if (forever) {
        if (!confirm(`Delete ${quoted(name)} forever?\nYou can’t undo this.`)) return;
    } else if ($('#confirm-trash').checked && !confirm(`Move ${quoted(name)} to the trash?`)) {
        return;
    }

    await send('DELETE', `/files/${id}`, { forever });
    await reload();
    toast(forever ? `Deleted ${quoted(name)} forever.` : `Moved ${quoted(name)} to the trash.`);
}

async function moveTo(row, folder) {
    await send('PUT', `/files/${row.dataset.id}/location`, { folder });
    await reload();
    toast(`Moved ${quoted(row.dataset.name)} to ${folder}.`);
}

function showDetails(row) {
    const { id, name, kind, size, access } = row.dataset;
    $('#details-name').textContent = name;
    $('#details-kind').textContent = kind;
    $('#details-size').textContent = kind === 'Folder' ? 'no size' : `${size} KB`;
    $('#details-location').textContent = $('.location', row).textContent;
    $('#details').dataset.access = access;
    $('#preview').src = `/files/${id}/preview`;
    $('#details-notes').href = `/files/${id}/notes`;
    $('#details').showModal();
}

function showActivity() {
    const name = $('#details-name').textContent;
    $('#activity-list').replaceChildren(
        ...Array.from({ length: 60 }, (_, index) => {
            const entry = document.createElement('li');
            entry.textContent = `Ada opened ${name} ${60 - index} days ago`;

            return entry;
        }),
    );
    $('#activity-end').textContent = `Nothing happened to ${name} before that.`;
    $('#activity').showModal();
}

const share = $('#share');

function showShare(row) {
    const { id, name, access, people } = row.dataset;
    share.dataset.id = id;
    share.dataset.name = name;
    // A dialog keeps the value of the button that last closed it.
    share.returnValue = '';
    $('#share-name').textContent = name;
    $('#share-email').value = '';
    $('#share-access').value = access;
    $('#share-people').replaceChildren(
        ...JSON.parse(people).map(({ email, role }) => {
            const person = document.createElement('li');
            person.textContent = `${email} (${role})`;

            return person;
        }),
    );
    share.showModal();
}

share.addEventListener('close', async () => {
    if (share.returnValue !== 'share') return;

    const email = $('#share-email').value;
    await send('POST', `/files/${share.dataset.id}/people`, { email, role: $('#share-role').value });
    await reload();
    toast(`Invited ${email}.`);
});

$('#share-access').addEventListener('change', async ({ target }) => {
    if (target.value === 'anyone' && !confirm(`Anyone with the link will be able to open ${quoted(share.dataset.name)}. Turn it on?`)) {
        target.value = 'restricted';

        return;
    }

    await send('PUT', `/files/${share.dataset.id}/access`, { access: target.value });
    await reload();
    toast(target.value === 'anyone' ? 'Anyone with the link can open it.' : 'Only people with access can open it.');
});

$('#open-link-settings').addEventListener('click', () => $('#link-settings').showModal());
$('#link-settings').addEventListener('close', ({ target }) => {
    if (target.returnValue === 'apply') {
        const expiry = $('#link-expiry').value;
        $('#link-summary').textContent = expiry === 'never' ? 'The link never expires.' : `The link expires ${expiry}.`;
    }
});
$('#open-activity').addEventListener('click', showActivity);

const actions = {
    rename: (row) => rename(row),
    details: (row) => showDetails(row),
    share: (row) => showShare(row),
    trash: (row, event) => trash(row, event.shiftKey),
    move: (row, event) => moveTo(row, event.target.dataset.folder),
};

tbody.addEventListener('click', (event) => {
    const item = event.target.closest('.menu a, [data-action]');
    if (item === null) return;

    const row = item.closest('tr');
    for (const menu of row.querySelectorAll('.menu:popover-open')) menu.hidePopover();
    actions[item.dataset.action]?.(row, event);
});
tbody.addEventListener('dblclick', (event) => {
    if (event.target.closest('.label')) rename(event.target.closest('tr'));
});
tbody.addEventListener('contextmenu', (event) => {
    event.preventDefault();
    trash(event.target.closest('tr'), false);
});
tbody.addEventListener('keydown', (event) => {
    if (event.target.localName !== 'tr') return;
    if (event.key === 'F2') rename(event.target);
    if (event.key === 'Delete') trash(event.target, event.shiftKey);
});
tbody.addEventListener('change', showSelection);

$('#select-all').addEventListener('change', ({ target }) => {
    for (const row of rows()) $('[name=selected]', row).checked = target.checked && !row.hidden;
    showSelection();
});
$('#trash-selected').addEventListener('click', async () => {
    const chosen = selected();
    const what = chosen.length === 1 ? quoted(chosen[0].dataset.name) : `${chosen.length} items`;
    if (!confirm(`Move ${what} to the trash?`)) return;

    await send('POST', '/bulk', { ids: chosen.map((row) => Number(row.dataset.id)), action: 'trash' });
    await reload();
    toast(`Moved ${what} to the trash.`);
});
$('#star-selected').addEventListener('click', async () => {
    const chosen = selected();
    await send('POST', '/bulk', { ids: chosen.map((row) => Number(row.dataset.id)), action: 'star' });
    await reload();
    toast(`Starred ${chosen.length === 1 ? quoted(chosen[0].dataset.name) : `${chosen.length} items`}.`);
});

$('#search').addEventListener('input', arrange);
$('#sort').addEventListener('change', arrange);
$('#new-folder').addEventListener('click', newFolder);

// The other devices answer after a moment, long after the click is over.
$('#sync').addEventListener('click', () => {
    const file = rows().find((row) => row.dataset.kind === 'File');
    $('#sync-status').textContent = 'Checking your other devices…';
    setTimeout(() => {
        const keeps = confirm(`${quoted(file.dataset.name)} changed on another device. Keep your copy?`);
        $('#sync-status').textContent = keeps ? `Kept your copy of ${quoted(file.dataset.name)}.` : `Took the newer copy of ${quoted(file.dataset.name)}.`;
    }, 400);
});

$('#upload').addEventListener('click', () => ($('#dropzone').hidden = false));
$('#cancel-upload').addEventListener('click', () => ($('#dropzone').hidden = true));

$('#open-shortcuts').addEventListener('click', () => $('#shortcuts').show());
$('#close-shortcuts').addEventListener('click', () => $('#shortcuts').close());

// The page behind the drawer can't be clicked, focused, or read out until the drawer closes.
$('#open-settings').addEventListener('click', () => {
    $('#settings').hidden = false;
    main.inert = true;
    $('#display-name').focus();
});
$('#close-settings').addEventListener('click', () => {
    $('#settings').hidden = true;
    main.inert = false;
    $('#open-settings').focus();
});
$('#density').addEventListener('change', ({ target }) => $('#files').classList.toggle('compact', target.value === 'compact'));

customElements.define(
    'storage-meter',
    class extends HTMLElement {
        connectedCallback() {
            const [used, total] = [this.getAttribute('used'), this.getAttribute('total')];
            const root = this.attachShadow({ mode: 'open' });
            root.innerHTML = `
                <button type="button" id="open-storage">${used} GB of ${total} GB used</button>
                <dialog id="storage">
                    <h2>Storage</h2>
                    <p>Photos take the most room: 4 GB of your ${used} GB.</p>
                    <form method="dialog"><button value="closed">Close storage</button></form>
                </dialog>`;
            root.querySelector('#open-storage').addEventListener('click', () => root.querySelector('#storage').showModal());
        }
    },
);
