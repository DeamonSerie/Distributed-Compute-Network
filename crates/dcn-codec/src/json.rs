//! A hand-written JSON value, parser and writer.
//!
//! The Zig implementation hand-built JSON for the coordinator's admin responses
//! and used `std.json` for configuration and persistence. Both directions are
//! implemented here so the workspace needs no serialization crate.
//!
//! Floats are stored as their IEEE-754 bit pattern (`JsonValue::FloatBits`)
//! rather than as an `f64`. That keeps `Eq` and `Hash` available on
//! `JsonValue`, and keeps floats at the boundary where the Zig-compatible
//! arithmetic has already happened.

use std::fmt;

use dcn_base::bytes::ByteString;

/// Deepest nesting the parser accepts before refusing the document.
pub const MAX_JSON_DEPTH: usize = 64;

/// A JSON value.
pub enum JsonValue {
    Null,
    Boolean(bool),
    Integer(i64),
    /// An `f64` stored as its bit pattern so the type stays `Eq` and `Hash`.
    FloatBits(u64),
    Text(ByteString),
    Array(JsonArray),
    Object(JsonObject),
}

impl JsonValue {
    pub fn float(value: f64) -> JsonValue {
        JsonValue::FloatBits(value.to_bits())
    }

    pub fn text(value: &str) -> JsonValue {
        JsonValue::Text(ByteString::from_text(value))
    }

    pub fn is_null(&self) -> bool {
        matches!(self, JsonValue::Null)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Boolean(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            JsonValue::Integer(value) => Some(*value),
            _ => None,
        }
    }

    /// An integer or a float read back as an `f64`.
    pub fn as_float(&self) -> Option<f64> {
        match self {
            JsonValue::Integer(value) => Some(*value as f64),
            JsonValue::FloatBits(bits) => Some(f64::from_bits(*bits)),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&ByteString> {
        match self {
            JsonValue::Text(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&JsonArray> {
        match self {
            JsonValue::Array(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&JsonObject> {
        match self {
            JsonValue::Object(value) => Some(value),
            _ => None,
        }
    }

    /// The JSON type name, for error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            JsonValue::Null => "null",
            JsonValue::Boolean(_) => "boolean",
            JsonValue::Integer(_) => "integer",
            JsonValue::FloatBits(_) => "number",
            JsonValue::Text(_) => "string",
            JsonValue::Array(_) => "array",
            JsonValue::Object(_) => "object",
        }
    }
}

impl fmt::Debug for JsonValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", JsonWriter::compact(self))
    }
}

impl Clone for JsonValue {
    fn clone(&self) -> Self {
        match self {
            JsonValue::Null => JsonValue::Null,
            JsonValue::Boolean(value) => JsonValue::Boolean(*value),
            JsonValue::Integer(value) => JsonValue::Integer(*value),
            JsonValue::FloatBits(bits) => JsonValue::FloatBits(*bits),
            JsonValue::Text(value) => JsonValue::Text(value.clone()),
            JsonValue::Array(value) => JsonValue::Array(value.clone()),
            JsonValue::Object(value) => JsonValue::Object(value.clone()),
        }
    }
}

impl PartialEq for JsonValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (JsonValue::Null, JsonValue::Null) => true,
            (JsonValue::Boolean(left), JsonValue::Boolean(right)) => left == right,
            (JsonValue::Integer(left), JsonValue::Integer(right)) => left == right,
            (JsonValue::FloatBits(left), JsonValue::FloatBits(right)) => left == right,
            (JsonValue::Text(left), JsonValue::Text(right)) => left == right,
            (JsonValue::Array(left), JsonValue::Array(right)) => left == right,
            (JsonValue::Object(left), JsonValue::Object(right)) => left == right,
            _ => false,
        }
    }
}

impl Eq for JsonValue {}

impl std::hash::Hash for JsonValue {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            JsonValue::Null => 0u8.hash(state),
            JsonValue::Boolean(value) => {
                1u8.hash(state);
                value.hash(state);
            }
            JsonValue::Integer(value) => {
                2u8.hash(state);
                value.hash(state);
            }
            JsonValue::FloatBits(bits) => {
                3u8.hash(state);
                bits.hash(state);
            }
            JsonValue::Text(value) => {
                4u8.hash(state);
                value.hash(state);
            }
            JsonValue::Array(value) => {
                5u8.hash(state);
                value.hash(state);
            }
            JsonValue::Object(value) => {
                6u8.hash(state);
                value.hash(state);
            }
        }
    }
}

