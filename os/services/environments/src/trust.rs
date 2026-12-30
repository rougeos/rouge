//! Is the certificate socket there to be used? An app's trust module is
//! replaced by a client of that socket, so an app given a socket where nobody
//! answers trusts no certificate at all. Asked before every answer.

use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

/// The version of p11-kit's protocol that opens a connection: the client sends
/// its own, the server answers with the one it takes.
const VERSION: [u8; 1] = [0];

/// The pauses before the same question is asked again, when the connection is
/// closed without an answer: a server that is starting anew closes the ones
/// that waited for it.
const AGAIN: [Duration; 4] = [
    Duration::from_millis(250),
    Duration::from_millis(500),
    Duration::from_secs(1),
    Duration::from_secs(2),
];

/// True if a server took the connection and answered within `limit`. Not true
/// for a socket that is not there, that nobody listens on, whose server cannot
/// start, or that closes every connection because it holds as many as it may.
pub async fn answers(socket: &Path, limit: Duration) -> bool {
    let ask = async || {
        let mut stream = UnixStream::connect(socket).await?;
        stream.write_all(&VERSION).await?;
        stream.read_exact(&mut [0u8; 1]).await
    };
    let exchanges = async {
        let mut pauses = AGAIN.into_iter();
        loop {
            let Err(error) = ask().await else {
                return true;
            };
            let is_closed = matches!(
                error.kind(),
                ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset | ErrorKind::BrokenPipe
            );
            match pauses.next() {
                Some(pause) if is_closed => tokio::time::sleep(pause).await,
                _ => return false,
            }
        }
    };
    tokio::time::timeout(limit, exchanges)
        .await
        .unwrap_or(false)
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
