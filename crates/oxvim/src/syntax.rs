//! Syntax-aware editing.
//!
//! The engine knows nothing about languages.
//! A [`Syntax`] implementation supplies structure for the commands that want it,
//! and the engine falls back to plain-text rules where an answer is `None`.
//!
//! This is the one place the engine calls out to other code.
//! An implementation lives in the same process and is called synchronously,
//! so it must not block.
//! A tree-sitter implementation is planned as a separate crate.

use std::ops::Range;

use crate::text::{Edit, Text};

/// A structural text object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SyntaxObject {
    /// A function or method. `if` and `af`.
    Function,
    /// A class, struct, or similar. `ic` and `ac`.
    Class,
    /// A comment. `gc` as an object.
    Comment,
    /// A markup tag pair. `it` and `at`.
    Tag,
    /// One argument in a list. `ia` and `aa`.
    Argument,
}

/// Language structure for one text.
///
/// Every method has a default that answers "unknown",
/// so an implementation overrides only what it supports.
/// All ranges are byte offsets into `text`.
pub trait Syntax {
    /// The text changed. Called after every edit, before any other method.
    fn edited(&mut self, text: Text<'_>, edits: &[Edit]) {}

    /// The text was replaced wholesale by [`Vim::load`](crate::Vim::load).
    fn reset(&mut self, text: Text<'_>) {}

    /// The smallest `object` that contains `range`.
    ///
    /// `around` asks for the outer variant, such as a function with its signature.
    fn object(
        &self,
        text: Text<'_>,
        object: SyntaxObject,
        around: bool,
        range: Range<usize>,
    ) -> Option<Range<usize>> {
        None
    }

    /// The start of the next or previous `object` from `offset`, for motions such as `]m`.
    fn next_object(
        &self,
        text: Text<'_>,
        object: SyntaxObject,
        offset: usize,
        forward: bool,
    ) -> Option<usize> {
        None
    }

    /// The innermost bracket pair around `range`, as the ranges of the open and close tokens.
    ///
    /// Used by `%` and the bracket text objects, so brackets inside strings and comments are skipped.
    fn enclosing_brackets(
        &self,
        text: Text<'_>,
        range: Range<usize>,
    ) -> Option<(Range<usize>, Range<usize>)> {
        None
    }

    /// The indent, in cells, that `line` should have. Used by `=`.
    fn indent(&self, text: Text<'_>, line: u32) -> Option<u32> {
        None
    }

    /// The line comment template at `offset`, such as `// %s`.
    ///
    /// Overrides [`Options::comment_string`](crate::Options::comment_string),
    /// which matters in files that embed one language in another.
    fn comment_string(&self, text: Text<'_>, offset: usize) -> Option<String> {
        None
    }
}
