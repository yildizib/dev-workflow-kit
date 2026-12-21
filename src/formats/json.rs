//! A small, strict reader of JSON, for the events that the agent's tool gives the hooks, and the
//! escaping for what the hooks answer. Anything that is not JSON is an error, never a guess.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    /// The value under `key`, when this is an object that has it.
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(map) => map.get(key),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }
}

/// The deepest nesting that is read: the events are flat, and a hook must never run out of stack.
const DEEPEST: usize = 64;

/// Reads one JSON value; nothing may follow it but white space.
pub fn read(text: &str) -> Result<Json, String> {
    let mut reader = Reader {
        chars: text.chars().collect(),
        at: 0,
    };
    reader.skip();
    let value = reader.value(0)?;
    reader.skip();
    match reader.chars.get(reader.at) {
        None => Ok(value),
        Some(_) => Err(format!(
            "something follows the value at character {}",
            reader.at + 1
        )),
    }
}

struct Reader {
    chars: Vec<char>,
    at: usize,
}

impl Reader {
    fn skip(&mut self) {
        while self
            .chars
            .get(self.at)
            .is_some_and(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
        {
            self.at += 1;
        }
    }

    fn fail<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} at character {}", self.at + 1))
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.chars.get(self.at) == Some(&c);
        if found {
            self.at += 1;
        }
        found
    }

    fn word(&mut self, word: &str, value: Json) -> Result<Json, String> {
        for c in word.chars() {
            if !self.eat(c) {
                return self.fail(&format!("expected '{word}'"));
            }
        }
        Ok(value)
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > DEEPEST {
            return self.fail("too deep");
        }
        match self.chars.get(self.at) {
            Some('{') => self.object(depth),
            Some('[') => self.array(depth),
            Some('"') => self.string().map(Json::String),
            Some('t') => self.word("true", Json::Bool(true)),
            Some('f') => self.word("false", Json::Bool(false)),
            Some('n') => self.word("null", Json::Null),
            Some(c) if c.is_ascii_digit() || *c == '-' => self.number(),
            Some(_) => self.fail("unexpected character"),
            None => self.fail("the text ends"),
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.at;
        while self
            .chars
            .get(self.at)
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
        {
            self.at += 1;
        }
        let text: String = self.chars[start..self.at].iter().collect();
        match text.parse::<f64>() {
            Ok(_) => Ok(Json::Number(text)),
            Err(_) => self.fail("not a number"),
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.eat('"');
        let mut text = String::new();
        loop {
            let Some(&c) = self.chars.get(self.at) else {
                return self.fail("a string is not closed");
            };
            self.at += 1;
            match c {
                '"' => return Ok(text),
                '\\' => {
                    let Some(&next) = self.chars.get(self.at) else {
                        return self.fail("a string is not closed");
                    };
                    self.at += 1;
                    match next {
                        '"' | '\\' | '/' => text.push(next),
                        'b' => text.push('\u{8}'),
                        'f' => text.push('\u{c}'),
                        'n' => text.push('\n'),
                        'r' => text.push('\r'),
                        't' => text.push('\t'),
                        'u' => text.push(self.unicode()?),
                        _ => return self.fail("unknown escape"),
                    }
                }
                c if (c as u32) < 0x20 => return self.fail("a control character in a string"),
                c => text.push(c),
            }
        }
    }

    fn four(&mut self) -> Result<u32, String> {
        let digits: String = self.chars.iter().skip(self.at).take(4).collect();
        match (digits.len() == 4, u32::from_str_radix(&digits, 16)) {
            (true, Ok(code)) => {
                self.at += 4;
                Ok(code)
            }
            _ => self.fail("a \\u escape needs four hex digits"),
        }
    }

    fn unicode(&mut self) -> Result<char, String> {
        let first = self.four()?;
        let code = if (0xD800..0xDC00).contains(&first) {
            // A pair: the low half must follow.
            if !(self.eat('\\') && self.eat('u')) {
                return self.fail("a high surrogate without its pair");
            }
            let low = self.four()?;
            if !(0xDC00..0xE000).contains(&low) {
                return self.fail("a high surrogate without its pair");
            }
            0x10000 + ((first - 0xD800) << 10) + (low - 0xDC00)
        } else {
            first
        };
        match char::from_u32(code) {
            Some(c) => Ok(c),
            None => self.fail("not a character"),
        }
    }

    fn array(&mut self, depth: usize) -> Result<Json, String> {
        self.eat('[');
        let mut items = Vec::new();
        self.skip();
        if self.eat(']') {
            return Ok(Json::Array(items));
        }
        loop {
            self.skip();
            items.push(self.value(depth + 1)?);
            self.skip();
            if self.eat(',') {
                continue;
            }
            if self.eat(']') {
                return Ok(Json::Array(items));
            }
            return self.fail("expected ',' or ']'");
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, String> {
        self.eat('{');
        let mut map = BTreeMap::new();
        self.skip();
        if self.eat('}') {
            return Ok(Json::Object(map));
        }
        loop {
            self.skip();
            if self.chars.get(self.at) != Some(&'"') {
                return self.fail("expected a name");
            }
            let key = self.string()?;
            self.skip();
            if !self.eat(':') {
                return self.fail("expected ':'");
            }
            self.skip();
            let value = self.value(depth + 1)?;
            // The last of two equal names would hide the first: refuse it.
            if map.insert(key, value).is_some() {
                return self.fail("a name is used twice");
            }
            self.skip();
            if self.eat(',') {
                continue;
            }
            if self.eat('}') {
                return Ok(Json::Object(map));
            }
            return self.fail("expected ',' or '}'");
        }
    }
}

/// The value as text, with two spaces for each level and the names in order. Writing what was
/// read gives the same value again.
pub fn write(value: &Json) -> String {
    let mut out = String::new();
    put(value, 0, &mut out);
    out.push('\n');
    out
}

fn put(value: &Json, level: usize, out: &mut String) {
    let pad = |level: usize| "  ".repeat(level);
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Json::Number(number) => out.push_str(number),
        Json::String(text) => out.push_str(&format!("\"{}\"", escape(text))),
        Json::Array(items) if items.is_empty() => out.push_str("[]"),
        Json::Array(items) => {
            out.push_str("[\n");
            for (at, item) in items.iter().enumerate() {
                out.push_str(&pad(level + 1));
                put(item, level + 1, out);
                out.push_str(if at + 1 < items.len() { ",\n" } else { "\n" });
            }
            out.push_str(&pad(level));
            out.push(']');
        }
        Json::Object(map) if map.is_empty() => out.push_str("{}"),
        Json::Object(map) => {
            out.push_str("{\n");
            for (at, (key, item)) in map.iter().enumerate() {
                out.push_str(&format!("{}\"{}\": ", pad(level + 1), escape(key)));
                put(item, level + 1, out);
                out.push_str(if at + 1 < map.len() { ",\n" } else { "\n" });
            }
            out.push_str(&pad(level));
            out.push('}');
        }
    }
}

/// `text` as the inside of a JSON string.
pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e07_t03_c1_an_event_is_read_with_its_nesting_and_escapes() {
        let text = r#" {"session_id":"a-1","tool_name":"Bash","tool_input":{"command":"git commit -m \"x\"\nüber \u00e9 \ud83d\ude00"},
            "n":[1,-2.5e3,true,false,null],"empty":{},"list":[]} "#;
        let json = read(text).unwrap();
        assert_eq!(json.get("session_id").and_then(Json::as_str), Some("a-1"));
        let command = json
            .get("tool_input")
            .and_then(|input| input.get("command"));
        assert_eq!(
            command.and_then(Json::as_str),
            Some("git commit -m \"x\"\nüber é 😀")
        );
        assert_eq!(
            json.get("n"),
            Some(&Json::Array(vec![
                Json::Number("1".into()),
                Json::Number("-2.5e3".into()),
                Json::Bool(true),
                Json::Bool(false),
                Json::Null,
            ]))
        );
        assert_eq!(json.get("missing"), None);
        assert_eq!(json.get("n").and_then(Json::as_str), None);
    }

    #[test]
    fn e07_t03_c2_text_that_is_not_json_is_an_error_and_never_a_guess() {
        for bad in [
            "",
            "   ",
            "{",
            "}",
            "[1,]",
            "{\"a\":}",
            "{\"a\" 1}",
            "{'a':1}",
            "{\"a\":1,}",
            "{\"a\":1} x",
            "{\"a\":1}{\"b\":2}",
            "\"open",
            "\"\\x\"",
            "\"\\u12\"",
            "\"\\ud83d\"",
            "tru",
            "01x",
            "nul",
            "{\"a\":1,\"a\":2}",
            "\"tab\there\"",
        ] {
            assert!(read(bad).is_err(), "{bad:?}");
        }
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        assert!(read(&deep).unwrap_err().contains("too deep"));
        assert!(read("{\"a\":1} ").is_ok());
    }

    #[test]
    fn e07_t03_c1_what_is_written_into_an_answer_is_escaped() {
        assert_eq!(
            escape("a \"b\"\\\n\tc\u{1}"),
            "a \\\"b\\\"\\\\\\n\\tc\\u0001"
        );
        let back = read(&format!("\"{}\"", escape("x \"y\" \\ \n z"))).unwrap();
        assert_eq!(back, Json::String("x \"y\" \\ \n z".to_owned()));
    }

    #[test]
    fn e07_t07_c1_what_is_written_is_read_back_as_the_same_value() {
        let text = r#"{"b":[1,{"x":"y\n\"z\""},[],{}],"a":null,"c":true,"d":-1.5e2,"e":"é"}"#;
        let value = read(text).unwrap();
        let written = write(&value);
        assert_eq!(read(&written).unwrap(), value);
        assert!(
            written.starts_with("{\n  \"a\": null,\n  \"b\": [\n    1,\n"),
            "{written}"
        );
        assert!(written.ends_with("}\n"));
        // The same text again gives the same text.
        assert_eq!(write(&read(&written).unwrap()), written);
        assert_eq!(write(&Json::Object(BTreeMap::new())), "{}\n");
    }
}
