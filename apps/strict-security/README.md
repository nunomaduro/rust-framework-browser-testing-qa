# Strict security

A bank whose pages allow only what they need: scripts and styles with a nonce, markup only from a Trusted Types policy, no framing, and isolation from other sites. Statements open in a sandbox without an origin of their own, and mail shows in a frame that runs no script.

## What it stresses

- every kind of step and assertion under a policy without `unsafe-inline` and `unsafe-eval`, with no violation caused by the test itself
- Trusted Types, which stop markup from strings, in the page's scripts and in the test's
- the browser's own reports of what the policy stopped, posted to the application
- pages in a `sandbox`, whose origin is `null`, without cookies or storage, in a second tab and in the history
- two people whose sandboxed pages look the same to the server
- mail in a frame that can't run scripts, read with a script on the page around it
- `Cross-Origin-Opener-Policy`, `Cross-Origin-Embedder-Policy`, and `Permissions-Policy` across a login, a transfer, and a copy button

## Running

```shell
cargo test --test browser
```

The suite has 9 tests.
