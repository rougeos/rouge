//! Messages on a Unix socket: JSON with a zero byte at its end, as our services speak (Varlink).
//! Whoever calls these sets the time they may take.
use std::io::{Error, ErrorKind, Result};

use tokio::net::UnixStream;

/// One message, without its end. What comes after it is not looked at.
pub async fn read(stream: &UnixStream, longest: usize) -> Result<Vec<u8>> {
    let (mut message, mut piece) = (Vec::new(), [0; 4096]);
    loop {
        stream.readable().await?;
        let read = match stream.try_read(&mut piece) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(read) => piece.get(..read).unwrap_or_default(),
            Err(error) if error.kind() == ErrorKind::WouldBlock => continue,
            Err(error) => return Err(error),
        };
        let mut parts = read.split(|byte| *byte == 0);
        message.extend_from_slice(parts.next().unwrap_or_default());
        if message.len() > longest {
            return Err(Error::new(ErrorKind::InvalidData, "too long"));
        }
        if parts.next().is_some() {
            return Ok(message);
        }
    }
}

pub async fn write(stream: &UnixStream, message: &[u8]) -> Result<()> {
    let message = [message, &[0]].concat();
    let mut rest = message.as_slice();
    while !rest.is_empty() {
        stream.writable().await?;
        match stream.try_write(rest) {
            Ok(written) => rest = rest.get(written..).unwrap_or_default(),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// Returns when whoever is at the other end has gone, or says more than it was asked for.
pub async fn is_over(stream: &UnixStream) {
    loop {
        if stream.readable().await.is_err() {
            return;
        }
        match stream.try_read(&mut [0]) {
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            _ => return,
        }
    }
}
