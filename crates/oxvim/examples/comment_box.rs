//! API sketch: a multi-line text box in a terminal app.
//!
//! Modeled on the comment editor in tuicr.
//! The box grows to fit its text, so it never sets a viewport.
//! It compiles against the draft API but cannot run until the engine lands.

use oxvim::{
    Clipboard, ColumnUnit, Config, CursorShape, Event, Feed, Key, Level, MapMode, Mode, Vim,
};

/// What the host application does after a key.
enum Outcome {
    Continue,
    Save(String),
    Cancel,
}

struct CommentBox {
    vim: Vim,
    /// Set after Escape in idle Normal mode. A second Escape cancels.
    escape_armed: bool,
}

impl CommentBox {
    fn new() -> Result<Self, oxvim::KeyParseError> {
        let mut config = Config::default();
        config.options.tab_size = 4;
        config.options.shift_width = 4;
        config.options.expand_tab = true;
        config.options.comment_string = Some("<!-- %s -->".into());

        let mut vim = Vim::new(config);
        // Ctrl-S saves from any mode, through the same path as `:w`.
        vim.map(MapMode::Normal, "<C-s>", "<Cmd>write<CR>", false)?;
        vim.map(MapMode::Insert, "<C-s>", "<Cmd>write<CR>", false)?;
        Ok(CommentBox {
            vim,
            escape_armed: false,
        })
    }

    /// Opens a comment for editing, with the cursor at the end in Insert mode.
    fn begin(&mut self, text: &str) {
        self.vim.load(text);
        let end = self.vim.text().position(text.len());
        self.vim.set_mode(Mode::Insert);
        self.vim.set_cursor(end);
        self.escape_armed = false;
    }

    fn on_key(&mut self, key: Key) -> Outcome {
        // Host policy lives in the host: a second Escape in idle Normal mode cancels.
        let idle = self.vim.status().is_idle();
        if key == Key::ESCAPE && idle && self.escape_armed {
            return Outcome::Cancel;
        }
        self.escape_armed = key == Key::ESCAPE && idle;

        let feed = self.vim.feed(key);
        self.handle(feed)
    }

    fn on_paste(&mut self, text: &str) -> Outcome {
        let feed = self.vim.paste(text);
        self.handle(feed)
    }

    fn handle(&mut self, feed: Feed) -> Outcome {
        let mut pending = vec![feed];
        while let Some(feed) = pending.pop() {
            // A real host starts a timer here when `feed.timeout` is set,
            // and calls `vim.timeout()` if it fires before the next key.
            for event in feed.events {
                match event {
                    Event::Command(command) => match command.name.as_str() {
                        "write" => return Outcome::Save(self.vim.text().to_string()),
                        "xit" | "wq" => return Outcome::Save(self.vim.text().to_string()),
                        "quit" => return Outcome::Cancel,
                        _ => {}
                    },
                    Event::ClipboardWrite {
                        clipboard: Clipboard::System,
                        text,
                    } => system_clipboard_set(&text),
                    Event::ClipboardRequest(request) => {
                        let text = system_clipboard_get();
                        pending.push(self.vim.provide_clipboard(request, text.as_deref()));
                    }
                    Event::Message(message) if message.level == Level::Error => {
                        show_error(&message.text);
                    }
                    Event::Bell => beep(),
                    // The box re-reads the text on every draw, so edits need no mirroring.
                    _ => {}
                }
            }
        }
        Outcome::Continue
    }

    /// Everything one frame needs.
    fn draw(&self) {
        let text = self.vim.text();
        let spans = self.vim.selection_spans(0..text.line_count());
        for (index, line) in text.lines(0..text.line_count()).enumerate() {
            let selected = spans.iter().find(|span| span.line == index as u32);
            draw_line(&line, selected.map(|span| span.bytes.clone()));
        }

        let cursor = self.vim.cursor();
        let cell = text.column(cursor, ColumnUnit::Cells);
        draw_cursor(cursor.line, cell, self.vim.cursor_shape());

        let status = self.vim.status();
        let badge = match self.vim.cmdline() {
            Some(cmdline) => format!("{}{}", cmdline.kind.prompt(), cmdline.text),
            None => format!("{:?} {}", status.mode, status.pending_keys),
        };
        draw_badge(&badge, status.recording);
    }
}

fn main() -> Result<(), oxvim::KeyParseError> {
    let mut comment = CommentBox::new()?;
    comment.begin("Looks good, but ");
    for key in Key::parse_sequence("rename this<Esc>:w<CR>")? {
        match comment.on_key(key) {
            Outcome::Continue => comment.draw(),
            Outcome::Save(text) => {
                println!("saved: {text}");
                break;
            }
            Outcome::Cancel => break,
        }
    }
    let _ = comment.on_paste("pasted text");
    Ok(())
}

// Stand-ins for the host's terminal and clipboard code.
fn system_clipboard_get() -> Option<String> {
    None
}
fn system_clipboard_set(_text: &str) {}
fn show_error(_text: &str) {}
fn beep() {}
fn draw_line(_line: &str, _selected: Option<std::ops::Range<u32>>) {}
fn draw_cursor(_line: u32, _cell: u32, _shape: CursorShape) {}
fn draw_badge(_text: &str, _recording: Option<char>) {}
