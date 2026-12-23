// The only code that may turn text into markup, and it escapes the text first...
const policy = trustedTypes.createPolicy('bank', {
    createHTML: (text) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/\*(.+?)\*/g, '<strong>$1</strong>'),
});

const amount = document.querySelector('[name=amount]');
amount?.addEventListener('input', () => {
    document.querySelector('#preview').innerHTML = policy.createHTML(`You send *€${amount.value}* to ${document.querySelector('[name=to]').value}`);
});

document.querySelector('#copy')?.addEventListener('click', async ({ target }) => {
    await navigator.clipboard.writeText(document.querySelector('#summary').textContent);
    target.textContent = 'Copied';
});

document.querySelector('#careless')?.addEventListener('click', () => {
    document.querySelector('#output').innerHTML = '<b>markup from a string</b>';
});
