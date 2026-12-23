const $ = (selector) => document.querySelector(selector);

const escape = (text) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

// One paragraph per line, with marks for the formatting...
export const toHtml = (body) =>
    body.split('\n').map((line) => `<p>${escape(line)
        .replace(/\*\*(.+?)\*\*/g, '<b>$1</b>')
        .replace(/_(.+?)_/g, '<i>$1</i>')
        .replace(/@\[(.+?)\]/g, '<span class="mention" contenteditable="false">$1</span>') || '<br>'}</p>`).join('');

const markOf = (node) => {
    if (node.nodeType === Node.TEXT_NODE) return node.data.replace(/\u00a0/g, ' ').replace(/\u200b/g, '');
    const inside = [...node.childNodes].map(markOf).join('');
    if (inside === '') return '';
    if (node.matches('.mention')) return `@[${inside}]`;
    if (node.matches('b, strong')) return `**${inside}**`;
    if (node.matches('i, em')) return `_${inside}_`;
    return inside;
};

export const toBody = (editor) => {
    const lines = [''];
    for (const node of editor.childNodes) {
        const isBlock = node.nodeType === Node.ELEMENT_NODE && node.matches('p, div');
        if (isBlock && (lines.length > 1 || lines[0] !== '' || node !== editor.firstChild)) lines.push('');
        lines[lines.length - 1] += markOf(node);
    }
    return lines.join('\n');
};

if ($('#article')) $('#article').innerHTML = toHtml($('#article').dataset.body);

for (const button of document.querySelectorAll('[data-copy]')) {
    button.addEventListener('click', async () => {
        const article = $('#article');
        if (button.dataset.copy === 'text') await navigator.clipboard.writeText(article.innerText);
        else await navigator.clipboard.write([new ClipboardItem({
            'text/plain': new Blob([article.innerText], { type: 'text/plain' }),
            'text/html': new Blob([article.innerHTML], { type: 'text/html' }),
        })]);
        const label = button.textContent;
        button.textContent = 'Copied!';
        setTimeout(() => (button.textContent = label), 1500);
    });
}

if ($('#editor')) edit($('#editor'));

function edit(editor) {
    editor.innerHTML = toHtml(editor.dataset.body);
    document.execCommand('defaultParagraphSeparator', false, 'p');
    let saved = toBody(editor);
    const isDirty = () => toBody(editor) !== saved;
    const refresh = () => {
        $('#state').textContent = isDirty() ? 'Unsaved changes' : 'Saved';
        $('#words').textContent = `${editor.innerText.split(/\s+/).filter(Boolean).length} words`;
        for (const button of document.querySelectorAll('[data-command]')) {
            button.setAttribute('aria-pressed', document.queryCommandState(button.dataset.command));
        }
    };
    refresh();
    editor.addEventListener('input', refresh);
    document.addEventListener('selectionchange', refresh);

    const save = async () => {
        const body = toBody(editor);
        const response = await fetch('/article', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-TOKEN': $('meta[name=csrf-token]').content },
            body: JSON.stringify({ body }),
        });
        if (response.ok) saved = body;
        refresh();
    };
    $('#save').addEventListener('click', save);

    for (const button of document.querySelectorAll('[data-command]')) {
        // A press would take the focus, and the selection with it...
        button.addEventListener('mousedown', (event) => event.preventDefault());
        button.addEventListener('click', () => { document.execCommand(button.dataset.command); refresh(); });
    }

    const shortcuts = { b: () => document.execCommand('bold'), i: () => document.execCommand('italic'), s: save };
    editor.addEventListener('keydown', (event) => {
        const run = (event.ctrlKey || event.metaKey) && !event.shiftKey && shortcuts[event.key];
        if (!run) return;
        event.preventDefault();
        run();
        refresh();
    });

    // Pasted markup keeps bold and italics, and loses everything else...
    editor.addEventListener('paste', (event) => {
        event.preventDefault();
        const html = event.clipboardData.getData('text/html');
        if (html === '') return document.execCommand('insertText', false, event.clipboardData.getData('text/plain'));
        const pasted = new DOMParser().parseFromString(html, 'text/html').body;
        const holder = document.createElement('div');
        pasted.querySelectorAll('p, div').forEach((block) => block.after('\n'));
        holder.innerHTML = toHtml(markOf(pasted).trim());
        document.execCommand('insertHTML', false, holder.children.length === 1 ? holder.firstChild.innerHTML : holder.innerHTML);
        $('#pasted').textContent = 'Pasted with formatting';
    });

    const list = $('#people');
    let query = null;
    const close = () => { list.hidden = true; query = null; };
    const pick = (name) => {
        const range = getSelection().getRangeAt(0);
        range.setStart(range.startContainer, range.startOffset - query.length - 1);
        range.deleteContents();
        const mention = document.createElement('span');
        Object.assign(mention, { className: 'mention', contentEditable: 'false', textContent: name });
        const space = document.createTextNode('\u00a0');
        range.insertNode(space);
        range.insertNode(mention);
        getSelection().collapse(space, 1);
        close();
        refresh();
    };
    editor.addEventListener('input', async () => {
        const { anchorNode, anchorOffset } = getSelection();
        const before = anchorNode?.nodeType === Node.TEXT_NODE ? anchorNode.data.slice(0, anchorOffset) : '';
        const typed = before.match(/@(\w*)$/)?.[1];
        if (typed === undefined) return close();
        query = typed;
        const people = await (await fetch(`/people?q=${encodeURIComponent(typed)}`)).json();
        if (query !== typed) return;
        list.replaceChildren(...people.map((name, index) => {
            const option = document.createElement('li');
            option.setAttribute('role', 'option');
            option.setAttribute('aria-selected', index === 0);
            option.textContent = name;
            option.addEventListener('mousedown', (event) => { event.preventDefault(); pick(name); });
            return option;
        }));
        list.hidden = people.length === 0;
    });
    editor.addEventListener('keydown', (event) => {
        if (list.hidden) return;
        const options = [...list.children];
        const current = options.findIndex((option) => option.getAttribute('aria-selected') === 'true');
        const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
        if (step) {
            options[current].setAttribute('aria-selected', false);
            options[(current + step + options.length) % options.length].setAttribute('aria-selected', true);
        } else if (event.key === 'Enter') pick(options[current].textContent);
        else if (event.key === 'Escape') close();
        else return;
        event.preventDefault();
    });

    // Links ask in the page. Everything else that leaves, such as a reload, gets the browser's own warning...
    let isLeaving = false;
    document.addEventListener('click', (event) => {
        if (!event.target.closest('a') || !isDirty()) return;
        isLeaving = confirm('Leave without saving?');
        if (!isLeaving) event.preventDefault();
    });
    addEventListener('beforeunload', (event) => {
        if (!isDirty() || isLeaving) return;
        event.preventDefault();
        sessionStorage.setItem('warnings', Number(sessionStorage.getItem('warnings') ?? 0) + 1);
    });
}
