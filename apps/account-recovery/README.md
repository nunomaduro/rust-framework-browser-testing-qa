# Account recovery

Proving an account is yours and getting back into it: email verification, password resets, a one-time sign-in link, and a newsletter's unsubscribe link. Each test fakes mail, reads the link from the queued email, and either visits it or opens the email itself in the browser and clicks it.

## What it stresses

- signed and temporary signed URLs: tampered signatures, hashes, expiries, users, and query parameters, and `ValidateSignature::ignore` for tracking parameters
- expiry checked with `app.travel`, whose clock the browser's requests share: links, reset tokens, throttles, and the session
- single-use links: reset tokens, and a sign-in link spent with `cache::add`
- `Throttle` on resending verification, the forgot form, and the sign-in link form, and the 429 page
- `RequireVerifiedEmail` with `Redirect::intended` back to the page the user wanted
- emails opened as `data:` pages, so their links are clicked as a person would click them

## Running

```shell
cargo test --test browser
```

The suite has 109 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `verification::the_link_in_the_emails_small_print_verifies_too` | [8. A click missed a link that wraps across lines](../../README.md#framework-bugs) |
