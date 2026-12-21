//! Serves a local folder like a Nextcloud, for trying the app without a real one:
//! `cargo run -p musicplayer-core --example mock_nextcloud -- <folder>`

#[path = "../tests/support/mod.rs"]
mod support;

use std::{env, fs, future, io, path::Path};

use support::MockNextcloud;
use tokio::net::TcpListener;

const ADDRESS: &str = "127.0.0.1:8099";

#[tokio::main]
async fn main() -> io::Result<()> {
    let folder = env::args().nth(1).expect("usage: mock_nextcloud <folder>");
    let nextcloud = MockNextcloud::serve_on(TcpListener::bind(ADDRESS).await?).await;
    add_files(&nextcloud, Path::new(&folder), "")?;
    println!("Sign in with the address http://{ADDRESS}");
    future::pending().await
}

fn add_files(nextcloud: &MockNextcloud, folder: &Path, prefix: &str) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            add_files(nextcloud, &entry.path(), &format!("{path}/"))?;
        } else {
            nextcloud.put(&path, fs::read(entry.path())?);
        }
    }
    Ok(())
}
