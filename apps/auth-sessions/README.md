# Auth and sessions

Registration, login with "remember me" and throttling, a protected dashboard, profile and password changes, an admin area that returns 403 to other users, and notes kept in the session.

## What it stresses

- `acting_as` signing a user in, and logging out in the browser signing them out
- CSRF protection, including a cross-site form served from another origin
- login throttling and the redirect to the intended page
- session data surviving visits within a test and not between tests

## Running

```shell
cargo test --test browser
```

The suite has 134 tests.
