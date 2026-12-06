//! Bounded Unix-domain-socket framing and Linux peer-credential primitives.
//!
//! This module deliberately contains no compositor event-loop integration. Callers must
//! drive non-blocking accepts/reads/writes from the compositor's asynchronous event loop.

use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
};

pub const MAX_IPC_FRAME_BYTES: usize = 1_048_576;
pub const IPC_HEADER_BYTES: usize = 4;

pub const MAX_IPC_QUEUED_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_IPC_DISPATCH_BYTES: usize = 256 * 1024;

/// Non-blocking per-peer transport state. Protocol decoding/dispatch remains above this layer.
pub struct IpcConnection {
    stream: UnixStream,
    peer: PeerCredentials,
    decoder: FrameDecoder,
    protocol: IpcProtocolSession,
    outgoing: VecDeque<(Vec<u8>, usize)>,
    queued_bytes: usize,
}

impl IpcConnection {
    pub fn new_authorized(stream: UnixStream, expected_peer: PeerCredentials) -> io::Result<Self> {
        let peer = verify_peer_identity(&stream, expected_peer)?;
        stream.set_nonblocking(true)?;
        Ok(Self {
            stream,
            peer,
            decoder: FrameDecoder::new(),
            protocol: IpcProtocolSession::default(),
            outgoing: VecDeque::new(),
            queued_bytes: 0,
        })
    }

    pub fn peer_credentials(&self) -> PeerCredentials {
        self.peer
    }

    pub fn queued_bytes(&self) -> usize {
        self.queued_bytes
    }

    pub fn queue_payload(&mut self, payload: &[u8]) -> io::Result<()> {
        let frame = encode_frame(payload)?;
        if self.queued_bytes.saturating_add(frame.len()) > MAX_IPC_QUEUED_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "IPC peer output queue is full",
            ));
        }
        self.queued_bytes += frame.len();
        self.outgoing.push_back((frame, 0));
        Ok(())
    }

    /// Read and protocol-gate frames. Handshake responses are queued internally; only
    /// negotiated application payloads are returned to the caller for dispatch.
    pub fn read_ready(&mut self) -> io::Result<Vec<Vec<u8>>> {
        let mut frames = Vec::new();
        let mut consumed = 0usize;
        let mut buffer = [0u8; 16 * 1024];

        while consumed < MAX_IPC_DISPATCH_BYTES {
            let limit = buffer.len().min(MAX_IPC_DISPATCH_BYTES - consumed);
            match self.stream.read(&mut buffer[..limit]) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "IPC peer closed the connection",
                    ));
                }
                Ok(read) => {
                    consumed += read;
                    let decoded = self.decoder.push(&buffer[..read])?;
                    for payload in decoded {
                        match self.protocol.receive(&payload)? {
                            IpcSessionOutput::Send(response) => self.queue_payload(&response)?,
                            IpcSessionOutput::Dispatch(application) => frames.push(application),
                        }
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }

        Ok(frames)
    }

    /// Write at most one dispatch budget; returns true when the queue is fully drained.
    pub fn flush_ready(&mut self) -> io::Result<bool> {
        let mut written = 0usize;
        while written < MAX_IPC_DISPATCH_BYTES {
            let Some((frame, offset)) = self.outgoing.front_mut() else {
                return Ok(true);
            };
            let remaining_budget = MAX_IPC_DISPATCH_BYTES - written;
            let end = frame.len().min(*offset + remaining_budget);
            match self.stream.write(&frame[*offset..end]) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "IPC peer accepted zero bytes",
                    ));
                }
                Ok(count) => {
                    *offset += count;
                    written += count;
                    self.queued_bytes -= count;
                    if *offset == frame.len() {
                        self.outgoing.pop_front();
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(false),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        Ok(self.outgoing.is_empty())
    }
}

pub const IPC_PROTOCOL_VERSION: u32 = 1;

/// Version range advertised by a peer before normal protocol envelopes are exchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolVersionRange {
    pub minimum: u32,
    pub maximum: u32,
}

impl ProtocolVersionRange {
    pub fn validate(self) -> io::Result<Self> {
        if self.minimum == 0 || self.maximum < self.minimum {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid IPC protocol version range",
            ));
        }
        Ok(self)
    }
}

/// Select the highest version in the intersection of two validated ranges.
pub fn negotiate_protocol_version(
    local: ProtocolVersionRange,
    peer: ProtocolVersionRange,
) -> io::Result<u32> {
    let local = local.validate()?;
    let peer = peer.validate()?;
    let minimum = local.minimum.max(peer.minimum);
    let maximum = local.maximum.min(peer.maximum);
    if minimum > maximum {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "no mutually supported IPC protocol version",
        ));
    }
    Ok(maximum)
}

