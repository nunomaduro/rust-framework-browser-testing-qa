const $ = (selector) => document.querySelector(selector);

// Saves run one after another, so the last one on the page is also the server's last...
let saving = Promise.resolve();
function save(card) {
    const state = $('#state');
    state.textContent = 'Saving…';
    const next = card.nextElementSibling;
    const body = JSON.stringify({
        title: card.querySelector('.title').textContent,
        column: card.closest('.column').dataset.column,
        before: next ? Number(next.dataset.id) : null,
    });
    saving = saving.then(() => fetch(`/cards/${card.dataset.id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-TOKEN': $('meta[name=csrf-token]').content },
        body,
    })).then((response) => { state.textContent = response.ok ? 'Saved' : 'Failed'; });
}

if ($('#board')) board($('#board'));

function board(board) {
    let drag = null;

    board.addEventListener('pointerdown', (event) => {
        const card = event.target.closest('.card');
        if (!card || event.button !== 0 || card.querySelector('input')) return;
        drag = { card, x: event.clientX, y: event.clientY, pointer: event.pointerId, isMoving: false };
    });

    board.addEventListener('pointermove', (event) => {
        if (!drag || event.pointerId !== drag.pointer) return;
        // A shaky click isn't a drag...
        if (!drag.isMoving && Math.hypot(event.clientX - drag.x, event.clientY - drag.y) < 6) return;
        if (!drag.isMoving) {
            drag.isMoving = true;
            // From now on, every event goes to the card, wherever the pointer is...
            drag.card.setPointerCapture(drag.pointer);
            drag.card.classList.add('dragging');
            drag.timer = setInterval(scroll, 16);
        }
        drag.at = [event.clientX, event.clientY];
        place();
    });

    // Near an edge, the board scrolls while the card is held there...
    const scroll = () => {
        const box = board.getBoundingClientRect();
        const speed = drag.at[0] > box.right - 60 ? 12 : drag.at[0] < box.left + 60 ? -12 : 0;
        if (speed === 0) return;
        board.scrollLeft += speed;
        place();
    };
    const place = () => {
        const [x, y] = drag.at;
        const over = document.elementsFromPoint(x, y).find((element) => element.matches('.column'));
        if (!over) return;
        const below = [...over.querySelectorAll('.card:not(.dragging)')].find((card) => {
            const box = card.getBoundingClientRect();
            // A drop on the middle of a card lands exactly on its half, where a font's fractions of a pixel would pick the side.
            return y < box.top + box.height / 3;
        });
        over.querySelector('.cards').insertBefore(drag.card, below ?? null);
    };
    const end = (event) => {
        if (!drag) return;
        const { card, isMoving, timer } = drag;
        clearInterval(timer);
        card.classList.remove('dragging');
        drag = null;
        if (isMoving && event.type === 'pointerup') save(card);
    };
    board.addEventListener('pointerup', end);
    board.addEventListener('pointercancel', end);

    // A click selects a card, and a double click edits it...
    board.addEventListener('click', (event) => {
        const card = event.target.closest('.card');
        document.querySelectorAll('.selected').forEach((other) => other.classList.remove('selected'));
        card?.classList.add('selected');
    });
    board.addEventListener('dblclick', (event) => {
        const title = event.target.closest('.card')?.querySelector('.title');
        if (!title || title.querySelector('input')) return;
        const before = title.textContent;
        const input = document.createElement('input');
        input.name = 'title';
        input.value = before;
        title.replaceChildren(input);
        input.select();
        const finish = (text) => {
            title.textContent = text;
            if (text !== before) save(title.closest('.card'));
        };
        input.addEventListener('blur', () => finish(input.value));
        input.addEventListener('keydown', (event) => {
            if (event.key === 'Enter') input.blur();
            if (event.key === 'Escape') { input.value = before; input.blur(); }
        });
    });
}

if ($('#backlog')) backlog($('#backlog'));

// Renders only the rows in view, of a thousand...
function backlog(list) {
    const height = 40;
    const titles = Array.from({ length: 1000 }, (_, index) => `Card ${index + 1}`);
    const picked = new Set();
    list.firstElementChild.style.height = `${titles.length * height}px`;
    const render = () => {
        const first = Math.max(0, Math.floor(list.scrollTop / height) - 2);
        const rows = titles.slice(first, first + Math.ceil(list.clientHeight / height) + 4);
        list.firstElementChild.replaceChildren(...rows.map((title, index) => {
            const row = document.createElement('button');
            row.className = 'row';
            row.style.top = `${(first + index) * height}px`;
            row.textContent = title;
            row.setAttribute('aria-pressed', picked.has(title));
            return row;
        }));
    };
    list.addEventListener('scroll', () => requestAnimationFrame(render));
    list.addEventListener('click', (event) => {
        const title = event.target.closest('.row')?.textContent;
        if (!title) return;
        picked[picked.has(title) ? 'delete' : 'add'](title);
        $('#picked').textContent = `${picked.size} picked`;
        render();
    });
    $('#find').addEventListener('change', ({ target }) => { list.scrollTop = titles.indexOf(target.value) * height; });
    render();
}

if ($('#canvas')) sketch($('#canvas'));

function sketch(canvas) {
    const pen = canvas.getContext('2d');
    const sheet = canvas.parentElement;
    const strokes = [];
    let stroke = null;
    const at = (event) => {
        const box = canvas.getBoundingClientRect();
        return [event.clientX - box.left, event.clientY - box.top];
    };
    const paint = () => {
        pen.clearRect(0, 0, canvas.width, canvas.height);
        pen.lineWidth = 8;
        for (const { color, points } of strokes) {
            pen.strokeStyle = color;
            pen.beginPath();
            points.forEach(([x, y]) => pen.lineTo(x, y));
            pen.stroke();
        }
        $('#strokes').textContent = `${strokes.length} strokes`;
    };
    sheet.addEventListener('pointerdown', (event) => {
        sheet.setPointerCapture(event.pointerId);
        stroke = { color: $('[name=color]').value, points: [at(event)] };
        strokes.push(stroke);
    });
    sheet.addEventListener('pointermove', (event) => {
        if (!stroke) return;
        stroke.points.push(...(event.getCoalescedEvents?.() ?? [event]).map(at));
        paint();
    });
    sheet.addEventListener('pointerup', () => { stroke = null; paint(); });
    sheet.addEventListener('dblclick', () => { strokes.length = 0; paint(); });
    $('#undo').addEventListener('click', () => { strokes.pop(); paint(); });
    // The color of a pixel, so a test can see the drawing...
    window.colorAt = (x, y) => [...pen.getImageData(x, y, 1, 1).data];
}
