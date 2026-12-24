(() => {
    const house = new Map(window.house.map((seat) => [seat.id, seat]));
    const chart = document.getElementById('chart');
    const viewport = document.getElementById('viewport');
    const frame = document.getElementById('chart-frame');
    const tooltip = document.getElementById('tooltip');
    const menu = document.getElementById('seat-menu');
    const minimap = document.getElementById('minimap');
    const offers = document.getElementById('offers');
    const basket = document.getElementById('basket');
    const bin = document.getElementById('bin');
    const info = document.getElementById('info');
    const form = document.getElementById('checkout');
    const colors = { free: '#3b8f5a', chosen: '#f2b705', taken: '#9aa0a6' };
    const state = { chosen: [], anchor: null, scale: 1, x: 0, y: 0 };

    const byId = (id) => document.getElementById(`seat-${id}`);
    const seatOf = (target) => house.get(target.closest?.('.seat')?.dataset.seat);
    const say = (text) => info && (info.textContent = text);

    // The pointer log: what every press, click, and drop was, and where it landed.
    window.events = [];
    const log = document.getElementById('event-log');
    const record = (event) => {
        const target = event.target instanceof Element ? event.target : null;
        const entry = {
            type: event.type,
            target: target?.closest('[id]')?.id ?? '',
            tag: target?.localName ?? '',
            clientX: event.clientX,
            clientY: event.clientY,
            offsetX: event.offsetX,
            offsetY: event.offsetY,
            button: event.button,
            buttons: event.buttons,
            detail: event.detail,
            shiftKey: event.shiftKey,
            ctrlKey: event.ctrlKey,
            altKey: event.altKey,
            metaKey: event.metaKey,
            data: event.type === 'drop' ? event.dataTransfer.getData('text/plain') : null,
        };
        window.events.push(entry);
        if (log) {
            const keys = ['shift', 'ctrl', 'alt', 'meta'].filter((key) => entry[`${key}Key`]).join('+');
            const line = document.createElement('li');
            line.textContent = `${entry.type} ${entry.target || entry.tag} at ${Math.round(entry.clientX)},${Math.round(entry.clientY)} button ${entry.button} buttons ${entry.buttons} detail ${entry.detail} ${keys}`;
            log.append(line);
        }
    };
    for (const type of ['pointerdown', 'pointerup', 'mousedown', 'mouseup', 'click', 'dblclick', 'auxclick', 'contextmenu', 'dragstart', 'drop', 'dragend']) {
        document.addEventListener(type, record, true);
    }

    // Choosing seats.
    const isChosen = (id) => state.chosen.includes(id);
    const choose = (id, before = null) => {
        const seat = house.get(id);
        if (!seat || seat.taken || isChosen(id)) return;
        const at = before === null ? -1 : state.chosen.indexOf(before);
        if (at === -1) state.chosen.push(id);
        else state.chosen.splice(at, 0, id);
    };
    const drop = (id) => {
        state.chosen = state.chosen.filter((chosen) => chosen !== id);
    };
    const toggle = (id) => (isChosen(id) ? drop(id) : choose(id));
    const total = () => state.chosen.reduce((sum, id) => sum + house.get(id).price, 0);
    const seats = (count) => (count === 0 ? 'No seats' : count === 1 ? '1 seat' : `${count} seats`);

    const paint = (element) => {
        const seat = house.get(element.dataset.seat);
        const chosen = isChosen(seat.id);
        element.classList.toggle('chosen', chosen);
        element.setAttribute('aria-pressed', String(chosen));
        element.setAttribute('fill', seat.taken ? colors.taken : chosen ? colors.chosen : colors.free);
    };

    const render = () => {
        chart.querySelectorAll('.seat').forEach(paint);
        chart.dataset.chosen = state.chosen.join(',');

        const list = document.getElementById('basket-list');
        if (list) {
            list.replaceChildren(
                ...state.chosen.map((id) => {
                    const item = document.createElement('li');
                    item.id = `basket-${id}`;
                    item.dataset.seat = id;
                    item.draggable = true;
                    item.append(`${id} · £${house.get(id).price}`);
                    const remove = document.createElement('button');
                    remove.type = 'button';
                    remove.textContent = '×';
                    remove.setAttribute('aria-label', `Remove ${id}`);
                    remove.addEventListener('click', () => {
                        drop(id);
                        render();
                    });
                    item.append(remove);
                    return item;
                }),
            );
            document.getElementById('count').textContent = seats(state.chosen.length);
            document.getElementById('total').textContent = `Total: £${total()}`;
            form.elements.seats.value = state.chosen.join(',');
            document.getElementById('reserve').disabled = state.chosen.length === 0;
        }

        const summary = document.getElementById('summary');
        if (summary) {
            summary.textContent = state.chosen.length === 0 ? 'No seats' : `${seats(state.chosen.length)} · £${total()}`;
            document.getElementById('continue').href = state.chosen.length === 0 ? '/' : `/?seats=${state.chosen.join(',')}`;
        }
        drawMinimap();
    };

    // A click chooses a seat, and with Shift held, every free seat of the row up to it.
    chart.addEventListener('click', (event) => {
        const seat = seatOf(event.target);
        if (seat) {
            if (seat.taken) return say(`Seat ${seat.id} is taken.`);
            const anchor = house.get(state.anchor);
            if (event.shiftKey && anchor && anchor.row === seat.row) {
                const [from, to] = [anchor.number, seat.number].sort((a, b) => a - b);
                for (const other of house.values()) {
                    if (other.row === seat.row && other.number >= from && other.number <= to) choose(other.id);
                }
            } else {
                toggle(seat.id);
                state.anchor = seat.id;
            }
            say(`${seats(state.chosen.length)} chosen.`);
            return render();
        }

        const section = event.target.closest('.section');
        if (section) return focusOn(section.dataset.section);
        const row = event.target.closest('.row-label');
        if (row) {
            const inRow = [...house.values()].filter((seat) => seat.row === row.dataset.row);
            return say(`Row ${row.dataset.row}: ${inRow.filter((seat) => !seat.taken).length} of ${inRow.length} seats free.`);
        }
        if (event.target.closest('.aisle')) return say(event.target.closest('.aisle').querySelector('title').textContent + '. Keep it clear.');
        if (event.target.closest('#mixing-desk')) return say('The mixing desk. No seats here.');
        if (event.target.closest('#stage')) return say('The stage.');
        if (event.target.closest('#pillar')) return say('A pillar. The seat behind it is half price.');
        if (event.target.closest('#standing')) return say('Standing room opens when the seats sell out.');
    });

    chart.addEventListener('keydown', (event) => {
        const seat = seatOf(event.target);
        if (!seat) return;
        if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault();
            if (!seat.taken) toggle(seat.id);
            state.anchor = seat.id;
            render();
        }
        const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
        if (step) {
            event.preventDefault();
            byId(`${seat.row}${seat.number + step}`)?.focus();
        }
    });

    document.getElementById('best')?.addEventListener('click', () => {
        const best = [...(offers?.querySelectorAll('[draggable=true]') ?? [])].map((offer) => offer.dataset.seat).find((id) => !isChosen(id));
        if (best) choose(best);
        render();
    });
    document.getElementById('clear').addEventListener('click', () => {
        state.chosen = [];
        render();
    });

    const sectionNames = { stalls: 'Stalls', circle: 'Circle', gallery: 'Gallery', boxes: 'Boxes' };
    const focusOn = (section) => {
        chart.querySelectorAll('.section').forEach((path) => path.classList.toggle('focused', path.dataset.section === section));
        chart.dataset.focus = section ?? '';
        const inSection = [...house.values()].filter((seat) => seat.section === section);
        const text = section ? `Section: ${sectionNames[section]} · ${inSection.filter((seat) => !seat.taken).length} of ${inSection.length} seats free` : 'Section: none';
        const focus = document.getElementById('focus');
        if (focus) focus.textContent = text;
    };

    // The tooltip and the halo follow the seat under the mouse.
    const inChart = (box) => {
        const toChart = chart.getScreenCTM().inverse();
        return new DOMPoint(box.x + box.width / 2, box.y + box.height / 2).matrixTransform(toChart);
    };
    chart.addEventListener(
        'mouseenter',
        (event) => {
            const seat = seatOf(event.target);
            if (!seat || event.target !== event.target.closest('.seat')) return;
            const box = event.target.getBoundingClientRect();
            const middle = inChart(box);
            const halo = document.getElementById('halo');
            halo.setAttribute('cx', middle.x);
            halo.setAttribute('cy', middle.y);
            halo.setAttribute('opacity', '1');
            if (!tooltip) return;
            const around = frame.getBoundingClientRect();
            const zoom = frame.currentCSSZoom ?? 1;
            tooltip.textContent = `${seat.id} · ${seat.section_name} · £${seat.price}${seat.taken ? ' · taken' : seat.restricted ? ' · restricted view' : ''}`;
            tooltip.dataset.seat = seat.id;
            tooltip.style.left = `${(box.x + box.width / 2 - around.x) / zoom}px`;
            tooltip.style.top = `${(box.y - around.y) / zoom - 6}px`;
            tooltip.hidden = false;
        },
        true,
    );
    chart.addEventListener(
        'mouseleave',
        (event) => {
            if (!(event.target instanceof Element) || !event.target.matches('.seat')) return;
            document.getElementById('halo').setAttribute('opacity', '0');
            if (tooltip) tooltip.hidden = true;
        },
        true,
    );

    // The menu of a seat opens where the right mouse button was pressed.
    if (menu) {
        const close = () => {
            menu.hidden = true;
        };
        chart.addEventListener('contextmenu', (event) => {
            const seat = seatOf(event.target);
            if (!seat) return;
            event.preventDefault();
            menu.dataset.seat = seat.id;
            document.getElementById('menu-seat').textContent = `Seat ${seat.id} · £${seat.price}`;
            const button = document.getElementById('menu-toggle');
            button.textContent = seat.taken ? 'Taken' : isChosen(seat.id) ? 'Remove from basket' : 'Add to basket';
            button.disabled = seat.taken;
            document.getElementById('menu-view').href = `/sections/${seat.section}?seat=${seat.id}`;
            menu.style.left = `${event.clientX}px`;
            menu.style.top = `${event.clientY}px`;
            menu.hidden = false;
        });
        document.getElementById('menu-toggle').addEventListener('click', () => {
            toggle(menu.dataset.seat);
            close();
            render();
        });
        document.addEventListener('pointerdown', (event) => {
            if (event.button === 0 && !menu.contains(event.target)) close();
        });
        document.addEventListener('keydown', (event) => {
            if (event.key === 'Escape') close();
        });
    }

    // Zooming and panning move the chart with a transform. The gallery's benches are too small to
    // draw until the chart is zoomed in, so they come when the zoom's transition ends.
    let applied = '';
    let fallback = 0;
    const benches = () => {
        const drawn = chart.querySelectorAll('.bench');
        if (state.scale < 2) return drawn.forEach((bench) => bench.remove());
        if (drawn.length > 0) return;
        for (const seat of house.values()) {
            if (seat.shape !== 'bench') continue;
            const bench = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
            const attributes = { id: `seat-${seat.id}`, class: `seat bench${seat.taken ? ' taken' : ''}`, cx: seat.x, cy: seat.y, r: 6, tabindex: 0, role: 'button', 'aria-label': `Seat ${seat.id}`, 'data-seat': seat.id, 'data-row': seat.row, 'data-section': seat.section, 'data-price': seat.price };
            for (const [name, value] of Object.entries(attributes)) bench.setAttribute(name, value);
            if (seat.taken) bench.setAttribute('aria-disabled', 'true');
            paint(bench);
            document.getElementById('pillar').before(bench);
        }
    };
    const settle = () => {
        clearTimeout(fallback);
        chart.classList.remove('zooming');
        chart.dataset.zoom = String(state.scale);
        chart.dataset.pan = `${state.x},${state.y}`;
        benches();
        drawMinimap();
    };
    const apply = (animated) => {
        const transform = `translate(${state.x}px, ${state.y}px) scale(${state.scale})`;
        if (transform === applied) return settle();
        applied = transform;
        chart.classList.toggle('zooming', animated);
        chart.style.transform = transform;
        if (!animated) return settle();
        // A hidden tab never ends a transition.
        clearTimeout(fallback);
        fallback = setTimeout(settle, 600);
    };
    chart.addEventListener('transitionend', (event) => {
        if (event.target === chart && event.propertyName === 'transform') settle();
    });
    // Keep the point of the chart at `(x, y)` where it is, and scale the chart around it.
    const zoomAt = (x, y, factor) => {
        const scale = Math.min(4, Math.max(1, state.scale * factor));
        state.x += (state.scale - scale) * x;
        state.y += (state.scale - scale) * y;
        state.scale = scale;
        if (scale === 1) [state.x, state.y] = [0, 0];
        apply(true);
    };
    const center = () => [(400 - state.x) / state.scale, (240 - state.y) / state.scale];

    if (!('fixed' in viewport.dataset)) {
        document.getElementById('zoom-in').addEventListener('click', () => zoomAt(...center(), 2));
        document.getElementById('zoom-out').addEventListener('click', () => zoomAt(...center(), 0.5));
        document.getElementById('reset').addEventListener('click', () => {
            Object.assign(state, { scale: 1, x: 0, y: 0 });
            apply(true);
        });
        viewport.addEventListener('dblclick', (event) => {
            if (seatOf(event.target) || event.target.closest('a, button')) return;
            const point = new DOMPoint(event.clientX, event.clientY).matrixTransform(chart.getScreenCTM().inverse());
            zoomAt(point.x, point.y, event.shiftKey ? 0.5 : 2);
        });

        // Dragging the floor pans the chart. Dragging a seat carries it to the basket.
        let pan = null;
        let carried = null;
        let moved = false;
        viewport.addEventListener('pointerdown', (event) => {
            if (event.button !== 0 || event.target.closest('a, button')) return;
            moved = false;
            const seat = seatOf(event.target);
            if (seat) {
                carried = seat.taken ? null : { seat, x: event.clientX, y: event.clientY, ghost: null };
                return;
            }
            pan = { x: event.clientX, y: event.clientY, fromX: state.x, fromY: state.y };
        });
        viewport.addEventListener('pointermove', (event) => {
            if (!pan) return;
            // The button went up outside the window.
            if (!(event.buttons & 1)) return (pan = null);
            const [byX, byY] = [event.clientX - pan.x, event.clientY - pan.y];
            if (Math.abs(byX) + Math.abs(byY) < 4 && !moved) return;
            // A captured pointer sends its click to the viewport, so capture it only once it drags.
            if (!moved) viewport.setPointerCapture(event.pointerId);
            moved = true;
            state.x = pan.fromX + byX;
            state.y = pan.fromY + byY;
            apply(false);
        });
        viewport.addEventListener('pointerup', () => {
            pan = null;
        });
        // The click that ends a pan isn't a click on what's under the mouse.
        viewport.addEventListener(
            'click',
            (event) => {
                if (moved) event.stopPropagation();
                moved = false;
            },
            true,
        );

        document.addEventListener('pointermove', (event) => {
            if (!carried) return;
            if (!carried.ghost) {
                if (Math.abs(event.clientX - carried.x) + Math.abs(event.clientY - carried.y) < 4) return;
                carried.ghost = document.createElement('div');
                carried.ghost.id = 'ghost';
                carried.ghost.textContent = carried.seat.id;
                document.body.append(carried.ghost);
                document.body.classList.add('adding');
            }
            carried.ghost.style.left = `${event.clientX}px`;
            carried.ghost.style.top = `${event.clientY}px`;
        });
        document.addEventListener('pointerup', (event) => {
            if (!carried) return;
            if (carried.ghost) {
                carried.ghost.remove();
                document.body.classList.remove('adding');
                if (document.elementFromPoint(event.clientX, event.clientY)?.closest('#basket')) {
                    choose(carried.seat.id);
                    render();
                }
            }
            carried = null;
        });

        // The browser scrolls the clipped viewport to a seat that gets the focus, so pan there instead.
        viewport.addEventListener('scroll', () => {
            if (viewport.scrollLeft === 0 && viewport.scrollTop === 0) return;
            state.x -= viewport.scrollLeft;
            state.y -= viewport.scrollTop;
            viewport.scrollTo(0, 0);
            apply(false);
        });
    }

    // The minimap draws the chart at a quarter of its size. A click focuses the section under it,
    // and centers a zoomed chart there.
    function drawMinimap() {
        if (!minimap) return;
        const context = minimap.getContext('2d');
        context.setTransform(0.25, 0, 0, 0.25, 0, 0);
        context.clearRect(0, 0, 800, 480);
        context.fillStyle = '#5b4636';
        context.fillRect(250, 10, 300, 40);
        for (const path of chart.querySelectorAll('.section')) {
            context.fillStyle = path.classList.contains('focused') ? '#cde4ff' : '#e6dfd0';
            context.fill(new Path2D(path.getAttribute('d')), 'evenodd');
        }
        context.strokeStyle = '#0a5bd3';
        context.lineWidth = 6;
        context.strokeRect(-state.x / state.scale, -state.y / state.scale, 800 / state.scale, 480 / state.scale);
    }
    minimap?.addEventListener('click', (event) => {
        const point = new DOMPoint(event.offsetX * 4, event.offsetY * 4);
        const section = [...chart.querySelectorAll('.section')].find((path) => path.isPointInFill(point));
        focusOn(section?.dataset.section ?? null);
        const clamp = (value, size) => Math.min(0, Math.max(size - size * state.scale, value));
        state.x = clamp(400 - point.x * state.scale, 800);
        state.y = clamp(240 - point.y * state.scale, 480);
        apply(false);
    });

    // The offers and the basket's seats are dragged with the browser's own drag and drop.
    if (offers) {
        const dragged = 'application/x-seat-in-basket';
        offers.addEventListener('dragstart', (event) => {
            event.dataTransfer.setData('text/plain', event.target.closest('[data-seat]').dataset.seat);
            event.dataTransfer.effectAllowed = 'copy';
        });
        basket.addEventListener('dragstart', (event) => {
            event.dataTransfer.setData('text/plain', event.target.closest('[data-seat]').dataset.seat);
            event.dataTransfer.setData(dragged, '1');
            event.dataTransfer.effectAllowed = 'move';
            // The browser cancels a drag whose page changes under it at once.
            setTimeout(() => (bin.hidden = false), 0);
        });
        basket.addEventListener('dragend', () => {
            bin.hidden = true;
            bin.classList.remove('over');
        });
        basket.addEventListener('dragover', (event) => {
            event.preventDefault();
            basket.classList.add('over');
            bin.classList.toggle('over', bin.contains(event.target));
        });
        basket.addEventListener('dragleave', () => basket.classList.remove('over'));
        basket.addEventListener('drop', (event) => {
            event.preventDefault();
            basket.classList.remove('over');
            const id = event.dataTransfer.getData('text/plain');
            const fromBasket = event.dataTransfer.types.includes(dragged);
            if (bin.contains(event.target)) {
                if (fromBasket) drop(id);
            } else if (!fromBasket) {
                choose(id, event.target.closest('#basket-list [data-seat]')?.dataset.seat ?? null);
            }
            bin.hidden = true;
            render();
        });
    }

    for (const id of (form?.elements.seats.value ?? '').split(',')) choose(id);
    render();
    settle();

    window.seatMap = {
        get chosen() {
            return [...state.chosen];
        },
        get scale() {
            return state.scale;
        },
        get pan() {
            return [state.x, state.y];
        },
    };
})();
