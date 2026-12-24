// The grid: what is selected, what is being typed, and what each cell shows.
(() => {
    const $ = (selector) => document.querySelector(selector);
    const LETTERS = 'ABCDE';
    const MAX_ROWS = 40;
    const grid = $('#grid');
    const editor = $('#editor');
    const formulaBar = $('#formula');
    const nameBox = $('#name-box');
    const suggestions = $('#suggestions');
    const menu = $('#menu');
    const handle = $('#fill-handle');
    const limitField = $('#limit');

    let { rows, notes, widths, limit } = window.saved;
    // `active` has the focus and starts a range, which ends at `cursor`.
    let active = { r: 0, c: 0 };
    let cursor = { r: 0, c: 0 };
    let selected = new Set(['A1']);
    let editing = null;
    // The column that Enter returns to after Tab moved along a row.
    let tabOrigin = null;
    let drag = null;
    const undone = [];
    const redone = [];

    const nameOf = (r, c) => `${LETTERS[c]}${r + 1}`;
    const cellAt = ({ r, c }) => document.getElementById(nameOf(r, c));
    const parse = (name) => {
        const match = /^([A-E])([1-9]\d*)$/.exec(name.trim().toUpperCase());
        if (!match) return null;
        const cell = { r: Number(match[2]) - 1, c: LETTERS.indexOf(match[1]) };
        return cell.r < rows.length ? cell : null;
    };
    const box = (from, to) => ({
        top: Math.min(from.r, to.r),
        bottom: Math.max(from.r, to.r),
        left: Math.min(from.c, to.c),
        right: Math.max(from.c, to.c),
    });
    const within = ({ top, bottom, left, right }) => {
        const names = [];
        for (let r = top; r <= bottom; r++) for (let c = left; c <= right; c++) names.push(nameOf(r, c));
        return names;
    };
    const bounds = () => {
        const cells = [...selected].map(parse).filter(Boolean);
        return {
            top: Math.min(...cells.map((cell) => cell.r)),
            bottom: Math.max(...cells.map((cell) => cell.r)),
            left: Math.min(...cells.map((cell) => cell.c)),
            right: Math.max(...cells.map((cell) => cell.c)),
        };
    };

    // --- Values ---

    class Failed extends Error {}
    const numeric = (text) => (/^-?\d[\d,]*(\.\d+)?$/.test(text.trim()) ? Number(text.replace(/,/g, '')) : null);
    const FUNCTIONS = {
        SUM: (values) => values.reduce((sum, value) => sum + value, 0),
        COUNT: (values) => values.length,
        MIN: (values) => (values.length > 0 ? Math.min(...values) : 0),
        MAX: (values) => (values.length > 0 ? Math.max(...values) : 0),
        AVERAGE: (values) => {
            if (values.length === 0) throw new Failed('#DIV/0!');
            return FUNCTIONS.SUM(values) / values.length;
        },
    };

    // Return a function that gives each cell's value: a number, a text, or why its formula failed.
    const calculator = () => {
        const known = new Map();
        const underway = new Set();
        const typed = (r, c) => (editing && editing.r === r && editing.c === c ? editing.draft : rows[r][c]);

        const valueOf = (r, c) => {
            const name = nameOf(r, c);
            if (known.has(name)) return known.get(name);
            if (underway.has(name)) throw new Failed('#CYCLE!');
            underway.add(name);
            const text = typed(r, c);
            let value;
            try {
                value = text.startsWith('=') ? formula(text.slice(1)) : (numeric(text) ?? text);
            } catch (error) {
                if (!(error instanceof Failed)) throw error;
                value = error;
            }
            underway.delete(name);
            known.set(name, value);
            return value;
        };

        const formula = (source) => {
            const tokens = [];
            const pattern = /\s*(\d+(?:\.\d+)?|[A-Z]+\d*|[-+*/(),:])/gy;
            let end = 0;
            for (let match; (match = pattern.exec(source.toUpperCase())) !== null; end = pattern.lastIndex) tokens.push(match[1]);
            if (source.slice(end).trim() !== '' || tokens.length === 0) throw new Failed('#ERROR!');

            let at = 0;
            const expect = (token) => {
                if (tokens[at++] !== token) throw new Failed('#ERROR!');
            };
            const reference = (token) => {
                const cell = parse(token ?? '');
                if (!cell) throw new Failed(/^[A-Z]+\d+$/.test(token ?? '') ? '#REF!' : '#NAME?');
                return cell;
            };
            const read = (cell) => {
                const value = valueOf(cell.r, cell.c);
                if (value instanceof Failed) throw value;
                return value;
            };
            const number = (cell) => {
                const value = read(cell);
                if (value === '') return 0;
                if (typeof value !== 'number') throw new Failed('#VALUE!');
                return value;
            };
            const list = () => {
                const values = [];
                while (tokens[at] !== ')') {
                    if (tokens[at + 1] === ':') {
                        const area = box(reference(tokens[at]), reference(tokens[at + 2]));
                        at += 3;
                        // A range skips its texts and empty cells, as a column with a heading needs.
                        for (const name of within(area)) {
                            const value = read(parse(name));
                            if (typeof value === 'number') values.push(value);
                        }
                    } else {
                        values.push(sum());
                    }
                    if (tokens[at] !== ',') break;
                    at++;
                }
                expect(')');
                return values;
            };
            const factor = () => {
                const token = tokens[at++];
                if (token === undefined) throw new Failed('#ERROR!');
                if (token === '-') return -factor();
                if (token === '(') {
                    const value = sum();
                    expect(')');
                    return value;
                }
                if (/^\d/.test(token)) return Number(token);
                if (tokens[at] === '(') {
                    at++;
                    if (!FUNCTIONS[token]) throw new Failed('#NAME?');
                    return FUNCTIONS[token](list());
                }
                return number(reference(token));
            };
            const product = () => {
                let value = factor();
                while (tokens[at] === '*' || tokens[at] === '/') {
                    const divides = tokens[at++] === '/';
                    const by = factor();
                    if (divides && by === 0) throw new Failed('#DIV/0!');
                    value = divides ? value / by : value * by;
                }
                return value;
            };
            const sum = () => {
                let value = product();
                while (tokens[at] === '+' || tokens[at] === '-') value = tokens[at++] === '+' ? value + product() : value - product();
                return value;
            };

            const value = sum();
            if (at < tokens.length) throw new Failed('#ERROR!');
            return value;
        };

        return valueOf;
    };

    const format = (number) => number.toLocaleString('en-US', { maximumFractionDigits: 2 });
    const shown = (value) => (value instanceof Failed ? value.message : typeof value === 'number' ? format(value) : value);
    // The clipboard gets a number without its thousands, so another program reads it as a number.
    const plain = (value) => (value instanceof Failed ? value.message : String(value));

    // Move the rows that a formula names after a row was added (`by` 1) or taken away (`by` -1) at `row`.
    const shift = (text, row, by) => {
        if (!text.startsWith('=')) return text;
        const moved = (number, isEnd) => {
            if (by > 0) return number >= row ? number + 1 : number;
            if (number > row) return number - 1;
            return number === row && isEnd ? number - 1 : number;
        };
        return text.replace(/([A-E])(\d+)(?::([A-E])(\d+))?/g, (all, a, from, b, to) => {
            if (b === undefined) return by < 0 && Number(from) === row ? '#REF!' : `${a}${moved(Number(from), false)}`;
            const [start, end] = [moved(Number(from), false), moved(Number(to), true)];
            return end < start ? '#REF!' : `${a}${start}:${b}${end}`;
        });
    };
    // A formula filled or pasted `down` rows names the rows that far down.
    const offset = (text, down) =>
        text.startsWith('=') ? text.replace(/([A-E])(\d+)/g, (all, column, row) => `${column}${Number(row) + down}`) : text;

    // --- Drawing ---

    const element = (tag, properties = {}, attributes = {}) => {
        const made = Object.assign(document.createElement(tag), properties);
        for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
        return made;
    };

    // A table lays its columns out at their set widths only when it has a width of its own.
    const fit = () => (grid.style.width = `${44 + widths.reduce((sum, width) => sum + width, 0)}px`);

    // Build the table. Only a change in the number of rows rebuilds it, so a cell stays the same element.
    const build = () => {
        const columns = element('colgroup');
        columns.append(element('col', {}, { style: 'width: 44px' }));
        const heads = element('tr');
        heads.append(element('th', { className: 'corner' }));
        [...LETTERS].forEach((letter, c) => {
            columns.append(element('col', {}, { 'data-column': letter, style: `width: ${widths[c]}px` }));
            const head = element('th', { id: `column-${letter}`, textContent: letter }, { scope: 'col', 'data-test': `column-${letter}` });
            head.append(element('span', { className: 'resizer', id: `resize-${letter}`, title: `Resize column ${letter}` }, { 'data-test': `resize-${letter}` }));
            heads.append(head);
        });
        const head = element('thead');
        head.append(heads);
        const body = element('tbody');
        rows.forEach((row, r) => {
            const line = element('tr');
            line.append(element('th', { id: `row-${r + 1}`, textContent: r + 1 }, { scope: 'row', 'data-test': `row-${r + 1}` }));
            row.forEach((_, c) => {
                const name = nameOf(r, c);
                line.append(element('td', { id: name, tabIndex: -1 }, { role: 'gridcell', 'data-test': name, 'data-cell': name }));
            });
            body.append(line);
        });
        grid.replaceChildren(columns, head, body);
        fit();
    };

    // Write each cell's value, and what follows from the values.
    const refresh = () => {
        const valueOf = calculator();
        const months = [1, 2, 3].map(() => 0);
        rows.forEach((row, r) =>
            row.forEach((text, c) => {
                const cell = cellAt({ r, c });
                const value = valueOf(r, c);
                if (cell.textContent !== shown(value)) cell.textContent = shown(value);
                cell.classList.toggle('number', typeof value === 'number');
                cell.classList.toggle('failed', value instanceof Failed);
                cell.classList.toggle('noted', cell.id in notes);
                if (r > 0 && c >= 1 && c <= 3 && !text.startsWith('=') && typeof value === 'number') months[c - 1] += value;
            }),
        );

        const over = [];
        months.forEach((spent, index) => {
            const isOver = limit > 0 && spent > limit;
            $(`#column-${LETTERS[index + 1]}`).classList.toggle('over', isOver);
            if (isOver) over.push(rows[0][index + 1] || LETTERS[index + 1]);
        });
        $('#over').textContent = over.length > 0 ? `Over the limit: ${over.join(', ')}` : 'Every month is within the limit';

        const values = [...selected].map(parse).filter(Boolean).map((cell) => valueOf(cell.r, cell.c));
        const numbers = values.filter((value) => typeof value === 'number');
        $('#sum').textContent = `Sum: ${format(numbers.reduce((sum, value) => sum + value, 0))}`;
        $('#count').textContent = `Count: ${values.filter((value) => value !== '').length}`;
    };

    // Show what is selected, and give the active cell the grid's one tab stop.
    const paint = () => {
        const area = bounds();
        const names = within(area);
        const isBox = names.length === selected.size;
        for (const cell of grid.querySelectorAll('td')) {
            const isActive = cell.id === nameOf(active.r, active.c);
            cell.setAttribute('aria-selected', selected.has(cell.id));
            cell.classList.toggle('active', isActive);
            cell.tabIndex = isActive ? 0 : -1;
        }
        rows.forEach((_, r) => {
            const whole = [...LETTERS].every((letter) => selected.has(`${letter}${r + 1}`));
            $(`#row-${r + 1}`).classList.toggle('chosen', whole);
        });

        const [first, last] = [names[0], names.at(-1)];
        $('#selection').textContent = !isBox ? `${selected.size} cells` : first === last ? first : `${first}:${last}`;
        if (document.activeElement !== nameBox) nameBox.value = nameOf(active.r, active.c);
        if (!editing) formulaBar.value = rows[active.r][active.c];

        const corner = cellAt({ r: area.bottom, c: area.right });
        handle.hidden = !isBox || editing !== null;
        handle.style.left = `${corner.offsetLeft + corner.offsetWidth - 5}px`;
        handle.style.top = `${corner.offsetTop + corner.offsetHeight - 5}px`;
        refresh();
    };

    const focusActive = () => cellAt(active).focus();

    // Select a block of cells, and keep the focus where it is when the block holds it.
    const selectBox = (area) => {
        selected = new Set(within(area));
        if (!selected.has(nameOf(active.r, active.c))) active = { r: area.top, c: area.left };
        cursor = { r: area.bottom, c: area.right };
        paint();
        focusActive();
    };
    const select = (cell, { extend = false, add = false } = {}) => {
        const to = { r: Math.max(0, Math.min(rows.length - 1, cell.r)), c: Math.max(0, Math.min(LETTERS.length - 1, cell.c)) };
        if (extend) {
            cursor = to;
            selected = new Set([...(add ? selected : []), ...within(box(active, cursor))]);
        } else {
            active = cursor = to;
            selected = add ? selected.add(nameOf(to.r, to.c)) : new Set([nameOf(to.r, to.c)]);
        }
        paint();
        focusActive();
    };

    // --- Changes, undo, and saving ---

    const state = $('#save-state');
    let version = 0;
    let timer = null;

    const save = async () => {
        clearTimeout(timer);
        const saving = version;
        state.textContent = 'Saving…';
        const response = await fetch('/sheet', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json', 'X-CSRF-TOKEN': $('meta[name=csrf-token]').content },
            body: JSON.stringify({ rows, notes, widths, limit }),
        });
        // A change made meanwhile has its own save coming.
        if (saving === version) state.textContent = response.ok ? 'All changes saved' : 'Could not save';
    };
    const changed = () => {
        version++;
        state.textContent = 'Unsaved changes';
        clearTimeout(timer);
        if ($('#autosave').checked) timer = setTimeout(save, 300);
    };

    const snapshot = () => JSON.stringify({ rows, notes });
    const redraw = () => {
        if (grid.querySelectorAll('tbody tr').length !== rows.length) build();
        active = { r: Math.min(active.r, rows.length - 1), c: active.c };
        cursor = { r: Math.min(cursor.r, rows.length - 1), c: cursor.c };
        selected = new Set([...selected].filter((name) => parse(name)));
        if (selected.size === 0) selected.add(nameOf(active.r, active.c));
        $('#undo').disabled = undone.length === 0;
        $('#redo').disabled = redone.length === 0;
        paint();
    };
    const change = (mutate) => {
        undone.push(snapshot());
        redone.length = 0;
        mutate();
        redraw();
        changed();
    };
    const restore = (from, to) => {
        if (from.length === 0) return;
        to.push(snapshot());
        ({ rows, notes } = JSON.parse(from.pop()));
        redraw();
        changed();
        focusActive();
    };
    const undo = () => restore(undone, redone);
    const redo = () => restore(redone, undone);

    const insertRow = (at) => {
        if (rows.length >= MAX_ROWS) return;
        change(() => {
            rows = rows.map((row) => row.map((text) => shift(text, at + 1, 1)));
            rows.splice(at, 0, ['', '', '', '', '']);
            notes = Object.fromEntries(
                Object.entries(notes).map(([name, note]) => {
                    const cell = parse(name) ?? { r: -1, c: 0 };
                    return [cell.r >= at ? nameOf(cell.r + 1, cell.c) : name, note];
                }),
            );
        });
        select({ r: at, c: active.c });
    };
    const deleteRows = () => {
        const { top, bottom } = bounds();
        if (bottom - top + 1 >= rows.length) return;
        const question = top === bottom ? `Delete row ${top + 1}?` : `Delete rows ${top + 1} to ${bottom + 1}?`;
        if (confirm(question)) {
            change(() => {
                for (let r = bottom; r >= top; r--) {
                    rows.splice(r, 1);
                    rows = rows.map((row) => row.map((text) => shift(text, r + 1, -1)));
                    notes = Object.fromEntries(
                        Object.entries(notes)
                            .filter(([name]) => parse(name)?.r !== r)
                            .map(([name, note]) => {
                                const cell = parse(name) ?? { r: -1, c: 0 };
                                return [cell.r > r ? nameOf(cell.r - 1, cell.c) : name, note];
                            }),
                    );
                }
            });
            select({ r: Math.min(top, rows.length - 1), c: active.c });
        }
        focusActive();
    };
    const clearCells = () => {
        if ([...selected].every((name) => rows[parse(name).r][parse(name).c] === '')) return;
        change(() => {
            for (const name of selected) rows[parse(name).r][parse(name).c] = '';
        });
    };
    const editNote = () => {
        const name = nameOf(active.r, active.c);
        const note = prompt(`Note for ${name}`, notes[name] ?? '');
        if (note !== null && note !== (notes[name] ?? '')) {
            change(() => {
                if (note.trim() === '') delete notes[name];
                else notes[name] = note.trim();
            });
        }
        focusActive();
    };

    // --- Editing a cell ---

    let asked = 0;
    const hideSuggestions = () => {
        asked++;
        suggestions.hidden = true;
        suggestions.replaceChildren();
    };
    const suggest = async (text, all = false) => {
        if (!editing || editing.c !== 0 || editing.field !== editor || text.startsWith('=') || (text === '' && !all)) return hideSuggestions();
        const asking = ++asked;
        const found = await (await fetch(`/categories?q=${encodeURIComponent(text)}`)).json();
        // An answer to what was typed earlier would bring back names that no longer match.
        if (asking !== asked || !editing) return;
        suggestions.replaceChildren(...found.map((name) => element('li', { textContent: name }, { role: 'option', 'aria-selected': 'false' })));
        suggestions.hidden = found.length === 0;
        suggestions.style.left = editor.style.left;
        suggestions.style.top = `${editor.offsetTop + editor.offsetHeight}px`;
    };
    const highlighted = () => suggestions.querySelector('[aria-selected=true]');
    const highlight = (by) => {
        const options = [...suggestions.children];
        if (suggestions.hidden || options.length === 0) return false;
        const next = (options.indexOf(highlighted()) + by + options.length + (highlighted() || by > 0 ? 0 : 1)) % options.length;
        options.forEach((option, index) => option.setAttribute('aria-selected', index === next));
        return true;
    };

    const startEdit = ({ replace = null, field = editor } = {}) => {
        if (editing) return;
        closeMenu();
        const text = replace ?? rows[active.r][active.c];
        editing = { ...active, field, draft: text };
        if (field === editor) {
            const cell = cellAt(active);
            Object.assign(editor.style, {
                left: `${cell.offsetLeft}px`,
                top: `${cell.offsetTop}px`,
                width: `${cell.offsetWidth + 1}px`,
                height: `${cell.offsetHeight + 1}px`,
            });
            editor.value = text;
            editor.hidden = false;
            editor.focus();
            editor.setSelectionRange(text.length, text.length);
        }
        paint();
    };
    // Each key writes the draft, which the cells that depend on this one show at once.
    const drafted = (event) => {
        if (!editing || editing.field !== event.target) return;
        const field = editing.field;
        // A formula is written in capitals, wherever the caret is.
        if (field.value.startsWith('=') && field.value !== field.value.toUpperCase()) {
            const caret = field.selectionStart;
            field.value = field.value.toUpperCase();
            field.setSelectionRange(caret, caret);
        }
        editing.draft = field.value;
        if (field === editor) formulaBar.value = field.value;
        refresh();
        suggest(field.value);
    };
    const stopEdit = (keep, { refocus = true } = {}) => {
        if (!editing) return;
        const { r, c, draft } = editing;
        editing = null;
        editor.hidden = true;
        hideSuggestions();
        if (keep && draft !== rows[r][c]) change(() => (rows[r][c] = draft));
        else paint();
        if (refocus) focusActive();
    };

    const editingKey = (event) => {
        if (!editing) return;
        const { key } = event;
        if (key === 'Escape') {
            event.preventDefault();
            if (!suggestions.hidden) return hideSuggestions();
            return stopEdit(false);
        }
        if ((key === 'ArrowDown' || key === 'ArrowUp') && highlight(key === 'ArrowDown' ? 1 : -1)) return event.preventDefault();
        if (key !== 'Enter' && key !== 'Tab') return;
        event.preventDefault();
        if (key === 'Enter' && highlighted()) {
            editing.field.value = highlighted().textContent;
            editing.draft = editing.field.value;
        }
        const { r, c } = editing;
        const back = event.shiftKey ? -1 : 1;
        stopEdit(true);
        if (key === 'Tab') {
            tabOrigin ??= c;
            select({ r, c: c + back });
        } else {
            select({ r: r + back, c: tabOrigin ?? c });
            tabOrigin = null;
        }
    };
    for (const field of [editor, formulaBar]) {
        field.addEventListener('input', drafted);
        field.addEventListener('keydown', editingKey);
        // Leaving the field for another part of the page keeps what was typed.
        field.addEventListener('blur', () => editing?.field === field && stopEdit(true, { refocus: false }));
    }
    formulaBar.addEventListener('focus', () => startEdit({ field: formulaBar }));
    suggestions.addEventListener('mousedown', (event) => {
        const option = event.target.closest('li');
        if (!option || !editing) return;
        // The editor keeps the focus, so the click isn't a blur that saves the half-typed name.
        event.preventDefault();
        editor.value = editing.draft = option.textContent;
        const { r, c } = editing;
        stopEdit(true);
        select({ r: r + 1, c });
    });

    nameBox.addEventListener('keydown', (event) => {
        if (event.key === 'Escape') return focusActive();
        if (event.key !== 'Enter') return;
        const [from, to] = nameBox.value.split(':').map((name) => parse(name));
        nameBox.setAttribute('aria-invalid', !from || to === null);
        if (!from || to === null) return;
        select(from);
        if (to) selectBox(box(from, to));
    });
    nameBox.addEventListener('blur', paint);

    // --- The context menu ---

    function closeMenu() {
        menu.hidden = true;
    }
    const openMenu = (x, y) => {
        menu.style.left = `${x}px`;
        menu.style.top = `${y}px`;
        menu.hidden = false;
        menu.firstElementChild.focus();
    };
    const copySelection = (command) => {
        focusActive();
        document.execCommand(command);
    };
    const actions = {
        above: () => insertRow(bounds().top),
        below: () => insertRow(bounds().bottom + 1),
        delete: deleteRows,
        cut: () => copySelection('cut'),
        copy: () => copySelection('copy'),
        paste: async () => paste(await navigator.clipboard.readText()),
        note: editNote,
    };
    menu.addEventListener('click', (event) => {
        const action = event.target.closest('button')?.dataset.action;
        if (!action) return;
        closeMenu();
        focusActive();
        actions[action]();
    });
    menu.addEventListener('keydown', (event) => {
        const items = [...menu.children];
        const at = items.indexOf(document.activeElement);
        if (event.key === 'ArrowDown') items[(at + 1) % items.length].focus();
        else if (event.key === 'ArrowUp') items[(at - 1 + items.length) % items.length].focus();
        else if (event.key === 'Escape' || event.key === 'Tab') {
            closeMenu();
            focusActive();
        } else return;
        event.preventDefault();
    });
    grid.addEventListener('contextmenu', (event) => {
        const cell = event.target.closest('td');
        if (!cell) return;
        event.preventDefault();
        if (editing) stopEdit(true);
        if (!selected.has(cell.id)) select(parse(cell.id));
        // The menu key has no pointer, so the menu opens in the middle of the cell.
        const area = cell.getBoundingClientRect();
        const fromKey = event.button !== 2;
        openMenu(fromKey ? area.left + area.width / 2 : event.clientX, fromKey ? area.top + area.height / 2 : event.clientY);
    });

    // --- The clipboard ---

    const isTyping = (target) => target instanceof HTMLInputElement;
    const copied = () => {
        const { top, bottom, left, right } = bounds();
        const valueOf = calculator();
        const lines = [];
        for (let r = top; r <= bottom; r++) {
            const line = [];
            for (let c = left; c <= right; c++) line.push(plain(valueOf(r, c)));
            lines.push(line.join('\t'));
        }
        for (const cell of grid.querySelectorAll('td')) cell.classList.toggle('copied', selected.has(cell.id));
        return lines.join('\n');
    };
    const paste = (text) => {
        const lines = text.replace(/\r?\n$/, '').split(/\r?\n/).map((line) => line.split('\t'));
        const { top, bottom, left, right } = bounds();
        const single = lines.length === 1 && lines[0].length === 1;
        change(() => {
            // One value fills the whole selection, and a block starts at its top left corner.
            if (single) {
                for (const name of selected) rows[parse(name).r][parse(name).c] = lines[0][0];
                return;
            }
            lines.forEach((line, down) => {
                if (top + down >= rows.length && rows.length < MAX_ROWS) rows.push(['', '', '', '', '']);
                line.forEach((value, across) => {
                    if (top + down < rows.length && left + across < LETTERS.length) rows[top + down][left + across] = value;
                });
            });
        });
        if (!single) {
            const end = { r: Math.min(rows.length - 1, top + lines.length - 1), c: Math.min(4, left + lines[0].length - 1) };
            selectBox(box({ r: top, c: left }, { r: Math.max(bottom, end.r), c: Math.max(right, end.c) }));
        }
    };
    document.addEventListener('copy', (event) => {
        if (isTyping(event.target)) return;
        event.preventDefault();
        event.clipboardData.setData('text/plain', copied());
    });
    document.addEventListener('cut', (event) => {
        if (isTyping(event.target)) return;
        event.preventDefault();
        event.clipboardData.setData('text/plain', copied());
        clearCells();
    });
    document.addEventListener('paste', (event) => {
        if (isTyping(event.target)) return;
        event.preventDefault();
        paste(event.clipboardData.getData('text/plain'));
    });

    // --- Keys on the grid ---

    const page = 5;
    const moves = {
        ArrowUp: (from) => ({ r: from.r - 1, c: from.c }),
        ArrowDown: (from) => ({ r: from.r + 1, c: from.c }),
        ArrowLeft: (from) => ({ r: from.r, c: from.c - 1 }),
        ArrowRight: (from) => ({ r: from.r, c: from.c + 1 }),
        PageUp: (from) => ({ r: from.r - page, c: from.c }),
        PageDown: (from) => ({ r: from.r + page, c: from.c }),
        Home: (from, all) => ({ r: all ? 0 : from.r, c: 0 }),
        End: (from, all) => ({ r: all ? rows.length - 1 : from.r, c: LETTERS.length - 1 }),
    };
    const edges = {
        ArrowUp: (from) => ({ r: 0, c: from.c }),
        ArrowDown: (from) => ({ r: rows.length - 1, c: from.c }),
        ArrowLeft: (from) => ({ r: from.r, c: 0 }),
        ArrowRight: (from) => ({ r: from.r, c: LETTERS.length - 1 }),
    };

    grid.addEventListener('keydown', (event) => {
        if (editing || !event.target.closest('td')) return;
        const { key, shiftKey } = event;
        const command = event.ctrlKey || event.metaKey;
        const done = () => event.preventDefault();

        if (key === 'F1') return location.assign('/shortcuts');
        if (key === 'F2') {
            done();
            return shiftKey ? editNote() : startEdit();
        }
        if (event.altKey) {
            if (key === 'ArrowDown' && active.c === 0) {
                done();
                startEdit();
                suggest('', true);
            }
            return;
        }
        if (key in moves) {
            done();
            tabOrigin = null;
            const to = command && key in edges ? edges[key](shiftKey ? cursor : active) : moves[key](shiftKey ? cursor : active, command);
            return select(to, { extend: shiftKey });
        }
        if (key === 'Tab') {
            const to = active.c + (shiftKey ? -1 : 1);
            // At the end of a row, Tab leaves the grid, as it leaves any other control.
            if (to < 0 || to >= LETTERS.length) return;
            done();
            tabOrigin ??= active.c;
            return select({ r: active.r, c: to });
        }
        if (key === 'Enter') {
            done();
            select({ r: active.r + (shiftKey ? -1 : 1), c: tabOrigin ?? active.c });
            tabOrigin = null;
            return;
        }
        if (key === 'Delete' || key === 'Backspace') {
            done();
            return clearCells();
        }
        if (key === 'Escape') {
            for (const cell of grid.querySelectorAll('.copied')) cell.classList.remove('copied');
            return select(active);
        }
        if (key === ' ' && (shiftKey || command)) {
            done();
            const [from, to] = shiftKey ? [{ r: active.r, c: 0 }, { r: active.r, c: 4 }] : [{ r: 0, c: active.c }, { r: rows.length - 1, c: active.c }];
            return selectBox(box(from, to));
        }
        if (command) {
            const shortcuts = {
                a: () => selectBox(box({ r: 0, c: 0 }, { r: rows.length - 1, c: 4 })),
                s: save,
                y: redo,
                z: shiftKey ? redo : undo,
                '+': () => insertRow(bounds().top),
                '=': () => insertRow(bounds().top),
                '-': deleteRows,
            };
            const shortcut = shortcuts[key.toLowerCase()];
            if (shortcut) {
                done();
                shortcut();
            }
            return;
        }
        // The key that starts the edit is the first character of the cell, which the editor gets by having the focus.
        if ([...key].length === 1) startEdit({ replace: '' });
    });

    // --- The mouse on the grid ---

    const cellUnder = (event) => {
        const cell = document.elementFromPoint(event.clientX, event.clientY)?.closest('#grid td');
        return cell ? parse(cell.id) : null;
    };
    grid.addEventListener('mousedown', (event) => {
        // Another button would move the focus to its cell, and so collapse the selection that its menu is for.
        if (event.button !== 0) return event.target.closest('td') && event.preventDefault();
        const resizer = event.target.closest('.resizer');
        if (resizer) {
            event.preventDefault();
            const column = LETTERS.indexOf(resizer.id.at(-1));
            drag = { kind: 'resize', column, x: event.clientX, width: widths[column] };
            return;
        }
        const header = event.target.closest('tbody th');
        const cell = header ? { r: Number(header.textContent) - 1, c: 0 } : event.target.closest('td') && parse(event.target.closest('td').id);
        if (!cell) return;
        // The grid moves the focus itself, since a range keeps it on the cell the range started from.
        event.preventDefault();
        if (editing) stopEdit(true);
        closeMenu();
        tabOrigin = null;
        const add = event.ctrlKey || event.metaKey;
        const end = header ? { r: cell.r, c: 4 } : cell;
        if (event.shiftKey) {
            select(end, { extend: true, add });
        } else if (add && !header && selected.has(nameOf(cell.r, cell.c)) && selected.size > 1) {
            // A second Ctrl+click takes the cell out again, and the focus goes to the last one that stays.
            selected.delete(nameOf(cell.r, cell.c));
            active = cursor = parse([...selected].at(-1));
            paint();
            focusActive();
        } else {
            select(cell, { add });
            if (header) select(end, { extend: true, add });
        }
        drag = { kind: 'select', add: add ? new Set(selected) : null, header: Boolean(header) };
    });
    handle.addEventListener('mousedown', (event) => {
        if (event.button !== 0) return;
        event.preventDefault();
        drag = { kind: 'fill', area: bounds(), to: null };
    });
    document.addEventListener('mousemove', (event) => {
        if (!drag || (event.buttons & 1) === 0) return;
        if (drag.kind === 'resize') {
            widths[drag.column] = Math.max(40, Math.round(drag.width + event.clientX - drag.x));
            grid.querySelector(`col[data-column=${LETTERS[drag.column]}]`).style.width = `${widths[drag.column]}px`;
            fit();
            return paint();
        }
        const cell = cellUnder(event);
        if (!cell) return;
        if (drag.kind === 'fill') {
            drag.to = cell.r > drag.area.bottom ? cell.r : null;
            for (const under of grid.querySelectorAll('td')) {
                const at = parse(under.id);
                under.classList.toggle('filling', drag.to !== null && at.r > drag.area.bottom && at.r <= drag.to && at.c >= drag.area.left && at.c <= drag.area.right);
            }
            return;
        }
        const end = drag.header ? { r: cell.r, c: 4 } : cell;
        if (end.r === cursor.r && end.c === cursor.c) return;
        if (drag.add) selected = new Set(drag.add);
        select(end, { extend: true, add: Boolean(drag.add) });
    });
    document.addEventListener('mouseup', () => {
        const ended = drag;
        drag = null;
        if (ended?.kind === 'resize' && widths[ended.column] !== ended.width) changed();
        if (ended?.kind !== 'fill') return;
        for (const cell of grid.querySelectorAll('.filling')) cell.classList.remove('filling');
        if (ended.to === null) return;
        const { top, bottom, left, right } = ended.area;
        change(() => {
            for (let r = bottom + 1; r <= ended.to; r++) {
                const from = top + ((r - top) % (bottom - top + 1));
                for (let c = left; c <= right; c++) rows[r][c] = offset(rows[from][c], r - from);
            }
        });
        selectBox(box({ r: top, c: left }, { r: ended.to, c: right }));
    });
    // A cell that gets the focus another way, such as from a screen reader, becomes the active one.
    grid.addEventListener('focusin', (event) => {
        const cell = event.target.closest('td') && parse(event.target.id);
        if (!cell || editing || (cell.r === active.r && cell.c === active.c)) return;
        tabOrigin = null;
        select(cell);
    });
    grid.addEventListener('dblclick', (event) => {
        const cell = event.target.closest('td');
        if (!cell) return;
        if (event.altKey) return editNote();
        startEdit();
    });
    document.addEventListener('mousedown', (event) => {
        if (!menu.hidden && !menu.contains(event.target)) closeMenu();
    });

    // A note shows while the mouse is over its cell.
    const note = $('#note');
    grid.addEventListener('mouseover', (event) => {
        const cell = event.target.closest('td');
        note.hidden = !cell || !(cell.id in notes);
        if (note.hidden) return;
        note.textContent = notes[cell.id];
        note.style.left = `${cell.offsetLeft + cell.offsetWidth + 4}px`;
        note.style.top = `${cell.offsetTop}px`;
    });
    grid.addEventListener('mouseleave', () => (note.hidden = true));

    // --- The toolbar and the limit ---

    $('#undo').addEventListener('click', undo);
    $('#redo').addEventListener('click', redo);
    $('#add-row').addEventListener('click', () => insertRow(rows.length));
    $('#remove-rows').addEventListener('click', deleteRows);
    $('#save').addEventListener('click', save);
    $('#help').addEventListener('click', () => location.assign('/shortcuts'));
    document.addEventListener('keydown', (event) => {
        // Ctrl+S anywhere on the page saves the sheet, and never the page.
        if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
            event.preventDefault();
            if (event.target.closest('#grid')) return;
            if (editing) stopEdit(true);
            save();
        }
    });

    // The limit shows its thousands as it's typed, and the caret stays after the digit it followed.
    limitField.value = format(limit);
    limitField.addEventListener('input', () => {
        const digitsBefore = limitField.value.slice(0, limitField.selectionStart).replace(/\D/g, '').length;
        const digits = limitField.value.replace(/\D/g, '').slice(0, 7);
        limit = Number(digits);
        limitField.value = digits === '' ? '' : format(limit);
        let caret = 0;
        for (let seen = 0; seen < digitsBefore && caret < limitField.value.length; caret++) if (/\d/.test(limitField.value[caret])) seen++;
        limitField.setSelectionRange(caret, caret);
        refresh();
        changed();
    });

    build();
    paint();
    window.ledger = { cell: (name) => rows[parse(name).r][parse(name).c], selected: () => [...selected].sort() };
})();
