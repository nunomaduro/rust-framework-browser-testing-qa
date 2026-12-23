# PostgreSQL inventory

A stock list that several people change at once: edits that notice each other, stock that's taken under a lock, moves between two items in one transaction, and codes that only the database keeps unique. Every test runs on PostgreSQL and on MySQL.

## What it stresses

- `refresh_database` on two database servers, with a copy of the database per test and two visits in the test's one transaction
- database sessions, which every request reads and writes through the same connection as the test
- an insert that the database refuses, after which PostgreSQL rejects the rest of a transaction, and a page that keeps working
- a transaction of the application that rolls back inside the test's own
- two requests that lock the same row at the same moment, in one transaction and on connections of their own
- a lock that the test holds while the browser asks for the row

Under `refresh_database`, the whole test runs on one connection, so requests take turns and never wait for each other's locks. The tests in `locks` leave it out and commit to the database that the URL names. They empty it first and run one at a time on each server.

## Running

The tests need both servers. These commands start them as CI does:

```shell
docker run -d --name inventory-postgres -e POSTGRES_PASSWORD=password -e POSTGRES_DB=laravel -p 5432:5432 postgres:18
docker run -d --name inventory-mysql -e MYSQL_ROOT_PASSWORD=password -e MYSQL_DATABASE=laravel -p 3306:3306 mysql:8.4
cargo test --test browser
```

To use other servers, set `INVENTORY_POSTGRES_URL` and `INVENTORY_MYSQL_URL`. The tests delete every table in the databases they name.

The suite has 16 tests.