impl Default for JsonValue {
    fn default() -> Self {
        JsonValue::Null
    }
}

/// A JSON array.
pub struct JsonArray {
    pub items: Vec<JsonValue>,
}

impl JsonArray {
    pub fn empty() -> JsonArray {
        JsonArray { items: Vec::new() }
    }

    pub fn from_items(items: Vec<JsonValue>) -> JsonArray {
        JsonArray { items }
    }

    pub fn push(&mut self, value: JsonValue) {
        self.items.push(value);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&JsonValue> {
        self.items.get(index)
    }

    pub fn iter(&self) -> std::slice::Iter<'_, JsonValue> {
        self.items.iter()
    }
}

impl fmt::Debug for JsonArray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", JsonWriter::compact(&JsonValue::Array(self.clone())))
    }
}

impl Clone for JsonArray {
    fn clone(&self) -> Self {
        JsonArray {
            items: self.items.clone(),
        }
    }
}

impl PartialEq for JsonArray {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}

impl Eq for JsonArray {}

impl std::hash::Hash for JsonArray {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.items.hash(state);
    }
}

impl Default for JsonArray {
    fn default() -> Self {
        JsonArray::empty()
    }
}

/// One key/value pair of a JSON object.
pub struct JsonEntry {
    pub key: ByteString,
    pub value: JsonValue,
}

impl fmt::Debug for JsonEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JsonEntry")
            .field("key", &self.key)
            .field("value", &self.value)
            .finish()
    }
}

impl Clone for JsonEntry {
    fn clone(&self) -> Self {
        JsonEntry {
            key: self.key.clone(),
            value: self.value.clone(),
        }
    }
}

impl PartialEq for JsonEntry {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.value == other.value
    }
}

impl Eq for JsonEntry {}

impl std::hash::Hash for JsonEntry {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
        self.value.hash(state);
    }
}

impl Default for JsonEntry {
    fn default() -> Self {
        JsonEntry {
            key: ByteString::default(),
            value: JsonValue::Null,
        }
    }
}

/// A JSON object. Entry order is preserved, so re-encoding an object the way
/// the Zig code built it reproduces the same bytes.
pub struct JsonObject {
    pub entries: Vec<JsonEntry>,
}

impl JsonObject {
    pub fn empty() -> JsonObject {
        JsonObject {
            entries: Vec::new(),
        }
    }

    /// Inserts a key, replacing any existing entry with that key.
    pub fn insert(&mut self, key: &str, value: JsonValue) {
        let entry = JsonEntry {
            key: ByteString::from_text(key),
            value,
        };
        for existing in self.entries.iter_mut() {
            if existing.key == entry.key {
                existing.value = entry.value;
                return;
            }
        }
        self.entries.push(entry);
    }

    pub fn insert_text(&mut self, key: &str, value: &str) {
        self.insert(key, JsonValue::text(value));
    }

    pub fn insert_integer(&mut self, key: &str, value: i64) {
        self.insert(key, JsonValue::Integer(value));
    }

    pub fn insert_float(&mut self, key: &str, value: f64) {
        self.insert(key, JsonValue::float(value));
    }

    pub fn insert_bool(&mut self, key: &str, value: bool) {
        self.insert(key, JsonValue::Boolean(value));
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        self.entries
            .iter()
            .find(|entry| entry.key.as_text() == key)
            .map(|entry| &entry.value)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, JsonEntry> {
        self.entries.iter()
    }
}

impl fmt::Debug for JsonObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            JsonWriter::compact(&JsonValue::Object(self.clone()))
        )
    }
}

impl Clone for JsonObject {
    fn clone(&self) -> Self {
        JsonObject {
            entries: self.entries.clone(),
        }
    }
}

impl PartialEq for JsonObject {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl Eq for JsonObject {}

impl std::hash::Hash for JsonObject {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.entries.hash(state);
    }
}

impl Default for JsonObject {
    fn default() -> Self {
        JsonObject::empty()
    }
}

