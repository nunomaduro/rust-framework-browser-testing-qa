const posts = document.querySelector('#posts');
const feedStatus = document.querySelector('#feed-status');
const more = document.querySelector('#load-more');
const cancel = document.querySelector('#cancel');
const auto = document.querySelector('#auto');
const fresh = document.querySelector('#fresh');
const lightbox = document.querySelector('#lightbox');
const lightboxImage = document.querySelector('#lightbox-image');

// Stories out of view get their picture when the reader scrolls the row to them...
const stories = new IntersectionObserver(
  (entries) => {
    for (const { isIntersecting, target } of entries) {
      if (!isIntersecting) continue;
      target.src = target.dataset.src;
      stories.unobserve(target);
    }
  },
  { root: document.querySelector('#stories') },
);
document.querySelectorAll('#stories img').forEach((image) => stories.observe(image));

async function loadTrending() {
  const trending = document.querySelector('#trending');
  const tags = await (await fetch('/trending')).json();
  trending.querySelector('ul').replaceChildren(...tags.map((tag) => Object.assign(document.createElement('li'), { textContent: tag })));
  trending.dataset.loads = String(Number(trending.dataset.loads) + 1);
}
loadTrending();

let loading = null;
let retry = null;

async function loadMore() {
  if (loading || posts.dataset.next === '') return;
  loading = new AbortController();
  clearTimeout(retry);
  more.disabled = true;
  cancel.hidden = false;
  feedStatus.textContent = 'Loading more photos…';
  try {
    const response = await fetch(`/feed/posts?before=${posts.dataset.next}`, { signal: loading.signal });
    if (response.status === 503) {
      // A busy server asks for a moment, so try once more by itself...
      feedStatus.textContent = 'The feed is busy. Trying again…';
      retry = setTimeout(loadMore, 2000);
      return;
    }
    if (!response.ok) throw new Error(`The feed answered ${response.status}`);
    posts.insertAdjacentHTML('beforeend', await response.text());
    posts.dataset.next = response.headers.get('x-next') ?? '';
    feedStatus.textContent = '';
    more.hidden = posts.dataset.next === '';
  } catch (error) {
    feedStatus.textContent = error.name === 'AbortError' ? 'Cancelled.' : 'Failed to load more photos.';
  } finally {
    loading = null;
    more.disabled = false;
    cancel.hidden = true;
  }
}

more.addEventListener('click', loadMore);
cancel.addEventListener('click', () => loading?.abort());
new IntersectionObserver(([entry]) => entry.isIntersecting && auto.checked && loadMore()).observe(document.querySelector('#sentinel'));

document.querySelector('#refresh').addEventListener('click', async () => {
  feedStatus.textContent = 'Refreshing…';
  try {
    const response = await fetch('/feed/posts');
    if (!response.ok) throw new Error(`The feed answered ${response.status}`);
    posts.innerHTML = await response.text();
    posts.dataset.next = response.headers.get('x-next') ?? '';
    posts.dataset.newest = posts.querySelector('.post')?.dataset.id ?? '0';
    fresh.hidden = true;
    more.hidden = posts.dataset.next === '';
    await loadTrending();
    feedStatus.textContent = 'Up to date.';
  } catch {
    feedStatus.textContent = 'Failed to refresh.';
  }
});

async function toggleLike(button) {
  // A second click while the first is on its way would count the like twice...
  if (button.dataset.pending) return;
  button.dataset.pending = 'true';
  const id = button.closest('.post').dataset.id;
  const count = button.querySelector('.count');
  const before = Number(count.textContent);
  const liked = button.getAttribute('aria-pressed') !== 'true';
  button.setAttribute('aria-pressed', String(liked));
  count.textContent = String(before + (liked ? 1 : -1));
  try {
    const response = await fetch(`/posts/${id}/like`, { method: liked ? 'POST' : 'DELETE' });
    if (!response.ok) throw new Error((await response.json()).message);
    count.textContent = String((await response.json()).likes);
    report('like', id, Number(liked));
  } catch (error) {
    button.setAttribute('aria-pressed', String(!liked));
    count.textContent = String(before);
    toast(error.message || "Couldn't save your like.");
  } finally {
    delete button.dataset.pending;
  }
}

