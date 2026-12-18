# Slow and async content

Content that arrives late: slow pages and redirects from the server, data fetched after the page loads, polling, server-sent events, timers, a debounced search, and a request that fails once before a retry succeeds.

## What it stresses

- server delays from 0 to 4 seconds, just under the 5-second wait
- steps that wait for elements that appear, unlock, or go away
- an `EventStream` of up to 20 events
- a debounced search whose older, slower answer arrives last and is ignored

## Running

The suite takes about 20 seconds, most of it in deliberate delays.

```shell
cargo test --test browser
```

The suite has 101 tests.