/// Server-side protocol gate. No application payload may be dispatched until a
/// mutually supported version has been selected from the initial hello message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandshakeState {
    AwaitingHello,
    Established { version: u32 },
    Rejected,
}

impl Default for HandshakeState {
    fn default() -> Self {
        Self::AwaitingHello
    }
}

impl HandshakeState {
    /// Consume the client's advertised range exactly once.
    pub fn accept_hello(&mut self, peer: ProtocolVersionRange) -> io::Result<u32> {
        if *self != Self::AwaitingHello {
            *self = Self::Rejected;
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "IPC hello is only valid as the first protocol message",
            ));
        }
        match negotiate_protocol_version(
            ProtocolVersionRange {
                minimum: IPC_PROTOCOL_VERSION,
                maximum: IPC_PROTOCOL_VERSION,
            },
            peer,
        ) {
            Ok(version) => {
                *self = Self::Established { version };
                Ok(version)
            }
            Err(error) => {
                *self = Self::Rejected;
                Err(error)
            }
        }
    }

    /// Enforce the gate before dispatching a normal protocol envelope.
    pub fn require_established(&self, version: u32) -> io::Result<()> {
        match self {
            Self::Established { version: selected } if *selected == version => Ok(()),
            Self::Established { .. } => Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "IPC envelope version differs from negotiated version",
            )),
            Self::AwaitingHello => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "IPC application traffic arrived before protocol negotiation",
            )),
            Self::Rejected => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "IPC protocol handshake has been rejected",
            )),
        }
    }

    pub fn selected_version(&self) -> Option<u32> {
        match self {
            Self::Established { version } => Some(*version),
            Self::AwaitingHello | Self::Rejected => None,
        }
    }
}

