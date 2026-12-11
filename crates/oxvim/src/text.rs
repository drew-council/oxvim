//! Text, positions, selections, and edits.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;
use std::ops::Range;

/// A location in the text.
///
/// `byte` is a UTF-8 byte offset within the line and always sits on a character boundary.
/// Use [`Text::column`] to convert it to characters, UTF-16 units, or display cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    /// Zero-based line index.
    pub line: u32,
    /// UTF-8 byte offset within the line.
    pub byte: u32,
}

impl Position {
    /// The start of the text.
    pub const START: Position = Position { line: 0, byte: 0 };

    /// A position at `byte` bytes into `line`.
    pub const fn new(line: u32, byte: u32) -> Self {
        Position { line, byte }
    }
}

/// The unit a column is measured in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ColumnUnit {
    /// UTF-8 bytes. The unit of [`Position::byte`].
    Bytes,
    /// Unicode scalar values.
    Chars,
    /// UTF-16 code units, as JavaScript strings count.
    Utf16,
    /// Terminal cells: tabs expand to the tab size and wide characters take two.
    Cells,
}

/// A read-only view of the engine's text.
///
/// Lines are separated by `\n`.
/// The view borrows the engine, so it cannot outlive the next call that takes `&mut Vim`.
#[derive(Clone, Copy)]
pub struct Text<'a> {
    _engine: PhantomData<&'a ()>,
}

impl<'a> Text<'a> {
    /// Length in bytes.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Whether the text is empty.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Number of lines. An empty text has one line.
    pub fn line_count(&self) -> u32 {
        todo!()
    }

    /// One line without its newline, or `None` past the end.
    pub fn line(&self, line: u32) -> Option<Cow<'a, str>> {
        todo!()
    }

    /// The lines in `lines`, each without its newline.
    pub fn lines(&self, lines: Range<u32>) -> impl Iterator<Item = Cow<'a, str>> + 'a {
        todo!();
        #[allow(unreachable_code)]
        std::iter::empty()
    }

    /// The text in `range`, given as byte offsets.
    pub fn slice(&self, range: Range<usize>) -> Cow<'a, str> {
        todo!()
    }

    /// The whole text as contiguous pieces, for copying without one large allocation.
    pub fn chunks(&self) -> impl Iterator<Item = &'a str> + 'a {
        todo!();
        #[allow(unreachable_code)]
        std::iter::empty()
    }

    /// Converts a position to a byte offset from the start of the text.
    pub fn offset(&self, position: Position) -> usize {
        todo!()
    }

    /// Converts a byte offset to a position, clamped to the text.
    pub fn position(&self, offset: usize) -> Position {
        todo!()
    }

    /// The column of `position` measured in `unit`.
    pub fn column(&self, position: Position, unit: ColumnUnit) -> u32 {
        todo!()
    }

    /// The position at `column` on `line`, where `column` is measured in `unit`.
    ///
    /// A column past the end of the line, or inside a character, clamps to the nearest boundary.
    pub fn position_at_column(&self, line: u32, column: u32, unit: ColumnUnit) -> Position {
        todo!()
    }
}

/// Writes the whole text.
impl fmt::Display for Text<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// One selection, and the cursor that belongs to it.
///
/// Normal and Insert modes have empty selections: `start == end == cursor`.
/// Visual modes have one selection, except Visual Block, which has one per line.
/// Multi-cursor commands add more in any mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Selection {
    /// Start of the selected text.
    pub start: Position,
    /// End of the selected text, exclusive.
    pub end: Position,
    /// Where to draw the cursor.
    pub cursor: Position,
    /// Whether the selection extends backward, so the cursor is at `start`.
    pub reversed: bool,
}

/// A replacement of one range of text, reported after it has been applied.
///
/// Edits in one [`Event::Edited`](crate::Event::Edited) do not overlap
/// and are ordered from the end of the text toward the start.
/// A host that mirrors the text can therefore apply them in order with no offset remapping.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Edit {
    /// Byte range that was replaced, in the text before the event.
    pub range: Range<usize>,
    /// Position of `range.start`.
    pub start: Position,
    /// Position of `range.end` before the edit.
    pub old_end: Position,
    /// Position of the end of the inserted text after the edit.
    pub new_end: Position,
    /// The inserted text. Empty for a deletion.
    pub text: String,
}

/// The part of one line to highlight as selected.
///
/// Returned by [`Vim::selection_spans`](crate::Vim::selection_spans).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LineSpan {
    /// Zero-based line index.
    pub line: u32,
    /// Selected bytes within the line.
    pub bytes: Range<u32>,
    /// Whether the selection covers the line break,
    /// so the host should highlight one cell past the last character.
    pub newline: bool,
}

/// A search match to highlight.
///
/// Returned by [`Vim::search_matches`](crate::Vim::search_matches).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SearchMatch {
    /// Start of the match.
    pub start: Position,
    /// End of the match, exclusive.
    pub end: Position,
    /// Whether this is the match the cursor is on or will jump to.
    pub current: bool,
}
