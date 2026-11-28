//! The server launcher: the binary that starts the composition root in the library.

use mnemorium::app;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    app::run().await
}