/// Why a JSON document could not be parsed.
pub enum JsonParseError {
    EmptyInput,
    UnexpectedEnd {
        offset: usize,
    },
    UnexpectedCharacter {
        offset: usize,
        found: char,
    },
    UnterminatedString {
        offset: usize,
    },
    InvalidEscape {
        offset: usize,
    },
    InvalidNumber {
        offset: usize,
    },
    InvalidLiteral {
        offset: usize,
    },
    TrailingCharacters {
        offset: usize,
    },
    DepthLimitExceeded {
        limit: usize,
    },
}

impl JsonParseError {
    pub fn message(&self) -> String {
        match self {
            JsonParseError::EmptyInput => String::from("empty JSON document"),
            JsonParseError::UnexpectedEnd { offset } => {
                format!("JSON document ended unexpectedly at byte {}", offset)
            }
            JsonParseError::UnexpectedCharacter { offset, found } => {
                format!("unexpected character {:?} at byte {}", found, offset)
            }
            JsonParseError::UnterminatedString { offset } => {
                format!("unterminated string starting at byte {}", offset)
            }
            JsonParseError::InvalidEscape { offset } => {
                format!("invalid string escape at byte {}", offset)
            }
            JsonParseError::InvalidNumber { offset } => {
                format!("invalid number at byte {}", offset)
            }
            JsonParseError::InvalidLiteral { offset } => {
                format!("invalid literal at byte {}", offset)
            }
            JsonParseError::TrailingCharacters { offset } => {
                format!("unexpected trailing content at byte {}", offset)
            }
            JsonParseError::DepthLimitExceeded { limit } => {
                format!("JSON nesting deeper than {} levels", limit)
            }
        }
    }
}

impl fmt::Debug for JsonParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JsonParseError({:?})", self.message())
    }
}

impl fmt::Display for JsonParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Clone for JsonParseError {
    fn clone(&self) -> Self {
        match self {
            JsonParseError::EmptyInput => JsonParseError::EmptyInput,
            JsonParseError::UnexpectedEnd { offset } => JsonParseError::UnexpectedEnd {
                offset: *offset,
            },
            JsonParseError::UnexpectedCharacter { offset, found } => {
                JsonParseError::UnexpectedCharacter {
                    offset: *offset,
                    found: *found,
                }
            }
            JsonParseError::UnterminatedString { offset } => JsonParseError::UnterminatedString {
                offset: *offset,
            },
            JsonParseError::InvalidEscape { offset } => JsonParseError::InvalidEscape {
                offset: *offset,
            },
            JsonParseError::InvalidNumber { offset } => JsonParseError::InvalidNumber {
                offset: *offset,
            },
            JsonParseError::InvalidLiteral { offset } => JsonParseError::InvalidLiteral {
                offset: *offset,
            },
            JsonParseError::TrailingCharacters { offset } => JsonParseError::TrailingCharacters {
                offset: *offset,
            },
            JsonParseError::DepthLimitExceeded { limit } => JsonParseError::DepthLimitExceeded {
                limit: *limit,
            },
        }
    }
}

impl PartialEq for JsonParseError {
    fn eq(&self, other: &Self) -> bool {
        self.message() == other.message()
    }
}

impl Eq for JsonParseError {}

impl std::hash::Hash for JsonParseError {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.message().hash(state);
    }
}

impl Default for JsonParseError {
    fn default() -> Self {
        JsonParseError::EmptyInput
    }
}

impl std::error::Error for JsonParseError {}

/// Parses JSON text into a `JsonValue`.
pub struct JsonParser;

impl JsonParser {
    pub fn parse(text: &str) -> std::result::Result<JsonValue, JsonParseError> {
        let data = text.as_bytes();
        let mut position: usize = 0;
        skip_whitespace(data, &mut position);
        if position >= data.len() {
            return Err(JsonParseError::EmptyInput);
        }
        let value = parse_value(data, &mut position, 0)?;
        skip_whitespace(data, &mut position);
        if position < data.len() {
            return Err(JsonParseError::TrailingCharacters { offset: position });
        }
        Ok(value)
    }
}

impl fmt::Debug for JsonParser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JsonParser")
    }
}

impl Clone for JsonParser {
    fn clone(&self) -> Self {
        JsonParser
    }
}

impl Copy for JsonParser {}

