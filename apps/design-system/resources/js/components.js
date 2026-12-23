// Each component renders into an open shadow root, and components use each other inside theirs...
class Component extends HTMLElement {
    connectedCallback() {
        if (this.isReady) return;
        this.isReady = true;
        const root = this.shadowRoot ?? this.attachShadow({ mode: 'open', delegatesFocus: this.constructor.delegatesFocus });
        root.innerHTML = `<style>:host { display: block; margin: 0.5rem 0; } :host([hidden]) { display: none; } ${this.constructor.css ?? ''}</style>${this.constructor.html}`;
        this.ready(root);
    }
}

class FormComponent extends Component {
    static formAssociated = true;
    internals = this.attachInternals();
    get form() { return this.internals.form; }
    get name() { return this.getAttribute('name'); }
}

customElements.define('ui-button', class extends FormComponent {
    static delegatesFocus = true;
    static css = ':host { display: inline-block; }';
    static html = '<button type="button"><slot name="icon"></slot><slot></slot></button>';
    ready(root) {
        this.button = root.querySelector('button');
        this.formDisabledCallback(this.matches(':disabled'));
        this.button.addEventListener('click', () => {
            if (this.getAttribute('type') === 'submit') this.form.requestSubmit();
            if (this.getAttribute('type') === 'reset') this.form.reset();
        });
    }
    formDisabledCallback(disabled) { if (this.button) this.button.disabled = disabled; }
});

customElements.define('ui-field', class extends FormComponent {
    static delegatesFocus = true;
    static html = '<label><span></span> <input></label><slot name="hint">No hint.</slot><p role="alert"></p>';
    ready(root) {
        this.input = root.querySelector('input');
        root.querySelector('span').textContent = this.getAttribute('label');
        this.input.type = this.getAttribute('type') ?? 'text';
        this.alert = root.querySelector('p');
        this.input.addEventListener('input', () => this.update());
        this.addEventListener('invalid', (event) => { event.preventDefault(); this.alert.textContent = this.internals.validationMessage; });
        this.formDisabledCallback(this.matches(':disabled'));
        this.update();
    }
    get value() { return this.input.value; }
    set value(value) { this.input.value = value; this.update(); }
    update() {
        this.internals.setFormValue(this.input.value);
        const isMissing = this.hasAttribute('required') && this.input.value === '';
        this.internals.setValidity(isMissing ? { valueMissing: true } : {}, isMissing ? `${this.getAttribute('label')} is missing.` : '', this.input);
        if (!isMissing) this.alert.textContent = '';
    }
    formResetCallback() { this.value = ''; }
    formDisabledCallback(disabled) { if (this.input) this.input.disabled = disabled; }
    formStateRestoreCallback(state) { this.value = state; }
});

customElements.define('ui-switch', class extends FormComponent {
    static css = ':host { cursor: pointer; } :host([aria-checked=true]) i { background: green; } i { display: inline-block; width: 2rem; height: 1rem; background: #999; }';
    static html = '<i></i> <slot></slot>';
    ready() {
        this.setAttribute('role', 'switch');
        this.tabIndex = 0;
        this.checked = false;
        this.addEventListener('click', () => { if (!this.matches(':disabled')) this.checked = !this.checked; });
        this.addEventListener('keydown', (event) => { if (event.key === ' ') { event.preventDefault(); this.click(); } });
    }
    get checked() { return this.getAttribute('aria-checked') === 'true'; }
    set checked(checked) { this.setAttribute('aria-checked', checked); this.internals.setFormValue(checked ? 'true' : null); }
    formResetCallback() { this.checked = false; }
});

customElements.define('ui-rating', class extends FormComponent {
    static html = '<fieldset><legend><slot></slot></legend></fieldset>';
    ready(root) {
        const group = root.querySelector('fieldset');
        for (let level = 1; level <= 5; level++) {
            const label = document.createElement('label');
            label.innerHTML = `<input type="radio" name="star" value="${level}"> Level ${level}`;
            label.firstChild.addEventListener('change', () => this.internals.setFormValue(String(level)));
            group.append(label);
        }
    }
});

customElements.define('ui-dialog', class extends Component {
    static html = '<dialog><h2><slot name="title"></slot></h2><slot></slot><ui-button id="close">Close</ui-button></dialog>';
    ready(root) {
        this.dialog = root.querySelector('dialog');
        root.querySelector('#close').addEventListener('click', () => this.dialog.close());
    }
    open() { this.dialog.showModal(); }
});

customElements.define('ui-room-picker', class extends FormComponent {
    static html = `<p>Room: <output>none</output></p><ui-button id="choose">Choose a room</ui-button>
        <ui-dialog><span slot="title">Rooms</span><ui-field id="filter" label="Find a room"></ui-field><ul></ul></ui-dialog>`;
    ready(root) {
        const dialog = root.querySelector('ui-dialog');
        const list = root.querySelector('ul');
        root.querySelector('#choose').addEventListener('click', () => dialog.open());
        const render = () => {
            const filter = root.querySelector('#filter').value.toLowerCase();
            list.replaceChildren(...['Atrium', 'Library', 'Workshop'].filter((room) => room.toLowerCase().includes(filter)).map((room) => {
                const item = document.createElement('li');
                item.innerHTML = `<ui-button>${room}</ui-button>`;
                item.addEventListener('click', () => {
                    this.internals.setFormValue(room);
                    root.querySelector('output').textContent = room;
                    dialog.dialog.close();
                });
                return item;
            }));
        };
        root.querySelector('#filter').addEventListener('input', render);
        render();
    }
});

customElements.define('ui-tabs', class extends Component {
    static css = '[aria-selected=true] { font-weight: bold; }';
    static html = '<div role="tablist"></div><slot></slot>';
    ready(root) {
        const panels = [...this.children];
        const show = (current) => {
            panels.forEach((panel) => (panel.hidden = panel !== current));
            [...root.querySelectorAll('[role=tab]')].forEach((tab, index) => tab.setAttribute('aria-selected', panels[index] === current));
        };
        panels.forEach((panel) => {
            const tab = document.createElement('button');
            tab.setAttribute('role', 'tab');
            tab.textContent = panel.title;
            tab.addEventListener('click', () => show(panel));
            root.querySelector('[role=tablist]').append(tab);
        });
        show(panels[0]);
    }
});

// Shows what's in its `summary` slot, and nothing else that it's given...
customElements.define('ui-summary', class extends Component {
    static html = '<slot name="summary">Nothing to show.</slot>';
    ready() {}
});
