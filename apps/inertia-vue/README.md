# Inertia and Vue

A field journal with an Inertia and Vue 3 frontend, the counterpart of the React app in `inertia-spa`. Every page keeps one persistent layout with a scratchpad and a scrolling sidebar of bookmarks. Entries load ten at a time through a merge prop. Stats load when they scroll into view. A live page polls one prop. Entries are written with `useForm`, a remembered draft, and an upload whose progress shows.

## What it stresses

- a persistent layout that mounts once per document and keeps its state across client-side visits, back and forward, and form submissions
- scroll restoration for the window and for a `scroll-region`, after Inertia has saved the positions in the history entry
- `preserve-scroll` on a `Link` that posts, with `only` reloading one prop
- a merge prop appended by "Load more", `WhenVisible` with an optional prop, and `usePoll` with pause, resume, and stopping when the page is left
- `useForm` with `forceFormData`: `tags[0]`-style arrays and files in multipart, `progress`, `processing`, `isDirty`, `reset`, `clearErrors`, and a draft remembered in history
- every kind of `v-model`: `.trim`, `.number` on a number and a range input, radios, a select, a checkbox array, a boolean checkbox, and `.lazy`, which updates only once the field loses focus

## Running

The frontend is built with Vite. Run `npm ci && npm run build` once before the tests; `public/build` isn't committed.

```shell
cargo test --test browser
```

The suite has 117 tests.

Inertia saves scroll positions a moment after a scroll, so a test that scrolls asserts that the history entry has them (`history.state.documentScrollPosition` or `history.state.scrollRegions`) before it moves on. "Load more" leaves out `preserveUrl`: with it, Inertia 3.12 kept the first page's props in the history entry, so going back showed ten entries again.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `scroll::clicking_a_bookmark_below_the_sidebars_fold` | [11. A click missed an element clipped by a scrolled container or covered by a fixed bar](../../README.md#framework-bugs) |
| `settings::a_checked_box_found_by_its_label_is_checked` | [12. Checkbox assertions by label text read the label](../../README.md#framework-bugs) |
| `settings::a_checked_box_found_by_its_label_fails_assert_not_checked` | [12. Checkbox assertions by label text read the label](../../README.md#framework-bugs) |
