mod terminal;

use slint::ComponentHandle;
use std::sync::Arc;

slint::include_modules!();

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = TerminalWindow::new()?;
    let ui_weak = ui.as_weak();
    
    let terminal = Arc::new(terminal::Terminal::new(200, 50, None)?);
    let terminal_clone = Arc::clone(&terminal);

    // Tarik output awal (prompt) segera setelah PTY siap
    for _ in 0..20 {
        let _ = terminal.process_output();
        let text = terminal.get_display_text();
        if !text.is_empty() {
            ui.set_screen(text.into());
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    
    // Handle keyboard input from UI
    ui.on_key_input({
        let terminal = Arc::clone(&terminal);
        move |input| {
            let bytes = input.as_str().as_bytes().to_vec();
            let _ = terminal.write_input(&bytes);
        }
    });
    
    // Update loop - refresh terminal output every 8ms (lebih sering)
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(8));
        
        loop {
            interval.tick().await;
            
            // Process all available output from PTY
            for _ in 0..10 {
                if let Err(_) = terminal_clone.process_output() {
                    break;
                }
            }
            
            let output = terminal_clone.get_display_text();
            let ui_weak_clone = ui_weak.clone();
            
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_weak_clone.upgrade() {
                    ui.set_screen(output.into());
                }
            });
        }
    });
    
    ui.run()?;
    
    Ok(())
}