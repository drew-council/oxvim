//! What the engine reports back after input.

use std::ops::Range;
use std::time::Duration;

use crate::text::Edit;

/// The result of feeding input to the engine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Feed {
    /// Whether the engine used the input.
    ///
    /// `false` means the key has no meaning to Vim in the current state and nothing changed,
    /// so the host is free to treat it as its own shortcut.
    /// A command that fails with a bell still counts as handled.
    pub handled: bool,
    /// Things that happened, in order.
    pub events: Vec<Event>,
    /// Set when the keys so far match a mapping and are also the prefix of a longer one.
    ///
    /// The engine has no clock.
    /// The host should call [`Vim::timeout`](crate::Vim::timeout) after this long
    /// unless it feeds another key first.
    pub timeout: Option<Duration>,
}

impl Feed {
    /// Whether the text changed.
    pub fn text_changed(&self) -> bool {
        self.events
            .iter()
            .any(|event| matches!(event, Event::Edited(_)))
    }
}

/// Something that happened while the engine processed input.
///
/// Events cover what a host cannot learn by reading state afterward.
/// Cursor, selection, and mode changes are not events;
/// read them from [`Vim`](crate::Vim) when redrawing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// The text changed. See [`Edit`] for ordering.
    Edited(Vec<Edit>),
    /// A message for the user.
    Message(Message),
    /// The command failed or was not allowed. Hosts usually beep or flash.
    Bell,
    /// Text was yanked or deleted into a system clipboard register.
    ClipboardWrite {
        /// Which clipboard to write.
        clipboard: Clipboard,
        /// The text to place on it.
        text: String,
    },
    /// The engine needs the contents of a system clipboard to continue.
    ///
    /// Answer with [`Vim::provide_clipboard`](crate::Vim::provide_clipboard).
    /// Input fed before the answer is queued and runs afterward.
    ClipboardRequest(ClipboardRequest),
    /// Text was yanked. Hosts may flash these byte ranges.
    Yanked(Vec<Range<usize>>),
    /// A scroll command ran and the viewport should move so `top_line` is the first visible line.
    Scroll {
        /// The line to show at the top of the viewport.
        top_line: u32,
    },
    /// An Ex command the host must carry out, such as `:w` or `:q`.
    Command(ExCommand),
}

/// A message for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Message {
    /// How serious the message is.
    pub level: Level,
    /// The message text. May span several lines, as for `:registers`.
    pub text: String,
    /// The Vim error number, such as `486` for `E486: Pattern not found`.
    pub code: Option<u16>,
}

/// The severity of a [`Message`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Level {
    /// Informational output.
    Info,
    /// A warning.
    Warning,
    /// An error.
    Error,
}

/// A system clipboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Clipboard {
    /// The system clipboard, Vim's `"+` register.
    System,
    /// The primary selection, Vim's `"*` register.
    Primary,
}

/// A pending request for clipboard contents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardRequest {
    pub(crate) id: u64,
    pub(crate) clipboard: Clipboard,
}

impl ClipboardRequest {
    /// Which clipboard to read.
    pub fn clipboard(&self) -> Clipboard {
        self.clipboard
    }
}

/// An Ex command forwarded to the host.
///
/// The engine forwards the file and window commands it cannot perform itself,
/// such as `write`, `quit`, `wq`, `xit`, and `edit`,
/// and every command registered with
/// [`Vim::register_command`](crate::Vim::register_command).
/// `ZZ` arrives as `xit` and `ZQ` as `quit` with `bang` set.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExCommand {
    /// The full command name, with any abbreviation expanded: `write`, never `w`.
    pub name: String,
    /// Whether the command was given with `!`.
    pub bang: bool,
    /// The line range given, already resolved against marks, patterns, and the cursor.
    pub lines: Option<Range<u32>>,
    /// Everything after the command name, trimmed.
    pub args: String,
}
