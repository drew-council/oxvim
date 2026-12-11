/**
 * Draft TypeScript surface for oxvim.
 *
 * This mirrors the Rust API in `crates/oxvim`.
 * The data types are what `tsify` will generate from serde structs in the WebAssembly crate.
 * The one deliberate difference from Rust is units:
 * every column and offset here counts UTF-16 code units, like JavaScript string indices.
 */

/** A location in the text. Both fields are zero-based. */
export interface Position {
  line: number;
  /** UTF-16 code units from the start of the line. */
  column: number;
}

/** A half-open range of UTF-16 offsets from the start of the text. */
export interface OffsetRange {
  from: number;
  to: number;
}

export type Mode =
  | "normal"
  | "insert"
  | "replace"
  | "visual"
  | "visual-line"
  | "visual-block";

export type Pending = "none" | "sequence" | "operator" | "character";

export type CursorShape = "block" | "bar" | "underline" | "hollow";

export type Clipboard = "system" | "primary";

export type MapMode =
  | "normal"
  | "visual"
  | "operator-pending"
  | "insert"
  | "command";

export interface Status {
  mode: Mode;
  pending: Pending;
  /** Keys typed so far for the current command, as Vim's `showcmd` shows them. */
  pendingKeys: string;
  count: number | null;
  register: string | null;
  /** The register a macro is being recorded into. */
  recording: string | null;
  temporaryNormal: boolean;
  cmdlineOpen: boolean;
  /** Normal mode with nothing pending and no prompt open. */
  idle: boolean;
}

export interface Selection {
  start: Position;
  /** Exclusive. */
  end: Position;
  /** Where to draw the cursor. */
  cursor: Position;
  reversed: boolean;
}

export interface Cmdline {
  kind: "command" | "search-forward" | "search-backward";
  /** `:`, `/`, or `?`. */
  prompt: string;
  text: string;
  /** UTF-16 offset of the cursor within `text`. */
  cursor: number;
}

/**
 * One replaced range, reported after it was applied.
 *
 * Edits in one event do not overlap and run from the end of the text toward the start,
 * so a host can apply them in order with no offset remapping.
 */
export interface Edit extends OffsetRange {
  /** The inserted text. Empty for a deletion. */
  text: string;
  start: Position;
  oldEnd: Position;
  newEnd: Position;
}

export interface ClipboardRequest {
  id: number;
  clipboard: Clipboard;
}

export type Event =
  | { type: "edited"; edits: Edit[] }
  | {
      type: "message";
      level: "info" | "warning" | "error";
      text: string;
      /** The Vim error number, such as 486 for E486. */
      code: number | null;
    }
  | { type: "bell" }
  | { type: "clipboard-write"; clipboard: Clipboard; text: string }
  | { type: "clipboard-request"; request: ClipboardRequest }
  | { type: "yanked"; ranges: OffsetRange[] }
  | { type: "scroll"; topLine: number }
  | {
      type: "command";
      /** The full command name: `write`, never `w`. */
      name: string;
      bang: boolean;
      /** Half-open line range, if one was given. */
      lines: { start: number; end: number } | null;
      args: string;
    };

export interface Feed {
  /** False when the key means nothing to Vim here and the host may use it. */
  handled: boolean;
  events: Event[];
  /** When set, call `timeout()` after this many milliseconds unless another key arrives. */
  timeoutMs: number | null;
}

export interface Options {
  tabSize: number;
  shiftWidth: number;
  expandTab: boolean;
  autoIndent: boolean;
  ignoreCase: boolean;
  smartCase: boolean;
  smartCaseFind: boolean;
  wrapScan: boolean;
  incSearch: boolean;
  hlSearch: boolean;
  gdefault: boolean;
  textWidth: number;
  wrap: boolean;
  lineBreak: boolean;
  wordCharacters: string;
  commentString: string | null;
  clipboard: "never" | "on-yank" | "always";
  mappingTimeoutMs: number | null;
}

export interface Config {
  options?: Partial<Options>;
  defaultMode?: "normal" | "insert";
}

export interface Viewport {
  topLine: number;
  height: number;
  width: number;
}

export interface Register {
  text: string;
  kind: "charwise" | "linewise" | "blockwise";
}

export interface LineSpan {
  line: number;
  /** Selected UTF-16 columns within the line. */
  from: number;
  to: number;
  /** The selection covers the line break. */
  newline: boolean;
}

export interface SearchMatch {
  start: Position;
  end: Position;
  current: boolean;
}

/** The subset of a DOM `KeyboardEvent` that key translation reads. */
export interface KeyboardEventLike {
  key: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
  isComposing?: boolean;
}

/**
 * Converts a keyboard event to Vim notation, such as `<C-w>`.
 *
 * Returns null for events that are not key presses on their own,
 * such as a bare modifier or a key pressed during IME composition.
 */
export function keyFromEvent(event: KeyboardEventLike): string | null;

/** A Vim editing session over one text. Every call is synchronous. */
export class Vim {
  constructor(config?: Config);

  /** Processes one key in Vim notation: `x`, `<Esc>`, `<C-w>`, `<lt>`. */
  feed(key: string): Feed;
  /** Processes a sequence such as `ciw<Esc>`. Throws on invalid notation. */
  feedKeys(keys: string): Feed;
  /** Inserts pasted text without interpreting it as commands. */
  paste(text: string): Feed;
  /** Resolves an ambiguous mapping after `Feed.timeoutMs` has elapsed. */
  timeout(): Feed;
  /** Answers a `clipboard-request` event. Pass null if the clipboard is unavailable. */
  provideClipboard(request: ClipboardRequest, text: string | null): Feed;
  /** Runs one Ex command line, without the leading colon. */
  execute(command: string): Feed;

  /** Replaces the whole text and starts a new editing session. */
  load(text: string): void;
  /** Applies an edit made outside the engine. Offsets are UTF-16. */
  replaceRange(from: number, to: number, text: string): void;
  setCursor(position: Position): void;
  setSelection(anchor: Position, cursor: Position): void;
  setMode(mode: Mode): void;
  setViewport(viewport: Viewport): void;
  readonly options: Options;
  setOptions(options: Partial<Options>): void;
  map(mode: MapMode, lhs: string, rhs: string, remap?: boolean): void;
  unmap(mode: MapMode, lhs: string): boolean;
  /** Declares an Ex command the host implements. It arrives as a `command` event. */
  registerCommand(name: string): void;
  register(name: string): Register | null;
  setRegister(name: string, register: Register): boolean;

  /** The whole text. Copies across the WebAssembly boundary; cache by `version`. */
  readonly text: string;
  /** Increases every time the text changes. */
  readonly version: number;
  readonly lineCount: number;
  line(line: number): string | null;
  /** Lines in the half-open range, without their newlines. */
  lines(start: number, end: number): string[];
  readonly cursor: Position;
  readonly selections: Selection[];
  readonly mode: Mode;
  readonly status: Status;
  readonly cmdline: Cmdline | null;
  readonly cursorShape: CursorShape;

  /** The display cell of a position: tabs expand and wide characters take two. */
  cell(position: Position): number;
  selectionSpans(startLine: number, endLine: number): LineSpan[];
  searchMatches(startLine: number, endLine: number): SearchMatch[];

  /** Releases the WebAssembly memory. */
  free(): void;
  [Symbol.dispose](): void;
}
