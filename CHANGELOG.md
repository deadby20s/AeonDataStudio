# Changelog

## 0.4.1 alpha — 2026-12-23

A maintenance release: an up-to-date stack, and a fix for tokenized exports with Hugging Face
tokenizers. Installed copies of 0.4.0 can update from inside the app.

### Changed
- Updated the whole stack: Tauri 2.13, DuckDB 2.0.1, SQLite 3.55 (`rusqlite` 0.44),
  Hugging Face `tokenizers` 1.0, `parquet`/`arrow` 60.2 and all smaller dependencies. The new
  `tokenizers` gives the same token ids as before. `tokenizer.json` files in the new 2.0
  format also load.

### Fixed
- With a Hugging Face tokenizer, a special token written literally in a document (such as
  `<|endoftext|>`, `</s>` or `[SEP]`) was exported as the real special token, adding false
  document boundaries. It is now tokenized as text. tiktoken encodings were not affected.

## 0.4.0 alpha — 2026-11-18

Nicer to use: pick plugins from a list, score now and choose thresholds later, pay the model
once. A new look and logo. The first version installed copies of 0.3.0 can update to from inside
the app.

### Added
- **Plugin picker**: a Plugin step lists the installed plugins and shows each plugin's options
  as fields, with its defaults as placeholders.
- **Score instead of drop**: an LLM quality score step can keep every document and save the
  score in its metadata (Mode → Keep all, save the score). Plugins can save fields the same way
  (`"tags"` in their answer). A new SQL snippet, Score histogram, helps choose the threshold.
- **Saved model answers**: LLM steps save answers in the workspace (`cache/llm.sqlite`) and
  reuse them for the same model, prompt and document, so previews and re-runs don't pay twice.

