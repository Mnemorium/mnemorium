//! The contract generator: writes the served `OpenAPI` document to standard output.

use std::io::{self, Write as _};

fn main() -> anyhow::Result<()> {
    let mut stdout = io::stdout();
    stdout.write_all(mnemorium::openapi_json()?.as_bytes())?;
    stdout.flush()?;
    Ok(())
}
