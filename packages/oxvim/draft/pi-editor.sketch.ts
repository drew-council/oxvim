// API sketch: the editor component of a terminal coding agent.
//
// Modeled on pi-neovim-editor, which implements pi's `EditorComponent`.
// It type-checks against the draft declarations but cannot run until the bindings exist.

import { type Feed, Vim } from "./oxvim";

/** The slice of pi's editor interface this sketch implements. */
interface EditorComponent {
  getText(): string;
  setText(text: string): void;
  handleInput(data: string): void;
  render(width: number): string[];
  onSubmit?: (text: string) => void;
  onChange?: (text: string) => void;
}

// Stand-ins for host code that exists today.
declare function toVimNotation(data: string): string | null;
declare function isBracketedPaste(data: string): string | null;
declare function notify(level: "info" | "warning" | "error", text: string): void;
declare function styleLine(
  line: string,
  selected: { from: number; to: number } | null,
  cursorColumn: number | null,
): string;

export class OxvimEditor implements EditorComponent {
  onSubmit?: (text: string) => void;
  onChange?: (text: string) => void;

  private vim = new Vim({ defaultMode: "insert", options: { expandTab: true, tabSize: 2 } });
  private timer: ReturnType<typeof setTimeout> | null = null;

  constructor() {
    this.vim.registerCommand("PiSubmit");
    // Enter submits from idle Normal mode. Everywhere else it is Vim's.
    this.vim.map("normal", "<CR>", "<Cmd>PiSubmit<CR>");
  }

  // Synchronous, so there is no cached snapshot to go stale.
  getText(): string {
    return this.vim.text;
  }

  setText(text: string): void {
    this.vim.load(text);
  }

  handleInput(data: string): void {
    const pasted = isBracketedPaste(data);
    if (pasted !== null) {
      this.apply(this.vim.paste(pasted));
      return;
    }
    const key = toVimNotation(data);
    if (key === null) return;
    const feed = this.vim.feed(key);
    if (!feed.handled) {
      // Not a Vim key in this state. Pi's own keybindings get it.
      return;
    }
    this.apply(feed);
  }

  private apply(feed: Feed): void {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer =
      feed.timeoutMs === null
        ? null
        : setTimeout(() => this.apply(this.vim.timeout()), feed.timeoutMs);

    for (const event of feed.events) {
      switch (event.type) {
        case "edited":
          this.onChange?.(this.vim.text);
          break;
        case "command":
          if (event.name === "PiSubmit" || event.name === "write") {
            this.onSubmit?.(this.vim.text);
          }
          break;
        case "message":
          notify(event.level, event.text);
          break;
        case "clipboard-request":
          // No system clipboard in this host. The engine falls back to its own registers.
          this.apply(this.vim.provideClipboard(event.request, null));
          break;
      }
    }
  }

  // Draws from text instead of from a Neovim screen grid.
  render(_width: number): string[] {
    const vim = this.vim;
    const count = vim.lineCount;
    const spans = vim.selectionSpans(0, count);
    const cursor = vim.cursor;
    const rows = vim.lines(0, count).map((line, index) => {
      const span = spans.find((candidate) => candidate.line === index) ?? null;
      return styleLine(line, span, index === cursor.line ? cursor.column : null);
    });

    const cmdline = vim.cmdline;
    const status = vim.status;
    rows.push(
      cmdline !== null
        ? cmdline.prompt + cmdline.text
        : `-- ${status.mode.toUpperCase()} -- ${status.pendingKeys}`,
    );
    return rows;
  }
}
