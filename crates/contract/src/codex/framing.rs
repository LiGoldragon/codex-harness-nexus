//! A WebSocket frame, the one unit Codex's app-server speaks over its Unix
//! socket: after the upgrade, one JSON-RPC message to each text frame.
//!
//! Written here and not taken from a WebSocket library because the
//! connection is read by a thread of its own while other threads write to
//! it, which a library's one socket value cannot be.

use std::io::{self, Read, Write};

/// The opcode of a frame that carries text.
const TEXT: u8 = 0x1;
/// The opcode of a frame that continues the message before it.
const CONTINUATION: u8 = 0x0;
/// The opcode of a frame that ends the connection.
const CLOSE: u8 = 0x8;
/// The opcode of a ping, which a pong answers with its payload.
const PING: u8 = 0x9;
/// The opcode of a pong.
const PONG: u8 = 0xA;

/// The bit that says a frame is the last of its message.
const FINAL: u8 = 0x80;
/// The bit that says a frame's payload is masked, as every client's is.
const MASKED: u8 = 0x80;

/// What the WebSocket protocol names this one request's key as in its own
/// specification: only a nonce, which Codex's server accepts as any sixteen
/// bytes written in base64.
const UPGRADE_KEY: &str = "dGhlIHNhbXBsZSBub25jZQ==";

/// What a frame, once read, tells.
#[derive(Debug, PartialEq, Eq)]
pub enum Received {
    /// A whole message of text.
    Text(String),
    /// A ping, whose payload its pong answers with.
    Ping(Vec<u8>),
    /// A pong, which nothing waits for.
    Pong,
    /// The peer ended the connection.
    Closed,
}

/// The request that upgrades a Unix socket's connection to a WebSocket.
pub fn upgrade_request() -> String {
    format!(
        "GET / HTTP/1.1\r\nHost: codex-harness\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {UPGRADE_KEY}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    )
}

/// Reads the answer to an upgrade, up to the blank line that ends its head,
/// and says whether the peer switched protocols.
pub fn upgraded(reader: &mut impl Read) -> io::Result<bool> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if reader.read(&mut byte)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        head.push(byte[0]);
    }
    let status = head.split(|byte| *byte == b'\r').next().unwrap_or_default();
    Ok(status.split(|byte| *byte == b' ').nth(1) == Some(b"101".as_slice()))
}

/// A frame of one whole message, masked with `mask` as a client's is.
pub fn client_frame(opcode: u8, payload: &[u8], mask: [u8; 4]) -> Vec<u8> {
    frame(opcode, payload, Some(mask))
}

/// A frame of one whole message, unmasked as a server's is.
pub fn server_frame(opcode: u8, payload: &[u8]) -> Vec<u8> {
    frame(opcode, payload, None)
}

/// A text frame, for a client.
pub fn client_text(text: &str, mask: [u8; 4]) -> Vec<u8> {
    client_frame(TEXT, text.as_bytes(), mask)
}

/// A text frame, for a server.
pub fn server_text(text: &str) -> Vec<u8> {
    server_frame(TEXT, text.as_bytes())
}

/// The pong that answers a ping.
pub fn pong(payload: &[u8], mask: [u8; 4]) -> Vec<u8> {
    client_frame(PONG, payload, mask)
}

fn frame(opcode: u8, payload: &[u8], mask: Option<[u8; 4]>) -> Vec<u8> {
    let masked = if mask.is_some() { MASKED } else { 0 };
    let mut frame = vec![FINAL | opcode];
    match payload.len() {
        length if length < 126 => frame.push(masked | length as u8),
        length if length <= usize::from(u16::MAX) => {
            frame.push(masked | 126);
            frame.extend_from_slice(&(length as u16).to_be_bytes());
        }
        length => {
            frame.push(masked | 127);
            frame.extend_from_slice(&(length as u64).to_be_bytes());
        }
    }
    match mask {
        Some(mask) => {
            frame.extend_from_slice(&mask);
            frame.extend(
                payload
                    .iter()
                    .enumerate()
                    .map(|(index, byte)| byte ^ mask[index % 4]),
            );
        }
        None => frame.extend_from_slice(payload),
    }
    frame
}

