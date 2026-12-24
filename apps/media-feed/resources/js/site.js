// Shared by every page: analytics beacons, the toast, and the avatar component.
const PLACEHOLDER =
  "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='32' height='32'%3E%3Ccircle cx='16' cy='16' r='16' fill='%23c9c5bb'/%3E%3C/svg%3E";

function report(event, post = 0, value = 0) {
  navigator.sendBeacon(`/beacons?event=${event}&post=${post}&value=${value}`);
}

function toast(message) {
  const element = document.querySelector('#toast');
  element.textContent = message;
  element.hidden = false;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => (element.hidden = true), 4000);
}

class FeedAvatar extends HTMLElement {
  connectedCallback() {
    if (this.shadowRoot) return;
    const image = new Image(32, 32);
    image.alt = this.getAttribute('user');
    image.style.cssText = 'display: block; border-radius: 50%; background: #eee';
    // A person without a picture gets the gray circle...
    image.onerror = () => {
      image.onerror = null;
      image.src = PLACEHOLDER;
    };
    image.src = `/avatars/${this.getAttribute('user')}`;
    this.attachShadow({ mode: 'open' }).append(image);
  }
}
customElements.define('feed-avatar', FeedAvatar);

// Report how far the reader got, once the scrolling has stopped for a moment...
let deepest = 0;
let scrolled = null;
addEventListener(
  'scroll',
  () => {
    deepest = Math.max(deepest, Math.round(scrollY));
    clearTimeout(scrolled);
    scrolled = setTimeout(() => report('scroll', 0, deepest), 300);
  },
  { passive: true },
);

addEventListener('pagehide', () => report('leave', Number(document.querySelector('#post')?.dataset.id ?? 0)));
