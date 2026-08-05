# Archive password recovery

A fast, multithreaded tool for recovering forgotten passwords on your **own** archives (ZIP / RAR / 7z) and unpacking them. Written in Rust, with both an `egui` GUI and a CLI.

Meant for archives you own or are authorized to test. Don't point it at files you have no right to open.

## What it does

Passwords from a wordlist are split into chunks and tried across worker threads. As soon as one thread hits the right password the rest stop, so you don't burn CPU on an already-solved archive. Batch mode takes a folder and works through the archives one by one, and on success the archive is extracted next to the original. ZIP, RAR (via `unrar`) and 7z are supported. Thread count defaults to the number of CPU cores.

## Build & run

```bash
cargo build --release
cargo run --release       # no arguments -> GUI
```

In the GUI: pick a folder of archives, pick a wordlist, set the thread count, hit **Start**.

Pass any argument and it switches to CLI mode:

```bash
archive-bruteforcer \
  --archives  ./archives \
  --passwords ./wordlist.txt \
  --output    ./extracted \
  --threads   8            # optional, defaults to CPU count
  # --no-delete            # keep the archive after a successful extract
```

## Requirements

- Rust 1.75+
- Windows 10+ is the primary target
- For RAR: `unrar.dll` on PATH or next to the executable

## Stack

`eframe`/`egui` for the GUI, `clap` for the CLI, `rfd` for native file dialogs, `zip` + `unrar` + `sevenz-rust` for the archive backends, `rayon`/`crossbeam` for parallelism.

## License

MIT — see [LICENSE](LICENSE).