### Changed
- Dual-licensed: AeonDataStudio is now available under the MIT license **or** the Apache
  License 2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`). Apache-2.0 adds an explicit
  patent grant. Earlier releases stay MIT.
- The standalone CLI downloads on the release page are now named `aeon-cli-<platform>`, so they
  aren't mistaken for the app installer (`AeonDataStudio_…-setup.exe`).
- Double-clicking `aeon` on Windows no longer flashes a console window that closes at once: it
  explains that it is the command-line tool, says where the app installer is, and waits for
  Enter.
- New look:
  - depth and gloss: a soft accent glow, a frosted sidebar, cards with a sheen and shadows;
  - one consistent control system: all buttons, inputs and selects are the same height, and
    buttons no longer wrap or stretch;
  - gradient primary buttons, a clearer active page in the sidebar, and refreshed tables,
    badges and progress bars. It works with every theme, including custom ones.
- New logo: data layers narrowing into one clean drop. In the app it takes the theme's
  colors; the app icons for every platform are regenerated from it (`branding/`).
- For developers: debug builds no longer keep debug info for dependencies, and the app library
  is built for desktop only; `target/` stays about 5 times smaller and builds are faster.

## 0.3.0 alpha — 2026-11-17

Use the studio from scripts, servers and AI assistants. Extend it with plugins and
language models. Pick your colors.

### Added
- **`aeon` command-line tool**, installed with the app: import, browse, preview, run, report,
  export and SQL without the window. It works on the same workspaces as the app and takes pipelines by name, as a
  `.toml` file, or as `preset:<id>`.
- **Local HTTP API**: JSON over HTTP on 127.0.0.1 with a bearer token, from `aeon serve` or
  from the app (Settings → Local API). Jobs started through the app's API show up on the Jobs
  page.
- **MCP server** (`aeon mcp`): lets Claude Desktop, Claude Code and other MCP clients explore
  datasets, try pipelines, start runs and check what was removed. Its tools never delete
  anything.
- **Plugins**: a Plugin step runs a program from the workspace's `plugins/` folder on each
  document (JSON lines over stdin/stdout). The program can keep, drop or rewrite the document.
  Examples: a word-list filter, plus fastText and FineWeb-Edu classifier templates.
- **Language-model steps** for any OpenAI-compatible server (Ollama, llama.cpp, LM Studio,
  vLLM, hosted APIs):
  - LLM quality score drops documents a model scores low, as in FineWeb-Edu.
  - LLM rewrite replaces each document with the model's answer.
  - API keys come from an environment variable and are never saved.
  - Requests are retried, and you choose what happens when one still fails.
- **Data recipes**: ready-made LLM pipelines for educational-quality filtering, WRAP-style
  rephrasing, synthetic Q&A and summaries.
- **SQL editor**:
  - Syntax highlighting.
  - Live checking: DuckDB parses and binds the query while you type, without running it, and
    the editor underlines the error.
  - A snippets menu with 19 queries for pretraining data: length statistics, duplicate texts,
    leftover HTML, top domains, removals per rule, and more.
  - Tab indents.
- **Themes**: System, Light, Dark, Midnight, Forest, Ember, Paper and High contrast, plus custom
  themes with a color editor. Themes can be shared as JSON.

### Changed
- The engine moved into its own crate (`aeon-core`), shared by the app, the CLI, the API and
  the MCP server.
- A step that calls a plugin or a model and fails stops the run with that error. It used to
  crash the job.

## 0.2.0 alpha — 2026-11-17

Installers for all three systems, Common Crawl import, published filter presets, and SQL.

### Added
- Pipeline presets when creating a pipeline: Gopher-style, FineWeb-style, C4-style, Minimal.
- C4 filter (C4's line and document rules) and FineWeb filter (FineWeb's quality rules).
- Better HTML extraction: skips blocks named like menus, sidebars, cookie banners and "related"
  lists, and blocks that are mostly links.
- Installers for Windows, macOS (Apple silicon and Intel) and Linux, built by GitHub Actions;
  CI runs tests and lints on every change.
- Signed in-app updates (Settings → Updates), once the release signing key is set up.
- Import HTML pages and WARC web archives (Common Crawl) with main-text extraction.
- Mask personal information: emails, phone numbers, IP addresses, card numbers.
- SQL page: DuckDB queries over datasets and removed-document logs.
- Export to any folder.
- Cancel a running preview.
- Demo dataset with planted problems, and a log file (Settings → Open log folder).
- Issue templates for bug reports and feature requests.

### Measured
- 2 million documents through the full template with exact and near dedup on a GitHub
  runner: 6.9 minutes, 148 MB peak memory; dedup found the planted 5% exact and 5% near copies.

## 0.1.0 alpha — 2026-11-15

First usable version: the full path from raw files to training-ready shards.

### Data
- Workspaces: a folder holding datasets, pipelines, runs and exports, with a SQLite catalog.
- Import JSONL/NDJSON, JSON arrays, plain text/Markdown (per file, line or paragraph), CSV/TSV
  and Parquet, with `.gz`/`.zst` decompression and recursive folders. Bad records are skipped
  and reported; a preview shows a file's fields and picks the text field.
- Datasets stored as ZSTD Parquet with stats (counts, length range, length histogram) and a
  document browser with paging and time-bounded search.

### Cleaning
- Pipelines of steps saved as TOML: Unicode normalization, character cleanup (mojibake repair,
  invisible characters), whitespace normalization; length, language (whatlang), character
  ratio, Gopher word-quality and repetition filters, blocklist; exact and MinHash LSH
  near-duplicate removal (keeps the first copy, on-disk index).
- Preview on a sample spread across the dataset; runs as background jobs that create a new
  dataset and log every removed document with its step, rule and reason.
- Runs page with per-step funnel; Inspector with removed samples by reason, duplicate pairs and
  before/after diffs.

### Output
- Mix datasets with per-dataset weights and a seeded external shuffle.
- Export JSONL (optionally gzip/zstd), Parquet, or tokenized `uint16`/`uint32` shards with
  document offsets, using tiktoken encodings or a Hugging Face `tokenizer.json`. Every export
  has a manifest with lineage and SHA-256 checksums.

### App
- Background jobs with progress, cancellation and links to results; nothing half-written is
  left behind on cancel, failure or crash.
- Light and dark themes; app icon; content security policy.