impl PartialEq for JsonParser {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for JsonParser {}

impl std::hash::Hash for JsonParser {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        0u8.hash(state);
    }
}

impl Default for JsonParser {
    fn default() -> Self {
        JsonParser
    }
}

/// Renders a `JsonValue` back to text.
pub struct JsonWriter;

impl JsonWriter {
    /// Single-line output, the shape the Zig coordinator sent in admin and
    /// discovery responses.
    pub fn compact(value: &JsonValue) -> String {
        let mut out = String::new();
        write_value(&mut out, value);
        out
    }

    /// Indented output, used for the persisted task files so an operator can
    /// read them. The Zig persistence writer used `std.json`'s pretty printer.
    pub fn pretty(value: &JsonValue) -> String {
        let mut out = String::new();
        write_value_pretty(&mut out, value, 0);
        out
    }
}

impl fmt::Debug for JsonWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JsonWriter")
    }
}

impl Clone for JsonWriter {
    fn clone(&self) -> Self {
        JsonWriter
    }
}

impl Copy for JsonWriter {}

impl PartialEq for JsonWriter {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for JsonWriter {}

impl std::hash::Hash for JsonWriter {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        1u8.hash(state);
    }
}

impl Default for JsonWriter {
    fn default() -> Self {
        JsonWriter
    }
}

fn skip_whitespace(data: &[u8], position: &mut usize) {
    while *position < data.len() {
        match data[*position] {
            b' ' | b'\t' | b'\n' | b'\r' => *position += 1,
            _ => break,
        }
    }
}

fn parse_value(
    data: &[u8],
    position: &mut usize,
    depth: usize,
) -> std::result::Result<JsonValue, JsonParseError> {
    if depth > MAX_JSON_DEPTH {
        return Err(JsonParseError::DepthLimitExceeded {
            limit: MAX_JSON_DEPTH,
        });
    }
    if *position >= data.len() {
        return Err(JsonParseError::UnexpectedEnd { offset: *position });
    }
    match data[*position] {
        b'{' => parse_object(data, position, depth),
        b'[' => parse_array(data, position, depth),
        b'"' => Ok(JsonValue::Text(parse_string(data, position)?)),
        b't' => parse_literal(data, position, b"true", JsonValue::Boolean(true)),
        b'f' => parse_literal(data, position, b"false", JsonValue::Boolean(false)),
        b'n' => parse_literal(data, position, b"null", JsonValue::Null),
        b'-' | b'0'..=b'9' => parse_number(data, position),
        other => Err(JsonParseError::UnexpectedCharacter {
            offset: *position,
            found: other as char,
        }),
    }
}

fn parse_literal(
    data: &[u8],
    position: &mut usize,
    literal: &[u8],
    value: JsonValue,
) -> std::result::Result<JsonValue, JsonParseError> {
    let start = *position;
    if data.len() - start < literal.len() || &data[start..start + literal.len()] != literal {
        return Err(JsonParseError::InvalidLiteral { offset: start });
    }
    *position += literal.len();
    Ok(value)
}

fn parse_object(
    data: &[u8],
    position: &mut usize,
    depth: usize,
) -> std::result::Result<JsonValue, JsonParseError> {
    let mut object = JsonObject::empty();
    *position += 1; // consume '{'
    skip_whitespace(data, position);
    if *position < data.len() && data[*position] == b'}' {
        *position += 1;
        return Ok(JsonValue::Object(object));
    }
    loop {
        skip_whitespace(data, position);
        if *position >= data.len() {
            return Err(JsonParseError::UnexpectedEnd { offset: *position });
        }
        if data[*position] != b'"' {
            return Err(JsonParseError::UnexpectedCharacter {
                offset: *position,
                found: data[*position] as char,
            });
        }
        let key = parse_string(data, position)?;
        skip_whitespace(data, position);
        if *position >= data.len() || data[*position] != b':' {
            return Err(JsonParseError::UnexpectedEnd { offset: *position });
        }
        *position += 1;
        skip_whitespace(data, position);
        let value = parse_value(data, position, depth + 1)?;
        object.entries.push(JsonEntry { key, value });
        skip_whitespace(data, position);
        if *position >= data.len() {
            return Err(JsonParseError::UnexpectedEnd { offset: *position });
        }
        match data[*position] {
            b',' => {
                *position += 1;
            }
            b'}' => {
                *position += 1;
                return Ok(JsonValue::Object(object));
            }
            other => {
                return Err(JsonParseError::UnexpectedCharacter {
                    offset: *position,
                    found: other as char,
                })
            }
        }
    }
}

