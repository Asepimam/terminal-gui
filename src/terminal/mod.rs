pub mod buffer;
pub mod parser;
pub mod pty;
pub mod input;

use anyhow::Result;
use parser::TerminalParser;
use pty::PtyManager;
use std::io::Write;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use vte::Parser;

pub struct Terminal {
    parser: Arc<Mutex<TerminalParser>>,
    pty_writer: Arc<Mutex<Box<dyn Write + Send>>>,
    output_rx: Arc<Mutex<mpsc::UnboundedReceiver<Vec<u8>>>>,
    vte_parser: Arc<Mutex<Parser>>,
}

impl Terminal {
    pub fn new(cols: usize, rows: usize, shell: Option<&str>) -> Result<Self> {
        let parser = Arc::new(Mutex::new(TerminalParser::new(cols, rows)));
        
        let pty = PtyManager::new(cols as u16, rows as u16, shell)?;
        let (output_tx, output_rx) = mpsc::unbounded_channel();
        
        let (master, writer) = pty.take_writer()?;
        
        // Spawn PTY reader
        PtyManager::spawn_reader(master, output_tx);
        
        let terminal = Self {
            parser,
            pty_writer: Arc::new(Mutex::new(writer)),
            output_rx: Arc::new(Mutex::new(output_rx)),
            vte_parser: Arc::new(Mutex::new(Parser::new())),
        };
        
        // Send newline to trigger prompt display
        // std::thread::sleep(std::time::Duration::from_millis(100));
        // let _ = terminal.write_input(b"\n");

        Ok(terminal)
    }

    pub fn write_input(&self, data: &[u8]) -> Result<()> {
        let mut writer = self.pty_writer.lock().unwrap();
        writer.write_all(data)?;
        writer.flush()?;
        Ok(())
    }

    pub fn process_output(&self) -> Result<()> {
        let mut rx = self.output_rx.lock().unwrap();
        let mut vte_parser = self.vte_parser.lock().unwrap();  // Reuse parser!
        
        while let Ok(data) = rx.try_recv() {
            let mut parser = self.parser.lock().unwrap();
            for byte in data {
                vte_parser.advance(&mut *parser, byte);
            }
        }
        
        Ok(())
    }

    pub fn get_display_text(&self) -> String {
        let parser = self.parser.lock().unwrap();
        parser.buffer.get_display_text()
    }

    pub fn get_cursor_position(&self) -> (usize, usize) {
        let parser = self.parser.lock().unwrap();
        (parser.buffer.cursor_x, parser.buffer.cursor_y)
    }

    pub fn resize(&self, cols: usize, rows: usize) {
        let mut parser = self.parser.lock().unwrap();
        parser.buffer.resize(cols, rows);
    }
}
