//! An embeddable, UI-agnostic Vim editing engine.
//!
//! Start with [`Vim`].
//!
//! The public API is a draft. Every body is a stub until the engine lands.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
// Stub bodies leave their arguments unused.
#![allow(unused_variables)]

mod event;
mod key;
mod mode;
mod options;
mod syntax;
mod text;
mod vim;

pub use event::{Clipboard, ClipboardRequest, Event, ExCommand, Feed, Level, Message};
pub use key::{Key, KeyCode, KeyParseError, Modifiers};
pub use mode::{Cmdline, CmdlineKind, CursorShape, Mode, Pending, Status};
pub use options::{ClipboardMode, Config, MapMode, Options, Register, RegisterKind, Viewport};
pub use syntax::{Syntax, SyntaxObject};
pub use text::{ColumnUnit, Edit, LineSpan, Position, SearchMatch, Selection, Text};
pub use vim::Vim;