fn parse_array(
    data: &[u8],
    position: &mut usize,
    depth: usize,
) -> std::result::Result<JsonValue, JsonParseError> {
    let mut array = JsonArray::empty();
    *position += 1; // consume '['
    skip_whitespace(data, position);
    if *position < data.len() && data[*position] == b']' {
        *position += 1;
        return Ok(JsonValue::Array(array));
    }
    loop {
        skip_whitespace(data, position);
        let value = parse_value(data, position, depth + 1)?;
        array.items.push(value);
        skip_whitespace(data, position);
        if *position >= data.len() {
            return Err(JsonParseError::UnexpectedEnd { offset: *position });
        }
        match data[*position] {
            b',' => {
                *position += 1;
            }
            b']' => {
                *position += 1;
                return Ok(JsonValue::Array(array));
            }
            other => {
                return Err(JsonParseError::UnexpectedCharacter {
                    offset: *position,
                    found: other as char,
                })
            }
        }
    }
}

fn parse_string(
    data: &[u8],
    position: &mut usize,
) -> std::result::Result<ByteString, JsonParseError> {
    let start = *position;
    *position += 1; // consume opening quote
    let mut out: Vec<u8> = Vec::new();
    while *position < data.len() {
        let byte = data[*position];
        match byte {
            b'"' => {
                *position += 1;
                return Ok(ByteString::new(out));
            }
            b'\\' => {
                *position += 1;
                if *position >= data.len() {
                    return Err(JsonParseError::UnexpectedEnd { offset: *position });
                }
                let escape = data[*position];
                *position += 1;
                match escape {
                    b'"' => out.push(b'"'),
                    b'\\' => out.push(b'\\'),
                    b'/' => out.push(b'/'),
                    b'b' => out.push(0x08),
                    b'f' => out.push(0x0C),
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'u' => {
                        let first = parse_hex_quad(data, position)?;
                        let code_point = if (0xD800..0xDC00).contains(&first) {
                            // High surrogate: expect a matching low surrogate.
                            if data.len() - *position < 6
                                || data[*position] != b'\\'
                                || data[*position + 1] != b'u'
                            {
                                return Err(JsonParseError::InvalidEscape { offset: *position });
                            }
                            *position += 2;
                            let second = parse_hex_quad(data, position)?;
                            if !(0xDC00..0xE000).contains(&second) {
                                return Err(JsonParseError::InvalidEscape { offset: *position });
                            }
                            let combined = 0x1_0000
                                + ((u32::from(first) - 0xD800) << 10)
                                + (u32::from(second) - 0xDC00);
                            char::from_u32(combined).ok_or(JsonParseError::InvalidEscape {
                                offset: *position,
                            })?
                        } else {
                            char::from_u32(u32::from(first))
                                .ok_or(JsonParseError::InvalidEscape { offset: *position })?
                        };
                        let mut buffer = [0u8; 4];
                        out.extend_from_slice(code_point.encode_utf8(&mut buffer).as_bytes());
                    }
                    _ => return Err(JsonParseError::InvalidEscape { offset: *position }),
                }
            }
            _ => {
                out.push(byte);
                *position += 1;
            }
        }
    }
    Err(JsonParseError::UnterminatedString { offset: start })
}

fn parse_hex_quad(data: &[u8], position: &mut usize) -> std::result::Result<u16, JsonParseError> {
    if data.len() - *position < 4 {
        return Err(JsonParseError::UnexpectedEnd { offset: *position });
    }
    let mut value: u16 = 0;
    for _ in 0..4 {
        let digit = data[*position];
        let nibble = match digit {
            b'0'..=b'9' => digit - b'0',
            b'a'..=b'f' => digit - b'a' + 10,
            b'A'..=b'F' => digit - b'A' + 10,
            _ => return Err(JsonParseError::InvalidEscape { offset: *position }),
        };
        value = (value << 4) | u16::from(nibble);
        *position += 1;
    }
    Ok(value)
}

