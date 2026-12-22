//! Starts the application as a server of the test's own, which is each test's clean state: a new
//! in-memory database and session store in about 6 ms.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

pub struct Server {
    process: Child,
    origin: String,
}

impl Server {
    pub fn start() -> Self {
        let binary = concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/target/release/server");
        let mut process = Command::new(binary).stderr(Stdio::piped()).spawn().expect("the server should start");
        let mut lines = BufReader::new(process.stderr.take().unwrap()).lines();
        let line = lines.next().unwrap().unwrap();
        let origin = line.split('`').nth(1).expect("the server prints its URL").to_owned();
        std::thread::spawn(move || lines.for_each(drop));

        Self { process, origin }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.origin)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The path of a file to upload. Chrome refuses one with `..` in it.
pub fn fixture(name: &str) -> String {
    let path = format!("{}/../../app/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::canonicalize(path).unwrap().to_str().unwrap().to_owned()
}

/// Every tool drives the headless shell that Laravel uses.
pub fn chrome() -> String {
    std::env::var("CHROME").expect("CHROME is the path of Chrome headless shell")
}
