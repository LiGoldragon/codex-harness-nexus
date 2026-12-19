//! A WebSocket frame, the one unit Codex's app-server speaks over its Unix
//! socket: after the upgrade, one JSON-RPC message to each text frame.
//!
//! Written here and not taken from a WebSocket library because the
//! connection is read by a thread of its own while other threads write to
//! it, which a library's one socket value cannot be.

use std::io::{self, Read, Write};

/// The opcode of a frame that carries text.
pub const TEXT: u8 = 0x1;
/// The opcode of a frame that continues the message before it.
pub const CONTINUATION: u8 = 0x0;
/// The opcode of a frame that ends the connection.
pub const CLOSE: u8 = 0x8;
/// The opcode of a ping, which a pong answers with its payload.
pub const PING: u8 = 0x9;
/// The opcode of a pong.
pub const PONG: u8 = 0xA;

/// The bit of an opcode that says its frame is a control frame: a close, a
/// ping or a pong, which stands alone between the fragments of a message.
pub const CONTROL: u8 = 0x8;

/// The bit of a frame's first byte that says it is the last of its message.
pub const FINAL: u8 = 0x80;
/// The bit of a frame's second byte that says its payload is masked, as
/// every client's is and no server's.
pub const MASKED: u8 = 0x80;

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
    /// A message longer than the bound it was read within: its bytes were
    /// read and dropped, none of them kept, and this is how long the peer
    /// said it was.
    Oversized(u64),
    /// The peer ended the connection.
    Closed,
}

/// The request that upgrades a Unix socket's connection to a WebSocket, the
/// client named as it names itself to the server.
pub fn upgrade_request(client: &str) -> String {
    format!(
        "GET / HTTP/1.1\r\nHost: {client}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {UPGRADE_KEY}\r\nSec-WebSocket-Version: 13\r\n\r\n"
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

/// A frame of one whole message, masked with `mask`, as a client's is.
pub fn client_frame(opcode: u8, payload: &[u8], mask: [u8; 4]) -> Vec<u8> {
    let mut frame = vec![FINAL | opcode];
    match payload.len() {
        length if length < 126 => frame.push(MASKED | length as u8),
        length if length <= usize::from(u16::MAX) => {
            frame.push(MASKED | 126);
            frame.extend_from_slice(&(length as u16).to_be_bytes());
        }
        length => {
            frame.push(MASKED | 127);
            frame.extend_from_slice(&(length as u64).to_be_bytes());
        }
    }
    frame.extend_from_slice(&mask);
    frame.extend(
        payload
            .iter()
            .enumerate()
            .map(|(index, byte)| byte ^ mask[index % 4]),
    );
    frame
}

/// A text frame, for a client.
pub fn client_text(text: &str, mask: [u8; 4]) -> Vec<u8> {
    client_frame(TEXT, text.as_bytes(), mask)
}

/// The pong that answers a ping.
pub fn pong(payload: &[u8], mask: [u8; 4]) -> Vec<u8> {
    client_frame(PONG, payload, mask)
}

/// Reads frames until one message is whole, or the peer ends the connection.
/// A message in fragments is put together; a frame of a kind this connection
/// does not use is read and dropped. No more than `bound` bytes of a message
/// are ever held, whatever length its frames state: a message that states
/// more is read to its last fragment and dropped, `Oversized`, so a peer
/// cannot make the reader allocate what it likes.
pub fn receive(reader: &mut impl Read, bound: usize) -> io::Result<Received> {
    let mut message: Vec<u8> = Vec::new();
    // The length stated of a message being dropped, once it outgrew the
    // bound.
    let mut dropped: Option<u64> = None;
    let bound = u64::try_from(bound).unwrap_or(u64::MAX);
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
        if opcode & CONTROL != 0 {
            // A control frame stands alone, between the fragments of a
            // message or not.
            if length > bound {
                skip(reader, length)?;
                continue;
            }
            let payload = payload(reader, length, mask)?;
            match opcode {
                CLOSE => return Ok(Received::Closed),
                PING => return Ok(Received::Ping(payload)),
                PONG => return Ok(Received::Pong),
                _ => continue,
            }
        }
        let held = u64::try_from(message.len()).unwrap_or(u64::MAX);
        let whole = held.saturating_add(length);
        match dropped {
            Some(stated) => {
                skip(reader, length)?;
                dropped = Some(stated.saturating_add(length));
            }
            None if whole > bound => {
                skip(reader, length)?;
                message = Vec::new();
                dropped = Some(whole);
            }
            None => message.extend(payload(reader, length, mask)?),
        }
        match (opcode, last, dropped) {
            (TEXT | CONTINUATION, true, Some(stated)) => return Ok(Received::Oversized(stated)),
            (TEXT | CONTINUATION, true, None) => {
                let text = String::from_utf8(message).map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidData, "a message that is not text")
                })?;
                return Ok(Received::Text(text));
            }
            (TEXT | CONTINUATION, false, _) => {}
            // A data frame of a kind this connection does not use.
            _ => {
                message.truncate(usize::try_from(held).unwrap_or(0));
            }
        }
    }
}

/// The payload of a frame, `length` bytes long and within the bound, read
/// and unmasked.
fn payload(reader: &mut impl Read, length: u64, mask: Option<[u8; 4]>) -> io::Result<Vec<u8>> {
    let mut payload = Vec::new();
    reader.by_ref().take(length).read_to_end(&mut payload)?;
    if u64::try_from(payload.len()).unwrap_or(u64::MAX) < length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    if let Some(mask) = mask {
        for (index, byte) in payload.iter_mut().enumerate() {
            *byte ^= mask[index % 4];
        }
    }
    Ok(payload)
}

/// `length` bytes read and dropped, none of them kept.
fn skip(reader: &mut impl Read, length: u64) -> io::Result<()> {
    if io::copy(&mut reader.by_ref().take(length), &mut io::sink())? < length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(())
}

/// Writes the frame whole.
pub fn send(writer: &mut impl Write, frame: &[u8]) -> io::Result<()> {
    writer.write_all(frame)?;
    writer.flush()
}