function save(button) {
  const id = button.closest('.post').dataset.id;
  const request = new XMLHttpRequest();
  request.open('POST', `/posts/${id}/save`);
  request.onload = () => (button.textContent = request.status === 204 ? 'Saved' : 'Save');
  request.onerror = () => toast("Couldn't save the photo.");
  button.textContent = 'Saving…';
  request.send();
}

// The statistics live on their own subdomain, which takes JSON, so the browser asks its permission first...
async function share(button) {
  const id = button.closest('.post').dataset.id;
  const response = await fetch(`${location.protocol}//stats.${location.host}/api/events`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name: `share:${id}` }),
  });
  button.textContent = response.ok ? 'Shared' : 'Share';
}

let opening = null;

async function openLightbox(id) {
  opening = new AbortController();
  lightbox.dataset.state = 'loading';
  lightbox.dataset.post = id;
  lightbox.showModal();
  try {
    const details = await (await fetch(`/posts/${id}/details`, { signal: opening.signal })).json();
    document.querySelector('#lightbox-caption').textContent = `${details.caption}, by ${details.author}`;
    lightbox.dataset.hd = details.hd;
    lightboxImage.alt = details.caption;
    lightboxImage.src = details.large;
    await lightboxImage.decode();
    const comments = await (await fetch(`/posts/${id}/preview`, { signal: opening.signal })).json();
    document
      .querySelector('#lightbox-comments')
      .replaceChildren(...comments.map((comment) => Object.assign(document.createElement('li'), { textContent: `${comment.author}: ${comment.body}` })));
    lightbox.dataset.state = 'ready';
    report('lightbox', id);
  } catch (error) {
    if (error.name !== 'AbortError') lightbox.dataset.state = 'failed';
  }
}

lightbox.addEventListener('close', () => {
  opening?.abort();
  lightbox.dataset.state = 'closed';
  lightboxImage.removeAttribute('src');
  document.querySelector('#share-card').hidden = true;
  document.querySelector('#lightbox-comments').replaceChildren();
});
document.querySelector('#close-lightbox').addEventListener('click', () => lightbox.close());

// A worker downloads the largest size, so the page stays smooth while it arrives...
document.querySelector('#hd').addEventListener('click', () => {
  const worker = new Worker('/js/hd-worker.js');
  lightbox.dataset.quality = 'loading';
  worker.onmessage = ({ data }) => {
    lightboxImage.src = URL.createObjectURL(data);
    lightbox.dataset.quality = 'hd';
    worker.terminate();
  };
  worker.postMessage(lightbox.dataset.hd);
});

// Draw the card on a canvas, and turn its data URL into a file the reader can save...
document.querySelector('#make-card').addEventListener('click', async () => {
  const canvas = Object.assign(document.createElement('canvas'), { width: 400, height: 300 });
  const context = canvas.getContext('2d');
  context.fillStyle = '#1d2330';
  context.fillRect(0, 0, 400, 300);
  context.fillStyle = '#fff';
  context.font = '20px sans-serif';
  context.fillText(document.querySelector('#lightbox-caption').textContent, 16, 280, 368);
  const file = await (await fetch(canvas.toDataURL('image/png'))).blob();
  const card = document.querySelector('#share-card');
  card.src = URL.createObjectURL(file);
  card.hidden = false;
});

posts.addEventListener('click', (event) => {
  const button = event.target.closest('button');
  if (!button) return;
  if (button.matches('.like')) toggleLike(button);
  if (button.matches('.save')) save(button);
  if (button.matches('.share')) share(button);
  if (button.matches('.photo')) openLightbox(button.closest('.post').dataset.id);
});

async function pulse() {
  const { fresh: count, likes } = await (await fetch(`/feed/pulse?after=${posts.dataset.newest}`)).json();
  for (const post of posts.querySelectorAll('.post')) {
    const button = post.querySelector('.like');
    if (!button.dataset.pending && post.dataset.id in likes) button.querySelector('.count').textContent = String(likes[post.dataset.id]);
  }
  fresh.textContent = count === 1 ? '1 new photo' : `${count} new photos`;
  fresh.hidden = count === 0;
}

fresh.addEventListener('click', async () => {
  const response = await fetch(`/feed/posts?after=${posts.dataset.newest}`);
  posts.insertAdjacentHTML('afterbegin', await response.text());
  posts.dataset.newest = posts.querySelector('.post').dataset.id;
  fresh.hidden = true;
});

if (Number(posts.dataset.poll) > 0) setInterval(pulse, Number(posts.dataset.poll));
