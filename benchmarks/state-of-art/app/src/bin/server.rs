//! Serves the application to the tools that need it in a process of its own, on a free port,
//! which it prints as `Server running at http://127.0.0.1:PORT`.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    app::testing::create().serve("127.0.0.1:0").await
}