/// A validated message at the protocol boundary. Application payloads remain opaque here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcWireMessage {
    Hello {
        minimum_version: u32,
        maximum_version: u32,
        nonce: String,
    },
    Welcome {
        selected_version: u32,
        nonce: String,
    },
    Application {
        protocol_version: u32,
        payload: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcSessionOutput {
    Send(Vec<u8>),
    Dispatch(Vec<u8>),
}

/// Per-connection wire handshake and protocol-version gate.
#[derive(Debug, Default)]
pub struct IpcProtocolSession {
    handshake: HandshakeState,
}

impl IpcProtocolSession {
    pub fn selected_version(&self) -> Option<u32> {
        self.handshake.selected_version()
    }

    pub fn receive(&mut self, payload: &[u8]) -> io::Result<IpcSessionOutput> {
        match decode_wire_message(payload)? {
            IpcWireMessage::Hello {
                minimum_version,
                maximum_version,
                nonce,
            } => {
                let selected = self.handshake.accept_hello(ProtocolVersionRange {
                    minimum: minimum_version,
                    maximum: maximum_version,
                })?;
                let welcome = format!(
                    "{{\"kind\":\"welcome\",\"selectedVersion\":{selected},\"nonce\":\"{}\"}}",
                    escape_json_string(&nonce)
                );
                Ok(IpcSessionOutput::Send(welcome.into_bytes()))
            }
            IpcWireMessage::Welcome { .. } => {
                Err(invalid_json("server-side IPC session received welcome"))
            }
            IpcWireMessage::Application {
                protocol_version,
                payload,
            } => {
                self.handshake.require_established(protocol_version)?;
                Ok(IpcSessionOutput::Dispatch(payload))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum JsonFieldValue {
    String(String),
    Number(u32),
    Other,
}

/// Parse the top-level protocol fields, reject duplicate keys and bound JSON nesting.
/// Application bodies remain opaque and are validated by their owning contract.
pub fn decode_wire_message(payload: &[u8]) -> io::Result<IpcWireMessage> {
    if payload.is_empty() || payload.len() > MAX_IPC_FRAME_BYTES {
        return Err(invalid_json("IPC JSON payload is outside bounds"));
    }
    let mut parser = JsonObjectParser {
        bytes: payload,
        offset: 0,
    };
    let fields = parser.parse_object()?;
    parser.skip_whitespace();
    if parser.offset != payload.len() {
        return Err(invalid_json("trailing bytes after IPC JSON object"));
    }
    let kind = match fields.get("kind") {
        Some(JsonFieldValue::String(value)) => value.as_str(),
        _ => return Err(invalid_json("IPC message kind must be a string")),
    };
    match kind {
        "hello" => {
            require_exact_keys(
                &fields,
                &["kind", "minimumVersion", "maximumVersion", "nonce"],
            )?;
            let minimum_version = number_field(&fields, "minimumVersion")?;
            let maximum_version = number_field(&fields, "maximumVersion")?;
            let nonce = string_field(&fields, "nonce")?;
            if minimum_version == 0
                || maximum_version < minimum_version
                || !(16..=128).contains(&nonce.len())
                || !nonce
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                return Err(invalid_json("invalid IPC hello version range or nonce"));
            }
            Ok(IpcWireMessage::Hello {
                minimum_version,
                maximum_version,
                nonce,
            })
        }
        "welcome" => {
            require_exact_keys(&fields, &["kind", "selectedVersion", "nonce"])?;
            let selected_version = number_field(&fields, "selectedVersion")?;
            let nonce = string_field(&fields, "nonce")?;
            if selected_version == 0 || !(16..=128).contains(&nonce.len()) {
                return Err(invalid_json("invalid IPC welcome version or nonce"));
            }
            Ok(IpcWireMessage::Welcome {
                selected_version,
                nonce,
            })
        }
        _ => Ok(IpcWireMessage::Application {
            protocol_version: number_field(&fields, "protocolVersion")?,
            payload: payload.to_vec(),
        }),
    }
}

fn invalid_json(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn require_exact_keys(
    fields: &std::collections::BTreeMap<String, JsonFieldValue>,
    expected: &[&str],
) -> io::Result<()> {
    if fields.len() != expected.len() || expected.iter().any(|key| !fields.contains_key(*key)) {
        return Err(invalid_json(
            "IPC handshake contains missing or unexpected fields",
        ));
    }
    Ok(())
}

fn number_field(
    fields: &std::collections::BTreeMap<String, JsonFieldValue>,
    key: &str,
) -> io::Result<u32> {
    match fields.get(key) {
        Some(JsonFieldValue::Number(value)) => Ok(*value),
        _ => Err(invalid_json(
            "IPC version field must be an unsigned 32-bit integer",
        )),
    }
}

fn string_field(
    fields: &std::collections::BTreeMap<String, JsonFieldValue>,
    key: &str,
) -> io::Result<String> {
    match fields.get(key) {
        Some(JsonFieldValue::String(value)) => Ok(value.clone()),
        _ => Err(invalid_json("IPC string field is missing or invalid")),
    }
}

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            character if character.is_control() => {
                escaped.push_str(&format!("\\u{:04x}", character as u32))
            }
            character => escaped.push(character),
        }
    }
    escaped
}

struct JsonObjectParser<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl JsonObjectParser<'_> {
    fn skip_whitespace(&mut self) {
        while self
            .bytes
            .get(self.offset)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.offset += 1;
        }
    }

    fn parse_object(&mut self) -> io::Result<std::collections::BTreeMap<String, JsonFieldValue>> {
        self.expect(b'{')?;
        let mut fields = std::collections::BTreeMap::new();
        self.skip_whitespace();
        if self.consume(b'}') {
            return Ok(fields);
        }
        loop {
            self.skip_whitespace();
            let key = self.parse_string()?;
            self.skip_whitespace();
            self.expect(b':')?;
            self.skip_whitespace();
            let value = self.parse_value(1)?;
            if fields.insert(key, value).is_some() {
                return Err(invalid_json("duplicate IPC JSON object key"));
            }
            self.skip_whitespace();
            if self.consume(b'}') {
                break;
            }
            self.expect(b',')?;
        }
        Ok(fields)
    }

    fn parse_value(&mut self, depth: usize) -> io::Result<JsonFieldValue> {
        if depth > 32 {
            return Err(invalid_json("IPC JSON nesting exceeds limit"));
        }
        match self.bytes.get(self.offset).copied() {
            Some(b'"') => self.parse_string().map(JsonFieldValue::String),
            Some(b'{') => {
                self.parse_nested_object(depth + 1)?;
                Ok(JsonFieldValue::Other)
            }
            Some(b'[') => {
                self.parse_array(depth + 1)?;
                Ok(JsonFieldValue::Other)
            }
            Some(b't') => {
                self.expect_literal(b"true")?;
                Ok(JsonFieldValue::Other)
            }
            Some(b'f') => {
                self.expect_literal(b"false")?;
                Ok(JsonFieldValue::Other)
            }
            Some(b'n') => {
                self.expect_literal(b"null")?;
                Ok(JsonFieldValue::Other)
            }
            Some(b'-' | b'0'..=b'9') => {
                let token = self.parse_number()?;
                if !token.starts_with('-')
                    && !token.contains('.')
                    && !token.contains('e')
                    && !token.contains('E')
                {
                    if let Ok(value) = token.parse::<u32>() {
                        return Ok(JsonFieldValue::Number(value));
                    }
                }
                Ok(JsonFieldValue::Other)
            }
            _ => Err(invalid_json("invalid IPC JSON value")),
        }
    }

    fn parse_nested_object(&mut self, depth: usize) -> io::Result<()> {
        if depth > 32 {
            return Err(invalid_json("IPC JSON nesting exceeds limit"));
        }
        self.expect(b'{')?;
        let mut keys = std::collections::BTreeSet::new();
        self.skip_whitespace();
        if self.consume(b'}') {
            return Ok(());
        }
        loop {
            self.skip_whitespace();
            let key = self.parse_string()?;
            if !keys.insert(key) {
                return Err(invalid_json("duplicate nested IPC JSON object key"));
            }
            self.skip_whitespace();
            self.expect(b':')?;
            self.skip_whitespace();
            self.parse_value(depth + 1)?;
            self.skip_whitespace();
            if self.consume(b'}') {
                break;
            }
            self.expect(b',')?;
        }
        Ok(())
    }

    fn parse_array(&mut self, depth: usize) -> io::Result<()> {
        if depth > 32 {
            return Err(invalid_json("IPC JSON nesting exceeds limit"));
        }
        self.expect(b'[')?;
        self.skip_whitespace();
        if self.consume(b']') {
            return Ok(());
        }
        loop {
            self.skip_whitespace();
            self.parse_value(depth + 1)?;
            self.skip_whitespace();
            if self.consume(b']') {
                break;
            }
            self.expect(b',')?;
        }
        Ok(())
    }

    fn parse_number(&mut self) -> io::Result<String> {
        let start = self.offset;
        self.consume(b'-');
        match self.bytes.get(self.offset).copied() {
            Some(b'0') => {
                self.offset += 1;
                if self.bytes.get(self.offset).is_some_and(u8::is_ascii_digit) {
                    return Err(invalid_json("leading zero in IPC JSON number"));
                }
            }
            Some(b'1'..=b'9') => {
                self.offset += 1;
                while self.bytes.get(self.offset).is_some_and(u8::is_ascii_digit) {
                    self.offset += 1;
                }
            }
            _ => return Err(invalid_json("invalid IPC JSON number")),
        }
        if self.consume(b'.') {
            let fraction_start = self.offset;
            while self.bytes.get(self.offset).is_some_and(u8::is_ascii_digit) {
                self.offset += 1;
            }
            if self.offset == fraction_start {
                return Err(invalid_json("invalid IPC JSON fraction"));
            }
        }
        if self
            .bytes
            .get(self.offset)
            .is_some_and(|b| matches!(*b, b'e' | b'E'))
        {
            self.offset += 1;
            if self
                .bytes
                .get(self.offset)
                .is_some_and(|b| matches!(*b, b'+' | b'-'))
            {
                self.offset += 1;
            }
            let exponent_start = self.offset;
            while self.bytes.get(self.offset).is_some_and(u8::is_ascii_digit) {
                self.offset += 1;
            }
            if self.offset == exponent_start {
                return Err(invalid_json("invalid IPC JSON exponent"));
            }
        }
        Ok(std::str::from_utf8(&self.bytes[start..self.offset])
            .map_err(|_| invalid_json("invalid IPC JSON number"))?
            .to_owned())
    }

    fn parse_string(&mut self) -> io::Result<String> {
        self.expect(b'"')?;
        let mut output = String::new();
        loop {
            let byte = *self
                .bytes
                .get(self.offset)
                .ok_or_else(|| invalid_json("unterminated IPC JSON string"))?;
            match byte {
                b'"' => {
                    self.offset += 1;
                    return Ok(output);
                }
                b'\\' => {
                    self.offset += 1;
                    let escaped = *self
                        .bytes
                        .get(self.offset)
                        .ok_or_else(|| invalid_json("truncated IPC JSON escape"))?;
                    self.offset += 1;
                    match escaped {
                        b'"' => output.push('"'),
                        b'\\' => output.push('\\'),
                        b'/' => output.push('/'),
                        b'b' => output.push('\u{0008}'),
                        b'f' => output.push('\u{000c}'),
                        b'n' => output.push('\n'),
                        b'r' => output.push('\r'),
                        b't' => output.push('\t'),
                        b'u' => {
                            let first = self.parse_hex_quad()?;
                            let scalar = if (0xd800..=0xdbff).contains(&first) {
                                if self.bytes.get(self.offset..self.offset + 2)
                                    != Some(b"\\u".as_slice())
                                {
                                    return Err(invalid_json(
                                        "unpaired high surrogate in IPC JSON string",
                                    ));
                                }
                                self.offset += 2;
                                let second = self.parse_hex_quad()?;
                                if !(0xdc00..=0xdfff).contains(&second) {
                                    return Err(invalid_json(
                                        "invalid low surrogate in IPC JSON string",
                                    ));
                                }
                                0x10000
                                    + (((first - 0xd800) as u32) << 10)
                                    + (second - 0xdc00) as u32
                            } else if (0xdc00..=0xdfff).contains(&first) {
                                return Err(invalid_json(
                                    "unpaired low surrogate in IPC JSON string",
                                ));
                            } else {
                                first as u32
                            };
                            output.push(
                                char::from_u32(scalar)
                                    .ok_or_else(|| invalid_json("invalid unicode scalar"))?,
                            );
                        }
                        _ => return Err(invalid_json("invalid IPC JSON escape")),
                    }
                }
                0x00..=0x1f => return Err(invalid_json("control byte in IPC JSON string")),
                0x20..=0x7f => {
                    output.push(byte as char);
                    self.offset += 1;
                }
                _ => {
                    let remaining = std::str::from_utf8(&self.bytes[self.offset..])
                        .map_err(|_| invalid_json("IPC JSON string is not UTF-8"))?;
                    let character = remaining
                        .chars()
                        .next()
                        .ok_or_else(|| invalid_json("invalid IPC JSON string"))?;
                    output.push(character);
                    self.offset += character.len_utf8();
                }
            }
        }
    }

    fn parse_hex_quad(&mut self) -> io::Result<u16> {
        let end = self
            .offset
            .checked_add(4)
            .ok_or_else(|| invalid_json("invalid unicode escape"))?;
        let digits = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| invalid_json("truncated unicode escape"))?;
        let text =
            std::str::from_utf8(digits).map_err(|_| invalid_json("invalid unicode escape"))?;
        let value =
            u16::from_str_radix(text, 16).map_err(|_| invalid_json("invalid unicode escape"))?;
        self.offset = end;
        Ok(value)
    }

    fn expect_literal(&mut self, literal: &[u8]) -> io::Result<()> {
        if self.bytes.get(self.offset..self.offset + literal.len()) == Some(literal) {
            self.offset += literal.len();
            Ok(())
        } else {
            Err(invalid_json("invalid IPC JSON literal"))
        }
    }

    fn expect(&mut self, expected: u8) -> io::Result<()> {
        if self.bytes.get(self.offset) == Some(&expected) {
            self.offset += 1;
            Ok(())
        } else {
            Err(invalid_json("unexpected IPC JSON token"))
        }
    }

    fn consume(&mut self, expected: u8) -> bool {
        if self.bytes.get(self.offset) == Some(&expected) {
            self.offset += 1;
            true
        } else {
            false
        }
    }
}

