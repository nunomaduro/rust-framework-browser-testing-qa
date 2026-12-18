# CRUD with a database

A library catalogue in SQLite: books and their authors, with search, genre and availability filters, sorting, pagination, and forms to add, edit, lend, and delete books.

## What it stresses

- models created in the test and read by the browser through the same in-memory database
- query strings that drive filters, sorting, and pagination
- `PUT` and `DELETE` forms through `_method`, and a `confirm` dialog before deleting
- validation errors with old input on create and edit

## Running

Each test gets its own migrated in-memory SQLite database.

```shell
cargo test --test browser
```

The suite has 126 tests.
