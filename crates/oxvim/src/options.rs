//! Configuration.

use std::time::Duration;

use crate::mode::Mode;

/// Settings fixed when the engine is created.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Config {
    /// Initial option values.
    pub options: Options,
    /// The mode after [`Vim::new`](crate::Vim::new) and [`Vim::load`](crate::Vim::load).
    /// Must be `Normal` or `Insert`.
    pub default_mode: Mode,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            options: Options::default(),
            default_mode: Mode::Normal,
        }
    }
}

/// Options that can change while editing, from the host or with `:set`.
///
/// Defaults match `nvim --clean`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Options {
    /// Width of a tab character in cells. Vim's `tabstop`.
    pub tab_size: u32,
    /// Columns per indent step for `>`, `<`, and `<C-t>`. Zero means use `tab_size`. Vim's `shiftwidth`.
    pub shift_width: u32,
    /// Insert spaces instead of a tab. Vim's `expandtab`.
    pub expand_tab: bool,
    /// Copy the indent of the current line onto a new line. Vim's `autoindent`.
    pub auto_indent: bool,
    /// Ignore case in search patterns. Vim's `ignorecase`.
    pub ignore_case: bool,
    /// Override `ignore_case` when the pattern has an uppercase letter. Vim's `smartcase`.
    pub smart_case: bool,
    /// Apply `ignore_case` and `smart_case` to `f`, `t`, `F`, and `T` as well.
    pub smart_case_find: bool,
    /// Let searches wrap around the end of the text. Vim's `wrapscan`.
    pub wrap_scan: bool,
    /// Show matches while a search pattern is typed. Vim's `incsearch`.
    pub inc_search: bool,
    /// Keep matches highlighted after a search. Vim's `hlsearch`.
    pub hl_search: bool,
    /// Make `:s` replace every match on a line by default. Vim's `gdefault`.
    pub gdefault: bool,
    /// Maximum line width for `gq`. Zero means use the viewport width. Vim's `textwidth`.
    pub text_width: u32,
    /// Soft-wrap long lines at the viewport width, which `gj`, `gk`, `g0`, and `g$` follow. Vim's `wrap`.
    pub wrap: bool,
    /// Break soft-wrapped lines at word boundaries. Vim's `linebreak`.
    pub line_break: bool,
    /// Characters that count as part of a word, besides letters, digits, and `_`.
    pub word_characters: String,
    /// The line comment template for `gc`, such as `// %s`. Vim's `commentstring`.
    pub comment_string: Option<String>,
    /// When unnamed yanks and pastes use the system clipboard.
    pub clipboard: ClipboardMode,
    /// How long to wait for the rest of an ambiguous mapping.
    /// `None` waits forever. Vim's `timeoutlen`.
    pub mapping_timeout: Option<Duration>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            tab_size: 8,
            shift_width: 8,
            expand_tab: false,
            auto_indent: true,
            ignore_case: false,
            smart_case: false,
            smart_case_find: false,
            wrap_scan: true,
            inc_search: true,
            hl_search: true,
            gdefault: false,
            text_width: 0,
            wrap: true,
            line_break: false,
            word_characters: String::new(),
            comment_string: None,
            clipboard: ClipboardMode::Never,
            mapping_timeout: Some(Duration::from_millis(1000)),
        }
    }
}

/// When commands that name no register use the system clipboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClipboardMode {
    /// Only `"+` and `"*` touch the clipboard.
    #[default]
    Never,
    /// Yanks also copy to the clipboard. Pastes read the unnamed register.
    OnYank,
    /// Yanks, deletes, and pastes all use the clipboard. Vim's `clipboard=unnamedplus`.
    Always,
}

/// The visible part of the text.
///
/// The host owns scrolling.
/// It pushes the viewport whenever it scrolls or resizes,
/// and the engine uses it for `H`, `M`, `L`, the scroll commands, and soft wrap.
/// A host that shows the whole text needs no viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Viewport {
    /// The first visible line.
    pub top_line: u32,
    /// Number of visible rows.
    pub height: u32,
    /// Number of visible cells per row.
    pub width: u32,
}

/// The modes a key mapping applies in, as in Vim's `:map` family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MapMode {
    /// Normal mode. `:nmap`.
    Normal,
    /// Visual modes. `:xmap`.
    Visual,
    /// While an operator is pending. `:omap`.
    OperatorPending,
    /// Insert and Replace modes. `:imap`.
    Insert,
    /// The command line. `:cmap`.
    Command,
}

/// The contents of a register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Register {
    /// The text.
    pub text: String,
    /// How the text is pasted.
    pub kind: RegisterKind,
}

/// How a register's text is pasted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RegisterKind {
    /// Inline, at the cursor.
    Charwise,
    /// As whole lines.
    Linewise,
    /// As a rectangle.
    Blockwise,
}
