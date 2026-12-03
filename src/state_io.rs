//! Saved widget state: a version byte followed by the selected topic id.

use crate::data::TOPICS;

const VERSION: u8 = 1;

pub fn encode_state(topic: Option<usize>) -> Vec<u8> {
    let mut v = vec![VERSION];
    if let Some(t) = topic.and_then(|i| TOPICS.get(i)) {
        v.extend_from_slice(t.id.as_bytes());
    }
    v
}

pub fn decode_state(bytes: &[u8]) -> Option<usize> {
    let (&ver, rest) = bytes.split_first()?;
    if ver != VERSION {
        return None;
    }
    let id = std::str::from_utf8(rest).ok()?;
    TOPICS.iter().position(|t| t.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_roundtrip() {
        assert_eq!(decode_state(&encode_state(Some(2))), Some(2));
        assert_eq!(decode_state(&encode_state(None)), None);
    }

    #[test]
    fn state_decode_tolerates_garbage() {
        assert_eq!(decode_state(&[]), None);
        assert_eq!(decode_state(&[2, b'a']), None);
        assert_eq!(decode_state(&[1, 0xff, 0xfe]), None);
        assert_eq!(decode_state(b"\x01nonexistent"), None);
    }
}
