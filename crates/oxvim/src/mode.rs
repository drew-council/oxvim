//! Modal state the host shows to the user.

/// The editing mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Mode {
    /// Normal mode.
    #[default]
    Normal,
    /// Insert mode.
    Insert,
    /// Replace mode, entered with `R`.
    Replace,
    /// Characterwise Visual mode, entered with `v`.
    Visual,
    /// Linewise Visual mode, entered with `V`.
    VisualLine,
    /// Blockwise Visual mode, entered with `<C-v>`.
    VisualBlock,
}

impl Mode {
    /// Whether this is one of the three Visual modes.
    pub fn is_visual(self) -> bool {
        matches!(self, Mode::Visual | Mode::VisualLine | Mode::VisualBlock)
    }
}

/// What the engine is waiting for before it can run a command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Pending {
    /// Nothing. The next key starts a new command.
    #[default]
    None,
    /// A count, a register prefix, or part of a multi-key command such as `g`.
    Sequence,
    /// An operator such as `d` is waiting for a motion or text object.
    Operator,
    /// A command such as `f`, `r`, or `m` is waiting for one character.
    Character,
}

/// A snapshot of everything a status line shows.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Status {
    /// The editing mode.
    pub mode: Mode,
    /// What the engine is waiting for.
    pub pending: Pending,
    /// The keys typed so far for the current command, as Vim's `showcmd` displays them.
    pub pending_keys: String,
    /// The count typed so far.
    pub count: Option<u32>,
    /// The register selected with `"` for the current command.
    pub register: Option<char>,
    /// The register a macro is being recorded into.
    pub recording: Option<char>,
    /// Whether Normal mode is temporary, entered from Insert mode with `<C-o>`.
    pub temporary_normal: bool,
    /// Whether a command line or search prompt is open.
    pub cmdline_open: bool,
}

impl Status {
    /// Whether the engine is in Normal mode with nothing pending and no prompt open.
    ///
    /// Hosts use this to decide when a key such as Escape or Enter is theirs to handle.
    pub fn is_idle(&self) -> bool {
        self.mode == Mode::Normal
            && self.pending == Pending::None
            && !self.temporary_normal
            && !self.cmdline_open
    }
}

/// The shape to draw the cursor in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CursorShape {
    /// A full cell. Normal and Visual modes.
    Block,
    /// A thin bar before the cell. Insert mode.
    Bar,
    /// A line under the cell. Replace mode and pending operators.
    Underline,
    /// An outlined cell, for an unfocused editor.
    Hollow,
}

/// The open command line or search prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cmdline {
    /// What the prompt is for.
    pub kind: CmdlineKind,
    /// The text typed so far, without the prompt character.
    pub text: String,
    /// Byte offset of the cursor within `text`.
    pub cursor: u32,
}

/// What a command line prompt is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CmdlineKind {
    /// An Ex command, opened with `:`.
    Command,
    /// A forward search, opened with `/`.
    SearchForward,
    /// A backward search, opened with `?`.
    SearchBackward,
}

impl CmdlineKind {
    /// The character Vim shows in front of the prompt.
    pub fn prompt(self) -> char {
        match self {
            CmdlineKind::Command => ':',
            CmdlineKind::SearchForward => '/',
            CmdlineKind::SearchBackward => '?',
        }
    }
}
