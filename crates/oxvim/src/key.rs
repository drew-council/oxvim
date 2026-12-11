//! Key input.

use std::fmt;
use std::ops::{BitOr, BitOrAssign};
use std::str::FromStr;

/// A single key press.
///
/// Printable keys carry the character they produce,
/// so `Shift` is already folded in: `A` is `Key::char('A')`, never `Shift` + `a`.
/// [`Key::new`] drops [`Modifiers::SHIFT`] from character keys to keep that rule.
///
/// Keys parse from and format to Vim notation:
///
/// ```no_run
/// use oxvim::Key;
///
/// let key: Key = "<C-w>".parse()?;
/// assert_eq!(key, Key::ctrl('w'));
/// assert_eq!(key.to_string(), "<C-w>");
/// # Ok::<(), oxvim::KeyParseError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    code: KeyCode,
    mods: Modifiers,
}

impl Key {
    /// The Escape key.
    pub const ESCAPE: Key = Key {
        code: KeyCode::Escape,
        mods: Modifiers::NONE,
    };
    /// The Enter key.
    pub const ENTER: Key = Key {
        code: KeyCode::Enter,
        mods: Modifiers::NONE,
    };
    /// The Backspace key.
    pub const BACKSPACE: Key = Key {
        code: KeyCode::Backspace,
        mods: Modifiers::NONE,
    };
    /// The Tab key.
    pub const TAB: Key = Key {
        code: KeyCode::Tab,
        mods: Modifiers::NONE,
    };

    /// Builds a key, normalizing modifiers.
    pub fn new(code: KeyCode, mods: Modifiers) -> Self {
        todo!()
    }

    /// A printable character with no modifiers.
    pub fn char(c: char) -> Self {
        todo!()
    }

    /// `Ctrl` plus a character, such as `<C-w>`.
    pub fn ctrl(c: char) -> Self {
        todo!()
    }

    /// `Alt` plus a character, such as `<M-x>`.
    pub fn alt(c: char) -> Self {
        todo!()
    }

    /// The key without its modifiers.
    pub fn code(self) -> KeyCode {
        self.code
    }

    /// The modifiers held with the key.
    pub fn mods(self) -> Modifiers {
        self.mods
    }

    /// Parses a sequence in Vim notation, such as `ciw<C-r>0<Esc>`.
    ///
    /// A literal `<` is written `<lt>`.
    pub fn parse_sequence(keys: &str) -> Result<Vec<Key>, KeyParseError> {
        todo!()
    }
}

/// Parses one key in Vim notation: `x`, `<Esc>`, `<C-w>`, `<S-Tab>`, `<lt>`.
impl FromStr for Key {
    type Err = KeyParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

/// Formats the key in Vim notation.
impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// A key without modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum KeyCode {
    /// A printable character, including space.
    Char(char),
    /// Enter or Return.
    Enter,
    /// Escape.
    Escape,
    /// Backspace.
    Backspace,
    /// Tab. Back-tab is `Tab` with [`Modifiers::SHIFT`].
    Tab,
    /// Forward delete.
    Delete,
    /// Insert.
    Insert,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// A function key, `F(1)` through `F(35)`.
    F(u8),
}

/// A set of modifier keys.
///
/// Combine with `|`: `Modifiers::CTRL | Modifiers::ALT`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers(u8);

impl Modifiers {
    /// No modifiers.
    pub const NONE: Modifiers = Modifiers(0);
    /// Shift. Only meaningful on non-character keys.
    pub const SHIFT: Modifiers = Modifiers(1);
    /// Control.
    pub const CTRL: Modifiers = Modifiers(1 << 1);
    /// Alt, Option, or Meta.
    pub const ALT: Modifiers = Modifiers(1 << 2);
    /// Super, Command, or the Windows key.
    pub const SUPER: Modifiers = Modifiers(1 << 3);

    /// Whether every modifier in `other` is set.
    pub const fn contains(self, other: Modifiers) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether no modifier is set.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl BitOr for Modifiers {
    type Output = Modifiers;

    fn bitor(self, rhs: Modifiers) -> Modifiers {
        Modifiers(self.0 | rhs.0)
    }
}

impl BitOrAssign for Modifiers {
    fn bitor_assign(&mut self, rhs: Modifiers) {
        self.0 |= rhs.0;
    }
}

/// A key notation string that could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyParseError {
    offset: usize,
    reason: &'static str,
}

impl KeyParseError {
    /// Byte offset of the first unparsable character.
    pub fn offset(&self) -> usize {
        self.offset
    }
}

impl fmt::Display for KeyParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid key notation at byte {}: {}",
            self.offset, self.reason
        )
    }
}

impl std::error::Error for KeyParseError {}
