//! Server-sent events: how a server streams a reply. Each event is one or more
//! `data:` lines followed by a blank line, and the network may cut the stream
//! anywhere, even inside a character.

/// Collects bytes as they arrive, and hands back each event's data once the
/// whole event is there.
#[derive(Debug, Default)]
pub struct Events {
    buffer: Vec<u8>,
}

impl Events {
    pub fn new() -> Events {
        Events::default()
    }

    /// Adds a piece of the stream and returns the data of every event it
    /// completed, in order.
    ///
    /// # Errors
    ///
    /// If an event's bytes are not UTF-8.
    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<String>, std::str::Utf8Error> {
        // "\r\n" and "\n" both end lines; a '\r' byte is never part of a
        // longer UTF-8 character, so dropping it is safe.
        self.buffer.extend(bytes.iter().filter(|&&b| b != b'\r'));
        let mut events = Vec::new();
        while let Some(end) = self.buffer.windows(2).position(|pair| pair == b"\n\n") {
            let event: Vec<u8> = self.buffer.drain(..end + 2).collect();
            let text = std::str::from_utf8(&event)?;
            let data: Vec<&str> = text
                .lines()
                .filter_map(|line| line.strip_prefix("data:"))
                .map(|data| data.strip_prefix(' ').unwrap_or(data))
                .collect();
            // Comments (": keep-alive") and other fields carry no data.
            if !data.is_empty() {
                events.push(data.join("\n"));
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_can_arrive_in_pieces() {
        let mut events = Events::new();
        assert!(events.push(b"data: {\"a\"").unwrap().is_empty());
        assert_eq!(events.push(b":1}\n\nda").unwrap(), ["{\"a\":1}"]);
        assert_eq!(events.push(b"ta: [DONE]\r\n\r\n").unwrap(), ["[DONE]"]);
    }

    #[test]
    fn a_character_split_between_pieces_is_whole_again() {
        let text = "data: café\n\n".as_bytes();
        let (first, second) = text.split_at(10); // inside the two bytes of 'é'
        let mut events = Events::new();
        assert!(events.push(first).unwrap().is_empty());
        assert_eq!(events.push(second).unwrap(), ["café"]);
    }

    #[test]
    fn comments_are_skipped_and_lines_joined() {
        let mut events = Events::new();
        let found = events
            .push(b": keep-alive\n\ndata: one\ndata: two\n\n")
            .unwrap();
        assert_eq!(found, ["one\ntwo"]);
    }
}
