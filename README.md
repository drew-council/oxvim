# oxvim

An embeddable, UI-agnostic Vim editing engine for Rust, with TypeScript bindings planned.

The host owns rendering and feeds keys in.
The engine owns the text, undo history, registers, and modal state,
and reports what changed.
It has no UI, I/O, clock, or thread dependencies.

oxvim is a port of the Vim emulation in the [Zed editor](https://github.com/zed-industries/zed).
See [NOTICE](NOTICE) for provenance.

## Status

Pre-release. The public API in `crates/oxvim` is a draft with stub bodies.

## Layout

- `crates/oxvim`: the engine.
- `packages/oxvim/draft`: draft TypeScript declarations and host sketches.

## Development

This project uses Nix and direnv for a reproducible development environment.
Run `direnv allow` to activate the development shell and `nix fmt` to format the repository.

## License

GPL-3.0-or-later. See [LICENSE-GPL](LICENSE-GPL).
