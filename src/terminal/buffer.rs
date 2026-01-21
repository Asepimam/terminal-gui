use std::collections::VecDeque;
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: Color { r: 255, g: 255, b: 255 },
            bg: Color { r: 0, g: 0, b: 0 },
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

impl Color {
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0 };
    pub const RED: Color = Color { r: 205, g: 49, b: 49 };
    pub const GREEN: Color = Color { r: 13, g: 188, b: 121 };
    pub const YELLOW: Color = Color { r: 229, g: 229, b: 16 };
    pub const BLUE: Color = Color { r: 36, g: 114, b: 200 };
    pub const MAGENTA: Color = Color { r: 188, g: 63, b: 188 };
    pub const CYAN: Color = Color { r: 17, g: 168, b: 205 };
    pub const WHITE: Color = Color { r: 229, g: 229, b: 229 };

    pub fn from_ansi(code: u8) -> Self {
        match code {
            30 | 40 => Self::BLACK,
            31 | 41 => Self::RED,
            32 | 42 => Self::GREEN,
            33 | 43 => Self::YELLOW,
            34 | 44 => Self::BLUE,
            35 | 45 => Self::MAGENTA,
            36 | 46 => Self::CYAN,
            37 | 47 => Self::WHITE,
            _ => Self::WHITE,
        }
    }
}

pub struct TerminalBuffer {
    pub cols: usize,
    pub rows: usize,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub cells: Vec<Vec<Cell>>,
    pub scrollback: VecDeque<Vec<Cell>>,
    pub max_scrollback: usize,
    pub current_fg: Color,
    pub current_bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl TerminalBuffer {
    pub fn new(cols: usize, rows: usize) -> Self {
        let cells = vec![vec![Cell::default(); cols]; rows];
        Self {
            cols,
            rows,
            cursor_x: 0,
            cursor_y: 0,
            cells,
            scrollback: VecDeque::new(),
            max_scrollback: 1000,
            current_fg: Color::WHITE,
            current_bg: Color::BLACK,
            bold: false,
            italic: false,
            underline: false,
        }
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.cols = cols;
        self.rows = rows;
        self.cells.resize(rows, vec![Cell::default(); cols]);
        for row in &mut self.cells {
            row.resize(cols, Cell::default());
        }
        self.cursor_x = self.cursor_x.min(cols.saturating_sub(1));
        self.cursor_y = self.cursor_y.min(rows.saturating_sub(1));
    }

    pub fn put_char(&mut self, ch: char) {
    // Handle wrapping ke baris berikutnya
        if self.cursor_x >= self.cols {
            self.newline();
        }

        // Handle jika cursor_y melebihi rows
        if self.cursor_y >= self.rows {
            self.scroll_up();
            self.cursor_y = self.rows - 1;
        }

        // Get character width
        let width = ch.width().unwrap_or(1);
        
        // Only place char jika ada space di baris
        if self.cursor_y < self.cells.len() && self.cursor_x < self.cells[self.cursor_y].len() {
            self.cells[self.cursor_y][self.cursor_x] = Cell {
                ch,
                fg: self.current_fg,
                bg: self.current_bg,
                bold: self.bold,
                italic: self.italic,
                underline: self.underline,
            };

            self.cursor_x += width.max(1);
        }
    }

    pub fn newline(&mut self) {
        self.cursor_x = 0;
        self.cursor_y += 1;
        if self.cursor_y >= self.rows {
            self.scroll_up();
            self.cursor_y = self.rows - 1;
        }
    }

    pub fn carriage_return(&mut self) {
        self.cursor_x = 0;
    }

   pub fn backspace(&mut self) {
        if self.cursor_x > 0 {
            self.cursor_x -= 1;
            // Clear cell dengan space, bukan kosong
            if self.cursor_y < self.cells.len() && self.cursor_x < self.cells[self.cursor_y].len() {
                self.cells[self.cursor_y][self.cursor_x] = Cell {
                    ch: ' ',
                    fg: self.current_fg,
                    bg: self.current_bg,
                    bold: self.bold,
                    italic: self.italic,
                    underline: self.underline,
                };
            }
        }
    }

    pub fn tab(&mut self) {
        let next_tab = ((self.cursor_x / 8) + 1) * 8;
        self.cursor_x = next_tab.min(self.cols - 1);
    }

    pub fn scroll_up(&mut self) {
        if self.scrollback.len() >= self.max_scrollback {
            self.scrollback.pop_front();
        }
        self.scrollback.push_back(self.cells[0].clone());
        self.cells.remove(0);
        self.cells.push(vec![Cell::default(); self.cols]);
    }

    pub fn clear_screen(&mut self) {
        for row in &mut self.cells {
            for cell in row {
                *cell = Cell::default();
            }
        }
        self.cursor_x = 0;
        self.cursor_y = 0;
    }

    pub fn clear_line(&mut self) {
        for cell in &mut self.cells[self.cursor_y] {
            *cell = Cell::default();
        }
    }

    pub fn move_cursor(&mut self, x: usize, y: usize) {
        self.cursor_x = x.min(self.cols.saturating_sub(1));
        self.cursor_y = y.min(self.rows.saturating_sub(1));
    }

    pub fn get_display_text(&self) -> String {
    // Jangan trim per baris, biarkan natural
        let lines: Vec<String> = self.cells
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| cell.ch)
                    .collect::<String>()
            })
            .collect();
        
        // Trim trailing empty lines tapi preserve content
        let mut result = lines.join("\n");
        
        // Remove trailing whitespace di akhir
        while result.ends_with('\n') {
            result.pop();
        }
        
        result
    }
}
