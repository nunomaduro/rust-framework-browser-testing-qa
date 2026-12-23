use std::process::ExitCode;

/// The tests run this binary's `reverb:start`, which needs a process of its own.
fn main() -> ExitCode {
    app::configure().run()
}
