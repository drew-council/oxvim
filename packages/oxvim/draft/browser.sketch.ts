// API sketch: a browser editor that keeps its own document model.
//
// The host mirrors the engine's edits into its own buffer,
// which is how a CodeMirror or Monaco integration would work.
// It type-checks against the draft declarations but cannot run until the bindings exist.

import { type Edit, type Feed, keyFromEvent, Vim } from "./oxvim";

/** Stand-in for the host's own document, addressed by UTF-16 offsets. */
interface HostDocument {
  replace(from: number, to: number, text: string): void;
  onExternalChange(listener: (from: number, to: number, text: string) => void): void;
}

declare const hostDocument: HostDocument;
declare function redraw(vim: Vim): void;
declare function flash(ranges: { from: number; to: number }[]): void;
declare function scrollTo(topLine: number): void;
declare function save(): void;

export function attach(element: HTMLElement, initialText: string): Vim {
  const vim = new Vim({ options: { clipboard: "always" } });
  vim.load(initialText);

  let timer: number | null = null;

  const mirror = (edits: Edit[]) => {
    // Edits arrive end-first, so applying them in order needs no remapping.
    for (const edit of edits) hostDocument.replace(edit.from, edit.to, edit.text);
  };

  const apply = (feed: Feed) => {
    if (timer !== null) window.clearTimeout(timer);
    timer =
      feed.timeoutMs === null
        ? null
        : window.setTimeout(() => apply(vim.timeout()), feed.timeoutMs);

    for (const event of feed.events) {
      switch (event.type) {
        case "edited":
          mirror(event.edits);
          break;
        case "clipboard-write":
          void navigator.clipboard.writeText(event.text);
          break;
        case "clipboard-request":
          // The browser clipboard is async.
          // The engine queues any keys typed meanwhile and runs them after the answer.
          navigator.clipboard.readText().then(
            (text) => apply(vim.provideClipboard(event.request, text)),
            () => apply(vim.provideClipboard(event.request, null)),
          );
          break;
        case "yanked":
          flash(event.ranges);
          break;
        case "scroll":
          scrollTo(event.topLine);
          break;
        case "command":
          if (event.name === "write") save();
          break;
      }
    }
    redraw(vim);
  };

  element.addEventListener("keydown", (event) => {
    const key = keyFromEvent(event);
    if (key === null) return;
    const feed = vim.feed(key);
    if (!feed.handled) return; // Let the browser have it.
    event.preventDefault();
    apply(feed);
  });

  element.addEventListener("paste", (event) => {
    const text = event.clipboardData?.getData("text/plain");
    if (text === undefined || text === "") return;
    event.preventDefault();
    apply(vim.paste(text));
  });

  // Edits from elsewhere, such as a formatter or a collaborator, go the other way.
  hostDocument.onExternalChange((from, to, text) => {
    vim.replaceRange(from, to, text);
    redraw(vim);
  });

  return vim;
}
