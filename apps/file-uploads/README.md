# File uploads

An avatar shown from the public disk, documents that add up across uploads, and a CSV import that reads the file. Each rule on a file checks its contents or its name.

## What it stresses

- `attach` with fixtures from `tests/fixtures`
- file rules on size and type that read the contents, so a text file named `.png` is still refused
- a faked `public` disk whose files are still served at `/storage`
- a client-side preview of the chosen file before it's uploaded

## Running

Choosing several files for one `<input multiple>` isn't tested: `attach` takes one path (framework bug 4 in the [root README](../../README.md#framework-bugs)).

```shell
cargo test --test browser
```

The suite has 101 tests.