fn effective_uid() -> u32 {
    // SAFETY: geteuid has no pointer arguments or memory preconditions.
    unsafe { libc::geteuid() }
}

pub fn encode_frame(payload: &[u8]) -> io::Result<Vec<u8>> {
    if payload.is_empty() || payload.len() > MAX_IPC_FRAME_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "IPC payload length is outside the supported bound",
        ));
    }

    let length = u32::try_from(payload.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "IPC payload is too large"))?;
    let mut frame = Vec::with_capacity(IPC_HEADER_BYTES + payload.len());
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}

/// Incremental decoder. Retained memory is bounded to one maximum-sized frame.
#[derive(Debug, Default)]
pub struct FrameDecoder {
    buffer: Vec<u8>,
    expected_length: Option<usize>,
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) -> io::Result<Vec<Vec<u8>>> {
        let mut frames = Vec::new();
        let mut offset = 0;

        while offset < bytes.len() {
            let target_length = match self.expected_length {
                Some(length) => IPC_HEADER_BYTES + length,
                None => IPC_HEADER_BYTES,
            };
            let remaining = target_length.saturating_sub(self.buffer.len());
            let take = remaining.min(bytes.len() - offset);
            self.buffer.extend_from_slice(&bytes[offset..offset + take]);
            offset += take;

            if self.expected_length.is_none() && self.buffer.len() == IPC_HEADER_BYTES {
                let length = u32::from_be_bytes([
                    self.buffer[0],
                    self.buffer[1],
                    self.buffer[2],
                    self.buffer[3],
                ]) as usize;
                if length == 0 || length > MAX_IPC_FRAME_BYTES {
                    self.reset();
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("invalid IPC frame length: {length}"),
                    ));
                }
                self.expected_length = Some(length);
            }

            if let Some(length) = self.expected_length {
                if self.buffer.len() == IPC_HEADER_BYTES + length {
                    frames.push(self.buffer[IPC_HEADER_BYTES..].to_vec());
                    self.reset();
                }
            }
        }

        Ok(frames)
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.expected_length = None;
    }

    pub fn buffered_bytes(&self) -> usize {
        self.buffer.len()
    }
}