fn parse_number(
    data: &[u8],
    position: &mut usize,
) -> std::result::Result<JsonValue, JsonParseError> {
    let start = *position;
    let mut is_float = false;
    if *position < data.len() && (data[*position] == b'-' || data[*position] == b'+') {
        *position += 1;
    }
    while *position < data.len() {
        match data[*position] {
            b'0'..=b'9' => *position += 1,
            b'.' | b'e' | b'E' => {
                is_float = true;
                *position += 1;
            }
            b'+' | b'-' if matches!(data.get(*position - 1), Some(b'e') | Some(b'E')) => {
                *position += 1;
            }
            _ => break,
        }
    }
    let text = std::str::from_utf8(&data[start..*position])
        .map_err(|_| JsonParseError::InvalidNumber { offset: start })?;
    if is_float {
        let value: f64 = text
            .parse()
            .map_err(|_| JsonParseError::InvalidNumber { offset: start })?;
        Ok(JsonValue::float(value))
    } else {
        let value: i64 = text
            .parse()
            .map_err(|_| JsonParseError::InvalidNumber { offset: start })?;
        Ok(JsonValue::Integer(value))
    }
}

fn write_value(out: &mut String, value: &JsonValue) {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Boolean(true) => out.push_str("true"),
        JsonValue::Boolean(false) => out.push_str("false"),
        JsonValue::Integer(number) => out.push_str(number.to_string().as_str()),
        JsonValue::FloatBits(bits) => out.push_str(format_float(f64::from_bits(*bits)).as_str()),
        JsonValue::Text(text) => write_string(out, text),
        JsonValue::Array(array) => {
            out.push('[');
            for (index, item) in array.items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        JsonValue::Object(object) => {
            out.push('{');
            for (index, entry) in object.entries.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_string(out, &entry.key);
                out.push(':');
                write_value(out, &entry.value);
            }
            out.push('}');
        }
    }
}

