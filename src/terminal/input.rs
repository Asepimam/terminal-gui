use slint::platform::Key;

pub struct InputHandler;

impl InputHandler {
    pub fn key_to_bytes(key: Key, text: &str) -> Option<Vec<u8>> {
        if !text.is_empty() {
            return Some(text.as_bytes().to_vec());
        }

        match key {
            Key::Return => Some(b"\r".to_vec()),
            Key::Backspace => Some(b"\x7f".to_vec()),
            Key::Tab => Some(b"\t".to_vec()),
            Key::Escape => Some(b"\x1b".to_vec()),
            Key::UpArrow => Some(b"\x1b[A".to_vec()),
            Key::DownArrow => Some(b"\x1b[B".to_vec()),
            Key::RightArrow => Some(b"\x1b[C".to_vec()),
            Key::LeftArrow => Some(b"\x1b[D".to_vec()),
            Key::Home => Some(b"\x1b[H".to_vec()),
            Key::End => Some(b"\x1b[F".to_vec()),
            Key::PageUp => Some(b"\x1b[5~".to_vec()),
            Key::PageDown => Some(b"\x1b[6~".to_vec()),
            Key::Delete => Some(b"\x1b[3~".to_vec()),
            Key::Insert => Some(b"\x1b[2~".to_vec()),
            Key::F1 => Some(b"\x1bOP".to_vec()),
            Key::F2 => Some(b"\x1bOQ".to_vec()),
            Key::F3 => Some(b"\x1bOR".to_vec()),
            Key::F4 => Some(b"\x1bOS".to_vec()),
            Key::F5 => Some(b"\x1b[15~".to_vec()),
            Key::F6 => Some(b"\x1b[17~".to_vec()),
            Key::F7 => Some(b"\x1b[18~".to_vec()),
            Key::F8 => Some(b"\x1b[19~".to_vec()),
            Key::F9 => Some(b"\x1b[20~".to_vec()),
            Key::F10 => Some(b"\x1b[21~".to_vec()),
            Key::F11 => Some(b"\x1b[23~".to_vec()),
            Key::F12 => Some(b"\x1b[24~".to_vec()),
            _ => None,
        }
    }

    pub fn handle_ctrl_key(key: Key) -> Option<Vec<u8>> {
        match key {
            Key::Control => None,
            _ => {
                // Ctrl+A = 1, Ctrl+B = 2, etc.
                let key_str = format!("{:?}", key);
                if let Some(ch) = key_str.chars().next() {
                    if ch.is_ascii_alphabetic() {
                        let ctrl_code = (ch.to_ascii_uppercase() as u8) - b'A' + 1;
                        return Some(vec![ctrl_code]);
                    }
                }
                None
            }
        }
    }
}