/// Reads frames until one message is whole, or the peer ends the connection.
/// A message in fragments is put together; a frame of a kind this connection
/// does not use is read and dropped.
pub fn receive(reader: &mut impl Read) -> io::Result<Received> {
    let mut message: Vec<u8> = Vec::new();
    loop {
        let mut head = [0u8; 2];
        reader.read_exact(&mut head)?;
        let last = head[0] & FINAL != 0;
        let opcode = head[0] & 0x0F;
        let masked = head[1] & MASKED != 0;
        let length = match head[1] & 0x7F {
            126 => {
                let mut bytes = [0u8; 2];
                reader.read_exact(&mut bytes)?;
                u64::from(u16::from_be_bytes(bytes))
            }
            127 => {
                let mut bytes = [0u8; 8];
                reader.read_exact(&mut bytes)?;
                u64::from_be_bytes(bytes)
            }
            length => u64::from(length),
        };
        let mask = if masked {
            let mut mask = [0u8; 4];
            reader.read_exact(&mut mask)?;
            Some(mask)
        } else {
            None
        };
        let length = usize::try_from(length)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "a frame too long"))?;
        let mut payload = vec![0u8; length];
        reader.read_exact(&mut payload)?;
        if let Some(mask) = mask {
            for (index, byte) in payload.iter_mut().enumerate() {
                *byte ^= mask[index % 4];
            }
        }
        match opcode {
            CLOSE => return Ok(Received::Closed),
            PING => return Ok(Received::Ping(payload)),
            PONG => return Ok(Received::Pong),
            TEXT | CONTINUATION => {
                message.extend_from_slice(&payload);
                if last {
                    let text = String::from_utf8(message).map_err(|_| {
                        io::Error::new(io::ErrorKind::InvalidData, "a message that is not text")
                    })?;
                    return Ok(Received::Text(text));
                }
            }
            _ => {}
        }
    }
}

/// Writes the frame whole.
pub fn send(writer: &mut impl Write, frame: &[u8]) -> io::Result<()> {
    writer.write_all(frame)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_text_is_read_back_by_the_reader_of_a_server() {
        for length in [0usize, 5, 125, 126, 70_000] {
            let text = "x".repeat(length);
            let frame = client_text(&text, [1, 2, 3, 4]);
            assert_eq!(
                receive(&mut frame.as_slice()).expect("a frame"),
                Received::Text(text)
            );
        }
    }

    #[test]
    fn a_server_text_needs_no_mask() {
        let frame = server_text("{}");
        assert_eq!(frame[1] & MASKED, 0);
        assert_eq!(
            receive(&mut frame.as_slice()).expect("a frame"),
            Received::Text("{}".into())
        );
    }

    #[test]
    fn a_message_in_fragments_is_put_together_and_a_ping_is_told() {
        let mut bytes = vec![TEXT, 2, b'a', b'b'];
        bytes.extend_from_slice(&[FINAL | CONTINUATION, 1, b'c']);
        assert_eq!(
            receive(&mut bytes.as_slice()).expect("a message"),
            Received::Text("abc".into())
        );
        let ping = server_frame(PING, b"x");
        assert_eq!(
            receive(&mut ping.as_slice()).expect("a ping"),
            Received::Ping(b"x".to_vec())
        );
    }

    #[test]
    fn an_upgrade_is_told_by_its_status() {
        let mut accepted =
            b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n".as_slice();
        assert!(upgraded(&mut accepted).expect("a head"));
        let mut refused = b"HTTP/1.1 400 Bad Request\r\n\r\n".as_slice();
        assert!(!upgraded(&mut refused).expect("a head"));
    }
}