fn write_value_pretty(out: &mut String, value: &JsonValue, indent: usize) {
    match value {
        JsonValue::Array(array) => {
            if array.items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (index, item) in array.items.iter().enumerate() {
                push_indent(out, indent + 1);
                write_value_pretty(out, item, indent + 1);
                if index + 1 < array.items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            push_indent(out, indent);
            out.push(']');
        }
        JsonValue::Object(object) => {
            if object.entries.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (index, entry) in object.entries.iter().enumerate() {
                push_indent(out, indent + 1);
                write_string(out, &entry.key);
                out.push_str(": ");
                write_value_pretty(out, &entry.value, indent + 1);
                if index + 1 < object.entries.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            push_indent(out, indent);
            out.push('}');
        }
        other => write_value(out, other),
    }
}

fn push_indent(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push_str("  ");
    }
}

/// Formats a float the way Zig's `{}` formatter and Rust's `Display` both do:
/// the shortest decimal that round-trips, with no trailing `.0` for whole
/// numbers (`32.0` renders as `32`).
fn format_float(value: f64) -> String {
    if !value.is_finite() {
        return String::from("null");
    }
    format!("{}", value)
}

fn write_string(out: &mut String, text: &ByteString) {
    out.push('"');
    for byte in text.bytes.iter() {
        match byte {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0x08 => out.push_str("\\b"),
            0x0C => out.push_str("\\f"),
            0x00..=0x1F => out.push_str(format!("\\u{:04x}", byte).as_str()),
            other => out.push(*other as char),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::JsonObject;
    use super::JsonParseError;
    use super::JsonParser;
    use super::JsonValue;
    use super::JsonWriter;

    #[test]
    fn parses_the_persisted_task_shape() {
        let text = r#"{"id":"task_1","required_cpu_cores":1,"required_ram_mb":512,"priority":5,"status":3,"payload_len":4}"#;
        let value = JsonParser::parse(text).unwrap();
        let object = value.as_object().unwrap();
        assert_eq!(object.get("id").unwrap().as_text().unwrap().as_text(), "task_1");
        assert_eq!(object.get("required_cpu_cores").unwrap().as_integer(), Some(1));
        assert_eq!(object.get("payload_len").unwrap().as_integer(), Some(4));
        assert_eq!(object.len(), 6);
    }

    #[test]
    fn floats_survive_as_bits_and_print_like_zig() {
        let value = JsonParser::parse("32.0").unwrap();
        assert_eq!(value.as_float(), Some(32.0));
        // Zig's `{}` prints a whole float without a fractional part.
        assert_eq!(JsonWriter::compact(&value), "32");

        let fraction = JsonParser::parse("0.8").unwrap();
        assert_eq!(fraction.as_float(), Some(0.8));
        assert_eq!(JsonWriter::compact(&fraction), "0.8");

        let long = JsonParser::parse("25.59999942779541").unwrap();
        assert!(long.as_float().unwrap() > 25.0);
    }

    #[test]
    fn round_trips_a_coordinator_status_document() {
        let mut document = JsonObject::empty();
        document.insert_text("status", "ok");
        document.insert_integer("nodes", 3);
        document.insert_float("cpu_utilization", 45.5);
        let mut nodes = super::JsonArray::empty();
        let mut node = JsonObject::empty();
        node.insert_text("id", "worker-001");
        node.insert_integer("cpu_cores", 8);
        nodes.push(JsonValue::Object(node));
        document.insert("node_list", JsonValue::Array(nodes));

        let encoded = JsonWriter::compact(&JsonValue::Object(document));
        let parsed = JsonParser::parse(encoded.as_str()).unwrap();
        let object = parsed.as_object().unwrap();
        assert_eq!(object.get("nodes").unwrap().as_integer(), Some(3));
        assert_eq!(object.get("cpu_utilization").unwrap().as_float(), Some(45.5));
        let first_node = object
            .get("node_list")
            .unwrap()
            .as_array()
            .unwrap()
            .get(0)
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(first_node.get("id").unwrap().as_text().unwrap().as_text(), "worker-001");
    }

    #[test]
    fn string_escapes_round_trip() {
        let value = JsonValue::text("a\"b\\c\nd\te");
        let encoded = JsonWriter::compact(&value);
        assert_eq!(encoded, r#""a\"b\\c\nd\te""#);
        assert_eq!(JsonParser::parse(encoded.as_str()).unwrap(), value);
    }

    #[test]
    fn unicode_escapes_are_decoded() {
        let value = JsonParser::parse(r#""\u0041\u00e9""#).unwrap();
        assert_eq!(value.as_text().unwrap().as_text(), "Aé");
        let emoji = JsonParser::parse(r#""\ud83d\ude00""#).unwrap();
        assert_eq!(emoji.as_text().unwrap().as_text(), "😀");
    }

    #[test]
    fn malformed_documents_are_rejected() {
        assert_eq!(JsonParser::parse("").unwrap_err(), JsonParseError::EmptyInput);
        assert!(matches!(
            JsonParser::parse("{").unwrap_err(),
            JsonParseError::UnexpectedEnd { .. }
        ));
        assert!(matches!(
            JsonParser::parse("[1,]").unwrap_err(),
            JsonParseError::UnexpectedCharacter { .. }
        ));
        assert!(matches!(
            JsonParser::parse("{\"a\":1} trailing").unwrap_err(),
            JsonParseError::TrailingCharacters { .. }
        ));
        assert!(matches!(
            JsonParser::parse("\"unterminated").unwrap_err(),
            JsonParseError::UnterminatedString { .. }
        ));
        assert!(matches!(
            JsonParser::parse("nul").unwrap_err(),
            JsonParseError::InvalidLiteral { .. }
        ));
    }

    #[test]
    fn nesting_depth_is_bounded() {
        let deep = "[".repeat(super::MAX_JSON_DEPTH + 2);
        let outcome = JsonParser::parse(deep.as_str());
        assert!(matches!(
            outcome.unwrap_err(),
            JsonParseError::DepthLimitExceeded { .. }
        ));
    }

    #[test]
    fn pretty_output_is_still_parseable() {
        let mut object = JsonObject::empty();
        object.insert_text("id", "task_1");
        object.insert_integer("status", 2);
        let pretty = JsonWriter::pretty(&JsonValue::Object(object));
        assert!(pretty.contains('\n'));
        let reparsed = JsonParser::parse(pretty.as_str()).unwrap();
        assert_eq!(reparsed.as_object().unwrap().get("status").unwrap().as_integer(), Some(2));
    }
}
