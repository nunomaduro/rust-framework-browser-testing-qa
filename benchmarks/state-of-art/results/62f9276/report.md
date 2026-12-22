- Framework: 62f9276 (2026-12-22, Removes more comments)
- Machine: Intel(R) Xeon(R) Processor @ 2.60GHz, 8 CPUs, 16 GB
- System: Debian GNU/Linux 13 (trixie), x86_64
- Chrome: Google Chrome for Testing 159.0.8154.112
- Driver: agent-browser 0.45.1
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25)
- Crates: playwright-rs 0.22.0, chromiumoxide 0.9.1, viewpoint-core 0.4.3, thirtyfour 0.38.3, headless_chrome 1.0.22

|  | laravel | playwright-rs | chromiumoxide | viewpoint | thirtyfour | headless_chrome |
| --- | --- | --- | --- | --- | --- | --- |
| 100 tests, 1 worker, s | 32.4 (31.9–33.5, n=3) | 24.8 (24.2–26.7, n=3) | 24.4 (23.4–24.6, n=3) | 34.2 (33.8–35.1, n=4) | 68.8 (68.2–71.1, n=4) | 510 (508–510, n=3) |
| 100 tests, 8 workers, s | 4.79 (4.66–5.12, n=4) | 5.92 (5.19–6.4, n=4) | 4.51 (4.35–4.75, n=4) | 5.38 (5.29–34.5, n=4) | 10.5 (10.3–10.9, n=4) | 49.4 (46.3–51, n=4) |
| one short test, 1 worker, ms | 93.9 (75.5–397, n=120) | 88.2 (54.7–406, n=120) | 71.5 (59.6–376, n=120) | 69.1 (53.8–376, n=160) | 394 (304–906, n=160) | 1968 (1272–3256, n=120) |
| one medium test, 1 worker, ms | 280 (145–680, n=120) | 185 (102–692, n=120) | 215 (100–640, n=120) | 398 (95.5–750, n=160) | 648 (419–1525, n=160) | 5047 (2601–7592, n=120) |
| one long test, 1 worker, ms | 733 (482–1301, n=60) | 553 (131–1256, n=60) | 501 (333–1176, n=60) | 776 (181–1630, n=80) | 1150 (709–2453, n=80) | 11747 (8643–14024, n=60) |
| process start to first step, ms | – | – | – | – | – | – |
| one step of 200, ms | – | – | – | – | – | – |
| peak memory, 1 worker, MB | – | – | – | – | – | – |
| peak memory, 8 workers, MB | – | – | – | – | – | – |
| compile, clean, s | 134.7 | 49.1 | 105.9 | 73.1 | 59.3 | 126.0 |
| compile, after an edit, s | 8.9 | 16.1 | 14.1 | 19.8 | 9.7 | 2.2 |
| failures, 1 worker | 0 of 300 | 0 of 300 | 0 of 300 | 0 of 400 | 1 of 400 | 0 of 300 |
| processes left after a run, 1 worker (median) | 8 | 0 | 0 | 0 | 0 | 0 |
| failures, 8 workers | 0 of 400 | 0 of 400 | 0 of 400 | 1 of 400 | 3 of 400 | 0 of 400 |
| processes left after a run, 8 workers (median) | 64 | 0 | 0 | 0 | 0 | 0 |
| lines of test code | 1069 | 1913 | 1285 | 2469 | 2705 | 1285 |
| lines of support code | 1 | 96 | 189 | 93 | 95 | 163 |

What failed:

- thirtyfour, 1 workers, 1×: Error: Body(WebDriverError(StaleElementReference(WebDriverErrorInfo { status: 404, error: "", value: WebDriverErrorValue { message: "stale element reference: st (long::a_new_customer_explores)
- thirtyfour, 8 workers, 2×: Error: Body(WebDriverError(StaleElementReference(WebDriverErrorInfo { status: 404, error: "", value: WebDriverErrorValue { message: "stale element reference: st (long::three_uploads_in_a_row, medium::a_session_survives_a_reload)
- thirtyfour, 8 workers, 1×: Error: Body(WebDriverError(UnknownError(WebDriverErrorInfo { status: 500, error: "", value: WebDriverErrorValue { message: "unknown error: unhandled inspector e (long::three_uploads_in_a_row)
- viewpoint, 8 workers, 1×: wait error: timeout after 30s Caused by: timeout after 30s note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace  (short::home_links_to_the_login)
