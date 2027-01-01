# Winc LaTeX Enhanced

**English** | [简体中文](./README.zh-CN.md)

[Latest release](https://github.com/MovingGuy/Winc-LaTeX-Enhanced/releases/latest) · [LaTeX feature guide](./source/latex-enhanced/README.md) · [Upstream Winc documentation](./source/README.md)

Winc LaTeX Enhanced is an unofficial enhanced build of [Winc](https://winc.si) 0.4.0 focused on LaTeX. It keeps the official `winc.latex` plugin (tested with 1.3.0) and adds features that the plugin protocol cannot provide: project-defined compile recipes, recipe selection inside the native PDF preview, isolated multi-step builds, and bidirectional SyncTeX navigation.

> This is not an official Winc release. Project tools approved by the user run as normal processes without a system sandbox. See [LICENSE](./LICENSE) and [NOTICE](./NOTICE).

![Winc LaTeX Enhanced split preview](./verification/latex-example.png)

## Highlights

- **Compile recipe selection** — choose the default `Winc` behavior, `latexmk`, `pdfLaTeX`, `XeLaTeX`, `LuaLaTeX`, or your own named recipes from the preview's `Winc ▾` menu.
- **Safe multi-step recipes** — every build runs in an isolated temporary directory. The PDF, SyncTeX data and logs are published only after all steps succeed; the last good PDF is kept on failure. A project file (`.winc/latex.json`) defines `outDir`, `autoBuild`, custom tools and recipes.
- **Explicit approval** — a recipe must be approved from a dialog that shows the resolved project, root file, output directory, executables, argument templates and step order. Any change to those bindings asks for approval again.
- **PDF preview source location** — `Locate cursor in PDF` implements forward SyncTeX, including rotated pages. `Ctrl+click` (⌘-click on macOS) in the preview jumps back to the corresponding source line.
- **Preview controls** — preview color schemes (Follow Winc, Original, Dark, Nord, Sepia, Solarized, custom colors), fit width/page, brightness, invert, figure-color preservation and reading-position retention across rebuilds.
- **Official plugin compatibility** — the existing `winc.latex` plugin keeps its build, watch and clean commands and its `texlab` language server declaration. Original commands still target the current file; its watch mode and output location are unchanged.
- **LSP** — `texlab` diagnostics and language features work through the official plugin manifest when `texlab` is on `PATH`.

## Release assets (v0.4.0)

- `Winc-LaTeX-Enhanced-0.4.0-windows-x86_64.zip` — `winc.exe` and `winc-pty.exe` for Windows x64 (GNU/MinGW build, static CRT, unsigned; no embedded icon/version resource).
- `Winc-LaTeX-Enhanced-0.4.0-linux-x86_64.zip` — `winc` and `winc-pty` for Linux x86_64 (glibc 2.39 or newer, X11 or Wayland).
- `winc.latex-1.3.0.zip` — unmodified official `winc.latex` plugin (MIT) for manual installation.
- `SHA256SUMS.txt` — SHA-256 checksums for the release assets.

The repository contains the full source and documentation. Large executable binaries and build outputs are distributed as release assets rather than Git blobs.

## Requirements

| Component | Needed for | Notes |
| --- | --- | --- |
| Windows 10/11 x64 or Linux x86_64 | running the prebuilt app | macOS builds from source |
| TeX Live or MiKTeX | compiling | `pdflatex`, `xelatex`, `lualatex`, `bibtex`/`biber` as needed |
| `latexmk` (and Perl) | official plugin build/watch; built-in recipe tools | TeX Live's Perl is enough on Windows |
| `synctex` | source ↔ PDF navigation | shipped with TeX Live/MiKTeX |
| `poppler-utils` | Linux PDF preview | `pdfinfo`, `pdftoppm` on Linux |
| `texlab` (optional) | LaTeX LSP | install with `cargo install --locked texlab` or from texlab releases |
| Windows.Data.Pdf | Windows PDF preview | built into Windows |

Keep `winc` (or `winc.exe`) and `winc-pty` (or `winc-pty.exe`) in the same directory. No Python, Node.js or WebView is required at runtime.

## Installation and first run

1. Download the latest release and extract it. On Windows, for example, extract to `D:\winc`.
2. Make sure TeX tools are on `PATH`; add the directory containing `texlab.exe` to the user `PATH` if you want LSP. Restart Winc after changing `PATH`.
3. Install or keep the official `winc.latex` 1.3.0 plugin. You can use Winc's plugin manager or install the release's `winc.latex-1.3.0.zip`. Enable it and accept the trust prompt.
4. Launch the enhanced app with a project folder, for example `D:\winc\winc.exe D:\path\to\your-project`, then open the main `.tex` file and switch to split preview.

On first run Winc may share the existing Winc settings, installed plugins and recent projects. Close other Winc processes before starting the enhanced build. To remove the enhancement, exit and launch the original Winc; project `.winc/latex.json` files can remain.

### Linux

```sh
unzip Winc-LaTeX-Enhanced-0.4.0-linux-x86_64.zip -d Winc-LaTeX-Enhanced
cd Winc-LaTeX-Enhanced
chmod +x winc winc-pty
./winc ./path/to/your-project   # or the example in the source checkout: source/latex-enhanced/example
```

### Windows

```powershell
D:\winc\winc.exe D:\path\to\your-project
# or the example from a source checkout:
D:\winc\winc.exe D:\path\to\repo\source\latex-enhanced\example
```

## Using a LaTeX project

Open the **project folder**, not just a single file, so Winc can read `.winc/latex.json`, then open the main `.tex` file and switch to split preview.

### Select a compile recipe

1. Click `Winc ▾` at the top right of the preview. The menu contains `Build now`, `Cancel build`, `Locate cursor in PDF`, the built-in engine choices, and the project's named recipes.
2. Pick a recipe (for example `Two passes` in the bundled example, or a `pdfLaTeX x2` recipe). The first use shows the approval dialog. Check the root file, output path, executable paths and arguments, then choose **Run**.
3. The build writes the PDF, `.synctex.gz`, `.log` and `.winc.log` to `outDir` (for example `build/`). If any step fails, the previous successful PDF and SyncTeX data are kept.

The same recipe can run again on save when `autoBuild` is enabled. A saved approval remains valid until the project, root file, output location, executable or arguments change. If the official plugin is watching the same main file, the preview prefers the plugin's output; stop that watch with `Ctrl+C` before switching to an enhanced recipe.

### Locate source in the PDF and jump back

- **Source → PDF:** place the cursor on a source line and choose **Locate cursor in PDF** from the `Winc ▾` menu. The preview scrolls to the matching page and highlights the region (works for rotated pages too).
- **PDF → source:** `Ctrl+click` (⌘-click on macOS) a page region in the preview; Winc switches to split view and places the cursor on the matching source line. This works in preview-only view as well.

### Preview controls

Hover the lower-right corner of the preview for fit-width/page controls and the color-scheme selector (Follow Winc, Original, Dark, Nord, Sepia, Solarized, Custom colors). The top-right `Winc ▾` menu also exposes build and locate actions. Preview options and reading position are remembered per project.

### Project configuration: `.winc/latex.json`

```json
{
  "outDir": "build",
  "autoBuild": true,
  "tools": [
    {
      "name": "pdflatex-pass",
      "command": "pdflatex",
      "args": [
        "-interaction=nonstopmode",
        "-file-line-error",
        "-no-shell-escape",
        "-synctex=1",
        "-output-directory=%OUTDIR%",
        "%DOC%"
      ]
    }
  ],
  "recipes": [
    { "name": "pdfLaTeX x2", "tools": ["pdflatex-pass", "pdfLaTeX"] }
  ]
}
```

`outDir` is relative to the main TeX file's directory (no `..` or absolute paths). Tool `command` values are resolved through `PATH` and are started directly without a shell; `args` are strings. Supported placeholders are `%DOC%` (main file), `%DOCFILE%` (file name), `%DIR%` (project working directory) and `%OUTDIR%` (isolated temporary output directory). Custom tools must write their output to `%OUTDIR%` and enable SyncTeX (`-synctex=1`). Built-in engine tools can be mixed with custom steps. The complete reference is in [RECIPES.md](./source/latex-enhanced/RECIPES.md).

## Official plugin and LSP

The official `winc.latex` plugin contributes **Build PDF**, **Watch and Recompile** and **Clean Auxiliary Files**. Its `Build PDF` runs `latexmk` and writes to the plugin's configured output directory (project root by default); the enhanced recipe writes to its own `outDir`. Both are useful, but their outputs are separate.

For `texlab`, put `texlab.exe` (Windows) or `texlab` (Linux/macOS) on `PATH`, enable language servers in Winc settings, then open the TeX source in source or split view. If no server is running, use the LaTeX language-server item in the status bar and choose **Start Language Server**. Preview-only mode shows the rendered document rather than source, so the language server is unavailable there.

## Build from source

Requirements: Rust 1.99.1 as pinned in `rust-toolchain.toml`, plus the platform C/C++ toolchain (MSVC on Windows, Xcode CLT on macOS, gcc/clang on Linux). See the [upstream build notes](./source/README.md) and [upstream release process](./source/release/README.md).

```sh
cd source
cargo build --locked --release -p winc -p winc-pty
# Linux/macOS: ./target/release/winc ./latex-enhanced/example
# Windows MSVC: .\target\release\winc.exe .\latex-enhanced\example
```

The v0.4.0 Windows release was built with the GNU toolchain instead:

```sh
rustup toolchain install 1.99.1 --profile minimal --component rustfmt,clippy
rustup target add x86_64-pc-windows-gnu --toolchain 1.99.1
# requires MinGW-w64 gcc on PATH; RUSTFLAGS sets the static CRT
RUSTFLAGS="-C target-feature=+crt-static" cargo +1.99.1-x86_64-pc-windows-gnu build --locked --release -p winc -p winc-pty --target x86_64-pc-windows-gnu
```

Build outputs are in `source/target/x86_64-pc-windows-gnu/release/`. The GNU build does not embed the Windows icon or version resource. See [DEVELOPMENT.md](./source/latex-enhanced/DEVELOPMENT.md) for validation commands.

## Repository layout

- `source/` — complete Winc 0.4.0 source with the LaTeX enhancements
- `source/latex-enhanced/` — feature documentation, audit, test report and example project
- `verification/` — verification logs and screenshots from the source package
- `changes.bundle`, `Winc-LaTeX-Enhanced.patch`, `COMMITS.txt` — enhancement history relative to baseline `7a1504cc5889ed073f94dbcb3edd17fbac2dbf90`
- `SHA256SUMS` — checksum manifest for the original full source package (the GitHub source archive omits ignored binaries/build output)

See the [LaTeX feature guide](./source/latex-enhanced/README.md) (Chinese), [RECIPES.md](./source/latex-enhanced/RECIPES.md), [SYNCTEX.md](./source/latex-enhanced/SYNCTEX.md), [PREVIEW.md](./source/latex-enhanced/PREVIEW.md), [AUDIT.md](./source/latex-enhanced/AUDIT.md) and [TEST-REPORT.md](./source/latex-enhanced/TEST-REPORT.md).

## Verification status

- Verified in the Windows GUI with TeX Live 2024: project recipe selection and first-run approval, `pdfLaTeX x2` build into `build/`, auto-build after restart, the official plugin's `Build PDF` and watch mode, forward SyncTeX (lines 150 and 163) and inverse `Ctrl+click` (PDF heading → source line 164), and `texlab` 4.3.2 diagnostics.
- The five ignored LaTeX integration tests on Windows: 3 `winc-app` tests passed; 2 `winc-editor` tests failed — `real_latex_recipes_keep_last_good_pair` (LuaLaTeX reported `no writeable cache path` with a redirected TEMP) and `real_latex_sync_round_trip` (Windows.Data.Pdf returned `Access denied` for a temp path containing spaces). These two paths are known unresolved limitations, not verified by the GUI checks above.
- The upstream [TEST-REPORT.md](./source/latex-enhanced/TEST-REPORT.md) records the Linux test results from the source package; the full suite was not re-run on Windows for this release. The Linux binaries were not re-executed during the Windows verification session.

## Relationship to LaTeX Workshop

LaTeX Workshop 10.20.1 offers about 46 commands and 192 settings. This project targets the two core workflows: **choosing how a project is compiled** and **moving between PDF preview and source with SyncTeX**. Those workflows are close to a full LaTeX extension. Broader Workshop features such as word count, math preview panels, environment wrapping, BibTeX sorting/alignment, formatter integration and snippet/keybinding ecosystems are not part of this project.

## License and credits

This is an unofficial modification of Winc. Winc is licensed under GPL-3.0-or-later; the same license applies to this repository ([LICENSE](./LICENSE)). See [NOTICE](./NOTICE) for upstream and third-party attributions. The official `winc.latex` plugin is MIT-licensed and is distributed separately. This project is not affiliated with or endorsed by the Winc maintainers.