/// Bind a private socket without deleting or replacing an existing filesystem entry.
pub fn bind_private_socket(path: &Path) -> io::Result<UnixListener> {
    use std::os::unix::fs::MetadataExt;
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "IPC socket path must have a parent directory",
        )
    })?;
    let parent_metadata = std::fs::symlink_metadata(parent)?;
    if !parent_metadata.is_dir()
        || parent_metadata.uid() != effective_uid()
        || parent_metadata.mode() & 0o077 != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "IPC socket parent must be a private directory owned by the compositor uid",
        ));
    }

    if path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            "refusing to replace an existing IPC socket path",
        ));
    }

    let listener = UnixListener::bind(path)?;
    use std::os::unix::fs::PermissionsExt;
    if let Err(error) = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)) {
        drop(listener);
        let _ = std::fs::remove_file(path);
        return Err(error);
    }
    listener.set_nonblocking(true)?;
    Ok(listener)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerCredentials {
    pub pid: u32,
    pub uid: u32,
    pub gid: u32,
}

/// Read credentials supplied by the kernel for the connected Unix-domain peer.
#[cfg(target_os = "linux")]
pub fn peer_credentials(stream: &UnixStream) -> io::Result<PeerCredentials> {
    use std::mem::{size_of, zeroed};
    use std::os::fd::AsRawFd;

    let mut credentials: libc::ucred = unsafe { zeroed() };
    let mut length = size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: credentials points to writable storage of the exact ucred size, length is
    // initialised to that size, and the descriptor is borrowed from a live UnixStream.
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&mut credentials as *mut libc::ucred).cast(),
            &mut length,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    if length as usize != size_of::<libc::ucred>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "kernel returned an unexpected peer-credential size",
        ));
    }

    Ok(PeerCredentials {
        pid: u32::try_from(credentials.pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid peer pid"))?,
        uid: credentials.uid,
        gid: credentials.gid,
    })
}

