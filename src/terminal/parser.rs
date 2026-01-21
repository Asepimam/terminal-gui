use super::buffer::{Color, TerminalBuffer};
use vte::{Params, Perform};

pub struct TerminalParser {
    pub buffer: TerminalBuffer,
}

impl TerminalParser {
    pub fn new(cols: usize, rows: usize) -> Self {
        Self {
            buffer: TerminalBuffer::new(cols, rows),
        }
    }
}

impl Perform for TerminalParser {
    fn print(&mut self, ch: char) {
        self.buffer.put_char(ch);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => self.buffer.newline(),       // LF
            b'\r' => self.buffer.carriage_return(), // CR
            b'\x08' => self.buffer.backspace(),
            b'\t' => self.buffer.tab(),
            b'\x0c' => {
                // FF - form feed, clear screen
                self.buffer.clear_screen();
            }
            _ => {}
        }
    }

    fn hook(&mut self, _params: &Params, _intermediates: &[u8], _ignore: bool, _c: char) {}

    fn put(&mut self, _byte: u8) {}

    fn unhook(&mut self) {}

    fn osc_dispatch(&mut self, _params: &[&[u8]], _bell_terminated: bool) {}

    fn csi_dispatch(&mut self, params: &Params, _intermediates: &[u8], _ignore: bool, c: char) {
        match c {
            'A' => {
                // Cursor Up
                let n = params.iter().next().and_then(|p| p.first()).copied().unwrap_or(1) as usize;
                self.buffer.cursor_y = self.buffer.cursor_y.saturating_sub(n);
            }
            'B' => {
                // Cursor Down
                let n = params.iter().next().and_then(|p| p.first()).copied().unwrap_or(1) as usize;
                self.buffer.cursor_y = (self.buffer.cursor_y + n).min(self.buffer.rows - 1);
            }
            'C' => {
                // Cursor Forward
                let n = params.iter().next().and_then(|p| p.first()).copied().unwrap_or(1) as usize;
                self.buffer.cursor_x = (self.buffer.cursor_x + n).min(self.buffer.cols - 1);
            }
            'D' => {
                // Cursor Backward
                let n = params.iter().next().and_then(|p| p.first()).copied().unwrap_or(1) as usize;
                self.buffer.cursor_x = self.buffer.cursor_x.saturating_sub(n);
            }
            'H' | 'f' => {
                // Cursor Position
                let mut iter = params.iter();
                let row = iter.next().and_then(|p| p.first()).copied().unwrap_or(1) as usize;
                let col = iter.next().and_then(|p| p.first()).copied().unwrap_or(1) as usize;
                self.buffer.move_cursor(col.saturating_sub(1), row.saturating_sub(1));
            }
            'J' => {
                // Clear Screen
                let n = params.iter().next().and_then(|p| p.first()).copied().unwrap_or(0);
                if n == 2 {
                    self.buffer.clear_screen();
                }
            }
            'K' => {
                // Clear Line
                self.buffer.clear_line();
            }
            'm' => {
                // SGR - Select Graphic Rendition
                if params.iter().count() == 0 {
                    self.buffer.current_fg = Color::WHITE;
                    self.buffer.current_bg = Color::BLACK;
                    self.buffer.bold = false;
                    self.buffer.italic = false;
                    self.buffer.underline = false;
                } else {
                    for param in params.iter() {
                        for &p in param {
                            match p {
                                0 => {
                                    self.buffer.current_fg = Color::WHITE;
                                    self.buffer.current_bg = Color::BLACK;
                                    self.buffer.bold = false;
                                    self.buffer.italic = false;
                                    self.buffer.underline = false;
                                }
                                1 => self.buffer.bold = true,
                                3 => self.buffer.italic = true,
                                4 => self.buffer.underline = true,
                                22 => self.buffer.bold = false,
                                23 => self.buffer.italic = false,
                                24 => self.buffer.underline = false,
                                30..=37 => self.buffer.current_fg = Color::from_ansi(p as u8),
                                40..=47 => self.buffer.current_bg = Color::from_ansi(p as u8),
                                _ => {}
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, _intermediates: &[u8], _ignore: bool, _byte: u8) {}
}
