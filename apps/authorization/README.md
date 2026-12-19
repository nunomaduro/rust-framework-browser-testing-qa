# Authorization

A team wiki whose policies decide who reads, writes, publishes, locks, and purges each document. Two teams share it: admins, editors, viewers, and a suspended editor in one, and an editor in the other.

## What it stresses

- policies with `before`, `Option<&User>` for guests, `Access::deny` messages, `deny_as_not_found`, `deny_with_status`, an async policy on a `Team`, and `#[validate(authorize(...))]` on forms
- buttons and links that show per user, checked for six users with `acting_as`
- the 403 page with the policy's message, the 404 page for documents hidden from another team, and a JSON 403 read by `fetch`
- forged requests for actions whose buttons are hidden, and roles, locks, and limits that change in the database while a form is open
- several users in one test, through the login form and through a second `acting_as`

## Running

```shell
cargo test --test browser
```

The suite has 159 tests.
