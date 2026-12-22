- Framework: 45665ab (2026-12-22, Point app.url to the test server in browser tests)
- Machine: Intel(R) Xeon(R) Processor @ 2.60GHz, 8 CPUs, 16 GB
- System: Debian GNU/Linux 13 (trixie), x86_64
- Chrome: Google Chrome for Testing 159.0.8154.112
- Driver: agent-browser 0.45.1
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25)
- Crates: playwright-rs 0.22.0, chromiumoxide 0.9.1, viewpoint-core 0.4.3, thirtyfour 0.38.3, headless_chrome 1.0.22

|  | laravel | playwright-rs | chromiumoxide | viewpoint | thirtyfour | headless_chrome |
| --- | --- | --- | --- | --- | --- | --- |
| 100 tests, 1 worker, s | 31.4 (n=1) | 26 (n=1) | 24.1 (n=1) | 34.2 (n=1) | 70.5 (n=1) | 509 (n=1) |
| 100 tests, 8 workers, s | 4.76 (n=1) | 6.67 (n=1) | 4.98 (n=1) | 5.43 (n=1) | 10.7 (n=1) | 47.5 (n=1) |
| one short test, 1 worker, ms | 99.5 (80.1–400, n=40) | 106 (64.1–416, n=40) | 73.8 (60.2–367, n=40) | 66.4 (56–374, n=40) | 387 (354–894, n=40) | 1914 (1478–3084, n=40) |
| one medium test, 1 worker, ms | 268 (139–642, n=40) | 192 (110–701, n=40) | 209 (97.9–626, n=40) | 390 (114–735, n=40) | 642 (458–1593, n=40) | 5049 (2972–7588, n=40) |
| one long test, 1 worker, ms | 717 (482–1285, n=20) | 537 (144–1186, n=20) | 504 (374–1207, n=20) | 774 (185–1629, n=20) | 1158 (917–2395, n=20) | 11557 (8572–13683, n=20) |
| process start to first step, ms | 239 (n=1) | 447 (n=1) | 116 (n=1) | 89.3 (n=1) | 268 (n=1) | 719 (n=1) |
| one step of 200, ms | 33.4 (n=1) | 3.98 (n=1) | 21.8 (n=1) | 77.9 (n=1) | 44.4 (n=1) | 624 (n=1) |
| peak memory, 1 worker, MB | 290 (n=1) | 384 (n=1) | 273 (n=1) | 260 (n=1) | 287 (n=1) | 315 (n=1) |
| peak memory, 8 workers, MB | 764 (n=1) | 617 (n=1) | 412 (n=1) | 411 (n=1) | 835 (n=1) | 402 (n=1) |
| compile, clean, s | 142.7 | 48.6 | 117.2 | 77.8 | 65.5 | 128.9 |
| compile, after an edit, s | 9.1 | 16.2 | 14.6 | 20.3 | 10.2 | 2.2 |
| failures, 1 worker | 0 of 100 | 0 of 100 | 0 of 100 | 0 of 100 | 0 of 100 | 0 of 100 |
| processes left after a run, 1 worker (median) | 8 | 0 | 0 | 0 | 0 | 0 |
| failures, 8 workers | 0 of 100 | 0 of 100 | 0 of 100 | 0 of 100 | 0 of 100 | 0 of 100 |
| processes left after a run, 8 workers (median) | 64 | 0 | 0 | 0 | 0 | 0 |
| lines of test code | 1069 | 1913 | 1285 | 2469 | 2705 | 1285 |
| lines of support code | 1 | 96 | 189 | 93 | 95 | 163 |

What failed:

