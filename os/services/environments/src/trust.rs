//! Is the certificate socket there to be used? An app's trust module is
//! replaced by a client of that socket, so an app given a socket where nobody
//! answers trusts no certificate at all. Asked before every answer.

use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

/// The version of p11-kit's protocol that opens a connection: the client sends
/// its own, the server answers with the one it takes.
const VERSION: [u8; 1] = [0];

/// True if a server took the connection and answered. Not true for a socket
/// that is not there, that nobody listens on, whose server cannot start, or
/// that closes the connection because it holds as many as it may.
pub async fn answers(socket: &Path, limit: Duration) -> bool {
    let exchange = async {
        let mut stream = UnixStream::connect(socket).await?;
        stream.write_all(&VERSION).await?;
        stream.read_exact(&mut [0u8; 1]).await
    };
    tokio::time::timeout(limit, exchange)
        .await
        .is_ok_and(|result| result.is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::UnixListener;

    const LIMIT: Duration = Duration::from_millis(500);

    fn path(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "rouge-environments-{name}-{}.sock",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        path
    }

    fn run<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    #[test]
    fn only_a_server_that_answers_counts() {
        run(async {
            let socket = path("answers");
            assert!(!answers(&socket, LIMIT).await, "no socket");

            let listener = UnixListener::bind(&socket).unwrap();
            assert!(
                !answers(&socket, LIMIT).await,
                "nobody takes the connection"
            );

            let server = tokio::spawn(async move {
                // The one that waited above and one closed without a word, then one
                // answered: the same question, asked again.
                drop(listener.accept().await.unwrap());
                drop(listener.accept().await.unwrap());
                let (mut stream, _) = listener.accept().await.unwrap();
                stream.read_exact(&mut [0u8; 1]).await.unwrap();
                stream.write_all(&VERSION).await.unwrap();
                listener
            });
            assert!(
                answers(&socket, Duration::from_secs(5)).await,
                "answered after it was closed"
            );
            let listener = server.await.unwrap();

            let server = tokio::spawn(async move {
                loop {
                    drop(listener.accept().await.unwrap());
                }
            });
            assert!(!answers(&socket, LIMIT).await, "closed every time");
            server.abort();
            let _ = server.await;
            assert!(!answers(&socket, LIMIT).await, "a socket nobody listens on");
            let _ = std::fs::remove_file(&socket);
        });
    }
}
