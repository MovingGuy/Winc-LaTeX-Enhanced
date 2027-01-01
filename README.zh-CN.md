# Winc LaTeX Enhanced（中文说明）

[English](./README.md) | **简体中文**

[最新发布](https://github.com/MovingGuy/Winc-LaTeX-Enhanced/releases/latest) · [LaTeX 功能说明](./source/latex-enhanced/README.md) · [上游 Winc 文档](./source/README.zh-CN.md)

Winc LaTeX Enhanced 是基于 [Winc](https://winc.si) 0.4.0 的非官方增强版，聚焦 LaTeX 工作流。它保留已安装的官方 `winc.latex` 插件（已用 1.3.0 验证），并补充当前插件协议无法提供的原生能力：项目级编译配方、PDF 预览内的配方选择、隔离的多步骤构建，以及双向 SyncTeX 定位。

> 本项目不是 Winc 官方发布。用户批准的项目工具会以普通进程运行，不提供系统级沙箱。许可证和版权声明见 [LICENSE](./LICENSE)、[NOTICE](./NOTICE)。

![Winc LaTeX Enhanced 分栏预览](./verification/latex-example.png)

## 主要特性

- **编译方式选择**：在预览右上角的 `Winc ▾` 菜单中，可选择默认 `Winc`、`latexmk`、`pdfLaTeX`、`XeLaTeX`、`LuaLaTeX` 以及自定义配方。
- **多步骤配方与失败保护**：每次构建在独立临时目录执行，所有步骤成功后才发布 PDF、SyncTeX 和日志；失败时保留上一轮成功的 PDF。项目通过 `.winc/latex.json` 配置 `outDir`、`autoBuild`、自定义工具和配方。
- **显式授权**：首次使用配方会弹出确认框，列出解析后的项目、主文件、输出目录、可执行文件、参数模板和步骤顺序。上述绑定发生变化时会重新要求确认。
- **PDF 预览定位源码**：`在 PDF 中定位光标` 支持正向 SyncTeX（含旋转页面）；在预览中按住 `Ctrl` 单击（macOS 为 `⌘` 单击）可反向跳回源码对应行。
- **预览控制**：配色方案（跟随 Winc、原始、深色、Nord、Sepia、Solarized、自定义）、适宽/适页、亮度、反色、保留图表颜色，以及重新编译后保持阅读位置。
- **官方插件兼容**：保留 `winc.latex` 的编译、监视和清理命令及其 `texlab` 语言服务器声明；原插件命令仍针对当前文件，输出位置和监视行为不变。
- **LSP**：将 `texlab` 加入 `PATH` 后，可通过官方插件清单启用 LaTeX 语言服务。

## v0.4.0 发布文件

- `Winc-LaTeX-Enhanced-0.4.0-windows-x86_64.zip`：Windows x64 的 `winc.exe` + `winc-pty.exe`（GNU/MinGW 构建，静态 CRT，未签名，无内嵌图标/版本资源）。
- `Winc-LaTeX-Enhanced-0.4.0-linux-x86_64.zip`：Linux x86_64 的 `winc` + `winc-pty`（需要 glibc 2.39 或更高，X11 或 Wayland）。
- `winc.latex-1.3.0.zip`：未经修改的官方 `winc.latex` 插件（MIT），用于手动安装。
- `SHA256SUMS.txt`：发布文件的 SHA-256 校验值。

仓库包含完整源码和说明文档。较大的可执行文件和构建产物通过 Release 附件分发，不放入 Git 仓库。

## 环境要求

| 组件 | 用途 | 说明 |
| --- | --- | --- |
| Windows 10/11 x64 或 Linux x86_64 | 运行预编译程序 | macOS 请从源码构建 |
| TeX Live 或 MiKTeX | 编译 | 按需提供 `pdflatex`、`xelatex`、`lualatex`、`bibtex`/`biber` |
| `latexmk`（及 Perl） | 官方插件编译/监视；内置配方工具 | Windows 上 TeX Live 自带 Perl 即可 |
| `synctex` | 源码与 PDF 互定位 | TeX Live/MiKTeX 自带 |
| `poppler-utils` | Linux PDF 预览 | Linux 上的 `pdfinfo`、`pdftoppm` |
| `texlab`（可选） | LaTeX LSP | `cargo install --locked texlab` 或从 texlab 发布页安装 |
| Windows.Data.Pdf | Windows PDF 预览 | Windows 内置 |

`winc` 与 `winc-pty`（Windows 上为 `.exe`）必须放在同一目录。运行时不需要 Python、Node.js 或 WebView。

## 安装与首次运行

1. 从最新 Release 下载并解压。例如 Windows 可解压到 `D:\winc`。
2. 确认 TeX 工具在 `PATH` 中；如果使用 LSP，把 `texlab.exe` 所在目录加入用户 `PATH`。修改 `PATH` 后重启 Winc。
3. 安装或保留官方 `winc.latex` 1.3.0 插件：可使用 Winc 插件管理器，或安装 Release 中的 `winc.latex-1.3.0.zip`；启用并确认信任提示。
4. 用项目目录启动增强版，例如 `D:\winc\winc.exe D:\path\to\your-project`，打开主 `.tex` 文件，切换到分栏预览。

首次运行时可能沿用原有 Winc 设置、已安装插件和最近项目。启动增强版前请关闭其他 Winc 进程。要移除增强版，退出后启动原版 Winc 即可；项目里的 `.winc/latex.json` 可以保留。

### Linux

```sh
unzip Winc-LaTeX-Enhanced-0.4.0-linux-x86_64.zip -d Winc-LaTeX-Enhanced
cd Winc-LaTeX-Enhanced
chmod +x winc winc-pty
./winc ./path/to/your-project   # 或源码中的示例：source/latex-enhanced/example
```

### Windows

```powershell
D:\winc\winc.exe D:\path\to\your-project
# 或使用源码中的示例：
D:\winc\winc.exe D:\path\to\repo\source\latex-enhanced\example
```

## 使用 LaTeX 项目

请打开**整个项目文件夹**（而非仅打开单个文件），以便 Winc 读取 `.winc/latex.json`；然后打开主 `.tex` 文件并切到分栏预览。

### 选择编译配方

1. 点击预览右上角的 `Winc ▾`。菜单包含 `Build now`（立即编译）、`Cancel build`（取消构建）、`Locate cursor in PDF`（在 PDF 中定位光标）、内置引擎选项和项目自定义配方。
2. 选择配方（例如源码示例中的 `Two passes`，或 `pdfLaTeX x2`）。首次会弹出授权框；核对主文件、输出目录、可执行文件路径和参数后点击 **运行**。
3. 构建会在 `outDir`（如 `build/`）写入 PDF、`.synctex.gz`、`.log` 和 `.winc.log`。任一步骤失败时保留上一轮成功的 PDF 与 SyncTeX。

开启 `autoBuild` 后，保存时会再次执行同一配方。只要项目、主文件、输出位置、可执行文件或参数不变，授权会一直有效。若官方插件正在监视同一主文件，预览优先使用插件输出；切换到增强配方前请先在终端按 `Ctrl+C` 停止监视。

### 在 PDF 中定位源码与反向跳转

- **源码 → PDF**：将光标放到源码行，从 `Winc ▾` 菜单选择 **Locate cursor in PDF**；预览会滚动到对应页面并高亮区域（支持旋转页面）。
- **PDF → 源码**：在预览页面上 `Ctrl` 单击（macOS 为 `⌘` 单击）。Winc 会切到分栏视图并将光标定位到对应源码行；在纯预览模式中同样可用。

### 预览控制

将鼠标移到预览右下角，可使用适宽/适页按钮和配色选择（跟随 Winc、原始、深色、Nord、Sepia、Solarized、自定义）。右上角 `Winc ▾` 菜单提供编译和定位操作。预览设置与阅读位置按项目记忆。

### 项目配置：`.winc/latex.json`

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

`outDir` 相对于主 TeX 文件所在目录（不能使用 `..` 或绝对路径）。工具的 `command` 从 `PATH` 解析并直接启动，不经过 shell；`args` 为字符串数组。支持的占位符：`%DOC%`（主文件）、`%DOCFILE%`（文件名）、`%DIR%`（项目工作目录）、`%OUTDIR%`（隔离的临时输出目录）。自定义工具必须将输出写入 `%OUTDIR%` 并启用 SyncTeX（`-synctex=1`）。内置引擎和自定义步骤可混合使用。完整说明见 [RECIPES.md](./source/latex-enhanced/RECIPES.md)。

## 官方插件与 LSP

官方 `winc.latex` 插件提供 **编译 PDF**、**监视并重新编译**、**清理辅助文件** 三个命令。其“编译 PDF”调用 `latexmk` 并写入插件自己的输出目录（默认项目根目录）；增强配方的输出写入项目配置的 `outDir`。两者都可用，但输出目录是分开的。

使用 `texlab` 时，将 `texlab.exe`（Windows）或 `texlab`（Linux/macOS）加入 `PATH`，在 Winc 设置中启用语言服务器，然后用源码或分栏视图打开 TeX 文件。如果服务器尚未运行，点击状态栏的 LaTeX 语言服务器项并选择 **启动语言服务器**。纯预览模式显示渲染后的文档而不是源码，因此无法使用语言服务器。

## 从源码构建

需要 `rust-toolchain.toml` 指定的 Rust 1.99.1，以及对应平台的 C/C++ 工具链（Windows 为 MSVC，macOS 为 Xcode Command Line Tools，Linux 为 gcc/clang）。更多说明见[上游构建文档](./source/README.zh-CN.md)和[上游发布流程](./source/release/README.md)。

```sh
cd source
cargo build --locked --release -p winc -p winc-pty
# Linux/macOS: ./target/release/winc ./latex-enhanced/example
# Windows MSVC: .\target\release\winc.exe .\latex-enhanced\example
```

本次 v0.4.0 Windows 发布包使用 GNU 工具链构建：

```sh
rustup toolchain install 1.99.1 --profile minimal --component rustfmt,clippy
rustup target add x86_64-pc-windows-gnu --toolchain 1.99.1
# 需要 PATH 中有 MinGW-w64 gcc；RUSTFLAGS 指定静态 CRT
RUSTFLAGS="-C target-feature=+crt-static" cargo +1.99.1-x86_64-pc-windows-gnu build --locked --release -p winc -p winc-pty --target x86_64-pc-windows-gnu
```

产物位于 `source/target/x86_64-pc-windows-gnu/release/`。GNU 构建不会嵌入 Windows 图标和版本资源。验证命令见 [DEVELOPMENT.md](./source/latex-enhanced/DEVELOPMENT.md)。

## 仓库结构

- `source/`：完整的 Winc 0.4.0 源码及 LaTeX 增强
- `source/latex-enhanced/`：功能文档、审查、测试报告和示例项目
- `verification/`：源包中的验证日志与截图
- `changes.bundle`、`Winc-LaTeX-Enhanced.patch`、`COMMITS.txt`：相对基线 `7a1504cc5889ed073f94dbcb3edd17fbac2dbf90` 的增强历史
- `SHA256SUMS`：原完整源码包的校验清单（GitHub 源码归档不包含被忽略的二进制和构建产物）

详见 [LaTeX 功能说明](./source/latex-enhanced/README.md)、[RECIPES.md](./source/latex-enhanced/RECIPES.md)、[SYNCTEX.md](./source/latex-enhanced/SYNCTEX.md)、[PREVIEW.md](./source/latex-enhanced/PREVIEW.md)、[AUDIT.md](./source/latex-enhanced/AUDIT.md) 和 [TEST-REPORT.md](./source/latex-enhanced/TEST-REPORT.md)。

## 验证状态

- 已在本机 Windows GUI 中用 TeX Live 2024 验证：项目配方选择与首次授权、`pdfLaTeX x2` 输出到 `build/`、重启后的自动构建、官方插件的“编译 PDF”和监视模式、正向 SyncTeX（第 150、163 行）、反向 `Ctrl` 单击（PDF 标题 → 源码第 164 行），以及 `texlab` 4.3.2 诊断。
- Windows 上 5 个被忽略的 LaTeX 集成测试：`winc-app` 的 3 个通过；`winc-editor` 的 2 个失败——`real_latex_recipes_keep_last_good_pair`（重定向 TEMP 后 LuaLaTeX 报 `no writeable cache path`）和 `real_latex_sync_round_trip`（Windows.Data.Pdf 对含空格的临时路径返回 `Access denied`）。这两条路径是已知未解决限制，上面的 GUI 验证未覆盖它们。
- [TEST-REPORT.md](./source/latex-enhanced/TEST-REPORT.md) 记录了源包在 Linux 上的测试结果；本次 Windows 发布验证没有重跑完整测试套件。发布中的 Linux 二进制也没有在本次 Windows 会话中实际运行。

## 与 LaTeX Workshop 的关系

LaTeX Workshop 10.20.1 约有 46 个命令和 192 项设置。本项目聚焦两个核心工作流：**选择项目编译方式**，以及 **通过 SyncTeX 在 PDF 预览与源码间定位**；这两项已接近完整 LaTeX 插件的体验。字数统计、数学公式预览面板、环境包裹、BibTeX 排序/对齐、格式化工具集成、snippet 与快捷键生态等更广泛功能不在本项目范围内。

## 许可证与致谢

本项目是 Winc 的非官方修改版。Winc 使用 GPL-3.0-or-later 许可证，本仓库沿用同一许可证（[LICENSE](./LICENSE)）。上游及第三方版权归属见 [NOTICE](./NOTICE)。官方 `winc.latex` 插件使用 MIT 许可证，单独分发。本项目与 Winc 维护者没有关联，也未获得其背书。
