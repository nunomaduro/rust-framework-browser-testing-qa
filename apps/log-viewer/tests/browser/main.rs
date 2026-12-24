//! Browser tests for the log viewer at scale: lookups and steps on 20,000 rows, pages whose shape
//! could break the page script, large values between the browser and the test, long tests, busy
//! pages, and the proxy under load. Each timed step also has a budget of about four times what it
//! took on a busy machine.

mod busy;
mod endurance;
mod flows;
mod lookups;
mod shapes;
mod steps;
mod support;
mod wire;
