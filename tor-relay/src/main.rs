use anyhow::Result;
use arti_client::TorClient;
use arti_client::config::TorClientConfig;
use futures::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<()> {
    let config = TorClientConfig::default();

    let tor_client = TorClient::create_bootstrapped(config).await?;

    let mut stream = tor_client.connect(("example.com", 80)).await?;


// Write out an HTTP request.
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: example.com\r\nConnection: close\r\n\r\n")
        .await?;
// IMPORTANT: Make sure the request was written.
// Arti buffers data, so flushing the buffer is usually required.
    stream.flush().await?;

// Read and print the result.
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).await?;

    println!("{}", String::from_utf8_lossy(&buf));


    Ok(())
}