#[cfg(not(target_os = "linux"))]
pub fn peer_credentials(_stream: &UnixStream) -> io::Result<PeerCredentials> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "SO_PEERCRED is currently implemented only on Linux",
    ))
}

pub fn verify_peer_uid(stream: &UnixStream, expected_uid: u32) -> io::Result<PeerCredentials> {
    let credentials = peer_credentials(stream)?;
    if credentials.uid != expected_uid {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "IPC peer uid is not authorised",
        ));
    }
    Ok(credentials)
}

/// Verify the complete process identity captured by a trusted supervisor.
pub fn verify_peer_identity(
    stream: &UnixStream,
    expected: PeerCredentials,
) -> io::Result<PeerCredentials> {
    let actual = peer_credentials(stream)?;
    if actual != expected {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "IPC peer process identity does not match the supervised peer",
        ));
    }
    Ok(actual)
}

pub fn accept_authorized(
    listener: &UnixListener,
    expected: PeerCredentials,
) -> io::Result<UnixStream> {
    let (stream, _) = listener.accept()?;
    verify_peer_identity(&stream, expected)?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::unix::fs::PermissionsExt,
        os::unix::net::UnixStream,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn rust_handshake_decoder_matches_shared_jsonl_fixtures() {
        let fixtures =
            include_str!("../../../packages/contracts/test/fixtures/ipc-handshake-v1.jsonl");
        let messages = fixtures
            .lines()
            .map(|line| decode_wire_message(line.as_bytes()).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(messages.len(), 2);
        assert_eq!(
            messages[0],
            IpcWireMessage::Hello {
                minimum_version: 1,
                maximum_version: 1,
                nonce: "00112233445566778899aabbccddeeff".to_owned(),
            }
        );
        assert_eq!(
            messages[1],
            IpcWireMessage::Welcome {
                selected_version: 1,
                nonce: "00112233445566778899aabbccddeeff".to_owned(),
            }
        );
    }

    #[test]
    fn wire_session_gates_application_messages_until_hello() {
        let mut session = IpcProtocolSession::default();
        let application = br#"{"kind":"command","protocolVersion":1,"messageId":"m1","correlationId":"c1","sequence":0,"command":"noop","payload":{"nested":[1,true]}}"#;
        assert_eq!(
            session.receive(application).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );

        let hello = br#"{"kind":"hello","minimumVersion":1,"maximumVersion":1,"nonce":"00112233445566778899aabbccddeeff"}"#;
        let welcome = session.receive(hello).unwrap();
        let IpcSessionOutput::Send(welcome) = welcome else {
            panic!("expected welcome response");
        };
        assert_eq!(
            String::from_utf8(welcome).unwrap(),
            r#"{"kind":"welcome","selectedVersion":1,"nonce":"00112233445566778899aabbccddeeff"}"#
        );
        assert_eq!(session.selected_version(), Some(IPC_PROTOCOL_VERSION));

        let dispatched = session.receive(application).unwrap();
        let IpcSessionOutput::Dispatch(payload) = dispatched else {
            panic!("expected application dispatch");
        };
        assert_eq!(payload, application);
    }

    #[test]
    fn wire_session_rejects_duplicate_hello_and_malformed_control_messages() {
        let hello = br#"{"kind":"hello","minimumVersion":1,"maximumVersion":1,"nonce":"00112233445566778899aabbccddeeff"}"#;
        let mut session = IpcProtocolSession::default();
        assert!(matches!(
            session.receive(hello).unwrap(),
            IpcSessionOutput::Send(_)
        ));
        assert_eq!(
            session.receive(hello).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );

        let duplicate_key = br#"{"kind":"hello","kind":"hello","minimumVersion":1,"maximumVersion":1,"nonce":"00112233445566778899aabbccddeeff"}"#;
        assert_eq!(
            decode_wire_message(duplicate_key).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let extra_key = br#"{"kind":"hello","minimumVersion":1,"maximumVersion":1,"nonce":"00112233445566778899aabbccddeeff","unexpected":true}"#;
        assert_eq!(
            decode_wire_message(extra_key).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let short_nonce =
            br#"{"kind":"hello","minimumVersion":1,"maximumVersion":1,"nonce":"short"}"#;
        assert_eq!(
            decode_wire_message(short_nonce).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn negotiates_highest_common_protocol_version() {
        let local = ProtocolVersionRange {
            minimum: 1,
            maximum: 3,
        };
        let peer = ProtocolVersionRange {
            minimum: 2,
            maximum: 4,
        };
        assert_eq!(negotiate_protocol_version(local, peer).unwrap(), 3);
    }

    #[test]
    fn rejects_invalid_or_disjoint_protocol_version_ranges() {
        let invalid = ProtocolVersionRange {
            minimum: 0,
            maximum: 1,
        };
        let valid = ProtocolVersionRange {
            minimum: 1,
            maximum: 1,
        };
        assert_eq!(
            negotiate_protocol_version(invalid, valid)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        let disjoint = ProtocolVersionRange {
            minimum: 2,
            maximum: 3,
        };
        assert_eq!(
            negotiate_protocol_version(valid, disjoint)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Unsupported
        );
    }

    #[test]
    fn handshake_gate_requires_first_message_and_negotiated_version() {
        let mut state = HandshakeState::default();
        assert_eq!(
            state
                .require_established(IPC_PROTOCOL_VERSION)
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        let selected = state
            .accept_hello(ProtocolVersionRange {
                minimum: 1,
                maximum: 3,
            })
            .unwrap();
        assert_eq!(selected, IPC_PROTOCOL_VERSION);
        assert_eq!(state.selected_version(), Some(IPC_PROTOCOL_VERSION));
        state.require_established(IPC_PROTOCOL_VERSION).unwrap();
        assert_eq!(
            state
                .require_established(IPC_PROTOCOL_VERSION + 1)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Unsupported
        );
        assert_eq!(
            state
                .accept_hello(ProtocolVersionRange {
                    minimum: 1,
                    maximum: 1,
                })
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(state, HandshakeState::Rejected);
    }

    #[test]
    fn handshake_gate_rejects_disjoint_protocol_ranges() {
        let mut state = HandshakeState::default();
        assert_eq!(
            state
                .accept_hello(ProtocolVersionRange {
                    minimum: 2,
                    maximum: 4,
                })
                .unwrap_err()
                .kind(),
            io::ErrorKind::Unsupported
        );
        assert_eq!(state, HandshakeState::Rejected);
    }

    #[test]
    fn nonblocking_connection_reads_and_flushes_framed_payloads() {
        let (server, mut client) = UnixStream::pair().unwrap();
        let expected_peer = peer_credentials(&server).unwrap();
        let mut connection = IpcConnection::new_authorized(server, expected_peer).unwrap();

        let hello = br#"{"kind":"hello","minimumVersion":1,"maximumVersion":1,"nonce":"00112233445566778899aabbccddeeff"}"#;
        client.write_all(&encode_frame(hello).unwrap()).unwrap();
        assert!(connection.read_ready().unwrap().is_empty());
        assert!(connection.flush_ready().unwrap());
        let mut welcome_header = [0u8; IPC_HEADER_BYTES];
        client.read_exact(&mut welcome_header).unwrap();
        let welcome_length = u32::from_be_bytes(welcome_header) as usize;
        let mut welcome_payload = vec![0u8; welcome_length];
        client.read_exact(&mut welcome_payload).unwrap();
        assert_eq!(
            decode_wire_message(&welcome_payload).unwrap(),
            IpcWireMessage::Welcome {
                selected_version: IPC_PROTOCOL_VERSION,
                nonce: "00112233445566778899aabbccddeeff".to_owned(),
            }
        );

        let application = br#"{"kind":"command","protocolVersion":1,"messageId":"m1","correlationId":"c1","sequence":0,"command":"noop","payload":{}}"#;
        client
            .write_all(&encode_frame(application).unwrap())
            .unwrap();
        assert_eq!(connection.read_ready().unwrap(), vec![application.to_vec()]);

        connection.queue_payload(b"from-server").unwrap();
        assert!(connection.queued_bytes() > 0);
        assert!(connection.flush_ready().unwrap());
        assert_eq!(connection.queued_bytes(), 0);

        let mut header = [0u8; IPC_HEADER_BYTES];
        client.read_exact(&mut header).unwrap();
        let length = u32::from_be_bytes(header) as usize;
        let mut payload = vec![0u8; length];
        client.read_exact(&mut payload).unwrap();
        assert_eq!(payload, b"from-server");
    }

    #[test]
    fn nonblocking_connection_enforces_output_queue_bound() {
        let (server, _client) = UnixStream::pair().unwrap();
        let expected_peer = peer_credentials(&server).unwrap();
        let mut connection = IpcConnection::new_authorized(server, expected_peer).unwrap();
        let payload = vec![0u8; MAX_IPC_FRAME_BYTES];
        connection.queue_payload(&payload).unwrap();
        connection.queue_payload(&payload).unwrap();
        connection.queue_payload(&payload).unwrap();
        assert_eq!(
            connection.queue_payload(&payload).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert!(connection.queued_bytes() <= MAX_IPC_QUEUED_BYTES);
    }

    #[test]
    fn decodes_partial_and_coalesced_frames() {
        let first = encode_frame(b"first").unwrap();
        let second = encode_frame(b"second").unwrap();
        let mut decoder = FrameDecoder::new();

        assert!(decoder.push(&first[..2]).unwrap().is_empty());
        assert!(decoder.push(&first[2..5]).unwrap().is_empty());
        let mut remainder = first[5..].to_vec();
        remainder.extend_from_slice(&second);
        assert_eq!(
            decoder.push(&remainder).unwrap(),
            vec![b"first".to_vec(), b"second".to_vec()]
        );
        assert_eq!(decoder.buffered_bytes(), 0);
    }

    #[test]
    fn matches_shared_protocol_v1_wire_fixtures() {
        const FIXTURES: &str =
            include_str!("../../../packages/contracts/test/fixtures/ipc-v1.jsonl");
        let mut decoder = FrameDecoder::new();

        for payload in FIXTURES.lines().filter(|line| !line.is_empty()) {
            let frame = encode_frame(payload.as_bytes()).unwrap();
            let length = u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
            assert_eq!(length, payload.len());
            assert_eq!(&frame[IPC_HEADER_BYTES..], payload.as_bytes());
            assert_eq!(
                decoder.push(&frame).unwrap(),
                vec![payload.as_bytes().to_vec()]
            );
        }
    }

    #[test]
    fn rejects_zero_and_oversized_frames() {
        let mut decoder = FrameDecoder::new();
        assert_eq!(
            decoder.push(&[0, 0, 0, 0]).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );

        let oversized = (MAX_IPC_FRAME_BYTES as u32 + 1).to_be_bytes();
        assert_eq!(
            decoder.push(&oversized).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(decoder.buffered_bytes(), 0);
    }

    #[test]
    fn rejects_empty_and_oversized_payloads_on_encode() {
        assert_eq!(
            encode_frame(&[]).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        let oversized = vec![0; MAX_IPC_FRAME_BYTES + 1];
        assert_eq!(
            encode_frame(&oversized).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_kernel_peer_credentials_and_checks_uid() {
        let (stream, _peer) = UnixStream::pair().unwrap();
        let credentials = peer_credentials(&stream).unwrap();
        assert_eq!(credentials.uid, effective_uid());
        assert!(credentials.pid > 0);
        assert_eq!(
            verify_peer_uid(&stream, credentials.uid).unwrap(),
            credentials
        );
        assert_eq!(
            verify_peer_identity(&stream, credentials).unwrap(),
            credentials
        );
        let wrong_pid = PeerCredentials {
            pid: credentials.pid + 1,
            ..credentials
        };
        assert_eq!(
            verify_peer_identity(&stream, wrong_pid).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(
            verify_peer_uid(&stream, u32::MAX).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn binds_private_socket_and_refuses_existing_paths() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("orrery-ipc-{}-{unique}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).unwrap();
        let path = directory.join("compositor.sock");

        let listener = bind_private_socket(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(
            bind_private_socket(&path).unwrap_err().kind(),
            io::ErrorKind::AddrInUse
        );

        drop(listener);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&directory).unwrap();
    }
}
