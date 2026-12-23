# Multi-tenant

Workspaces for several companies, each on its own subdomain with its own users and login. A main site leads to them, a public page for each company lives on a second domain, and a signed link takes a user from one workspace to another without a new login.

## What it stresses

- `visit` and `navigate` with URLs on subdomains of `APP_URL` and on another domain that a route uses, with the host intact
- links, redirects, new tabs, and generated URLs that cross from one host to another, and `back` and `forward` across three hosts
- a session, a cookie, and `localStorage` that belong to one host, next to a cookie for every subdomain
- `acting_as` and `cookie` on a workspace's host, with and without `SESSION_DOMAIN`
- two people in one test who follow links to the same host, where only the visit's cookie tells them apart
- frames of another origin on the same site

## Running

Each test gets its own migrated in-memory SQLite database.

```shell
cargo test --test browser
```

The suite has 23 tests.
