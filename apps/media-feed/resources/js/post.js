const post = document.querySelector('#post');
const id = post.dataset.id;
const list = document.querySelector('#comments');
const commentsStatus = document.querySelector('#comments-status');

function add(comment) {
  const item = document.createElement('li');
  item.className = 'comment';
  item.id = `comment-${comment.id}`;
  item.append(Object.assign(document.createElement('strong'), { textContent: comment.author }), ` ${comment.body} `);
  const heart = Object.assign(document.createElement('button'), { type: 'button', className: 'heart', textContent: '♥ ' });
  heart.dataset.test = `heart-${comment.id}`;
  heart.append(Object.assign(document.createElement('span'), { textContent: String(comment.likes) }));
  item.append(heart);
  list.append(item);
}

let reader = null;
let stopped = false;

// The comments arrive one per line, and each shows as soon as its line is complete...
async function readComments() {
  try {
    const response = await fetch(`/posts/${id}/comments`);
    reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
    let rest = '';
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      const lines = (rest + value).split('\n');
      rest = lines.pop();
      lines.filter((line) => line !== '').forEach((line) => add(JSON.parse(line)));
    }
    const count = list.children.length;
    commentsStatus.textContent = stopped ? `Stopped after ${count} comments.` : `${count} comments`;
  } catch {
    commentsStatus.textContent = 'Comments were interrupted.';
  }
}
readComments();

document.querySelector('#stop').addEventListener('click', () => {
  stopped = true;
  reader?.cancel();
});

list.addEventListener('click', async (event) => {
  const heart = event.target.closest('.heart');
  if (!heart) return;
  const comment = heart.closest('.comment').id.replace('comment-', '');
  const { likes } = await (await fetch(`/comments/${comment}/like`, { method: 'POST' })).json();
  heart.querySelector('span').textContent = String(likes);
});

document.querySelector('#watch').addEventListener('click', (event) => {
  const viewers = document.querySelector('#viewers');
  const source = new EventSource(`/posts/${id}/viewers`);
  source.addEventListener('update', ({ data }) => {
    viewers.textContent = `${JSON.parse(data).viewers} watching`;
    viewers.dataset.updates = String(Number(viewers.dataset.updates ?? 0) + 1);
  });
  event.target.disabled = true;
});

// The server answers this request only when someone replies...
document.querySelector('#notify').addEventListener('click', async (event) => {
  event.target.disabled = true;
  event.target.textContent = 'Waiting for replies…';
  const replies = await (await fetch(`/posts/${id}/replies`)).json();
  replies.forEach(add);
  event.target.textContent = 'Notify me of replies';
  event.target.disabled = false;
});

document.querySelector('#show-sponsor').addEventListener('click', (event) => {
  const frame = Object.assign(document.createElement('iframe'), { id: 'sponsor', title: 'Sponsor', width: 320, height: 260 });
  frame.src = `${location.protocol}//ads.${location.host}/embeds/sponsor`;
  document.querySelector('#sponsor-slot').replaceChildren(frame);
  event.target.hidden = true;
});
