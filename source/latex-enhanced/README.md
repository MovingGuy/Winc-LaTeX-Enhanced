# Winc LaTeX Enhanced

这是基于 Winc 0.4.0 开发分支的原生增强版。继续使用已经安装的官方 `winc.latex`，无需替换插件目录、插件清单或用户设置。配方菜单、页面命中、定位高亮和像素处理在 Winc 主程序内实现。当前插件协议没有提供这些内置视图的控制接口，因此需要运行随包的 Winc 或从本分支构建。

## 安装

1. 保留原版 Winc。关闭其所有窗口，避免已有进程接管打开文件的请求。新旧程序可能共用原有 Winc 设置、安装的插件和最近打开的项目。
2. 让图形桌面的 PATH 能找到 `latexmk`、`pdflatex`、`xelatex`、`lualatex`、`synctex` 和按需安装的 `texlab`。可单独安装需要的引擎。示例用到 LaTeX 的 `xcolor` 包。工具由本机提供。
3. Linux x86_64 可在解压目录运行下方命令。保留 `winc-pty` 与 `winc` 在同一文件夹。随包的是未签名开发构建，要求 glibc 2.39 或更高版本及可用的 X11 或 Wayland 桌面。其他环境请从源码构建。
4. 在 Winc 插件管理中确认官方 LaTeX 插件可用。如果使用语言服务，在设置里启用语言服务器，确认 `texlab --version` 能运行。已配置的服务器命令优先，插件保留原有权限提示。

```sh
cd Winc-LaTeX-Enhanced
sha256sum -c SHA256SUMS
./linux-x86_64/winc ./source/latex-enhanced/example
```

| 系统 | 需要准备的组件 |
|---|---|
| Linux | TeX Live、latexmk、poppler-utils 提供的 pdfinfo 与 pdftoppm。Debian 系可选 texlive-latex-extra、texlive-xetex、texlive-luatex。 |
| macOS | MacTeX 或提供相应命令的 TeX Live。预览使用系统 CoreGraphics。从源码编译还需 Xcode Command Line Tools。 |
| Windows | TeX Live 或 MiKTeX。使用 latexmk 需有 Perl，增强配方使用 PATH 中的原生 exe。预览用 Windows.Data.Pdf。源码构建使用 MSVC C++ 工具和 Windows SDK。 |

### 从源码构建

在解压包的 `source` 或本分支仓库根目录执行。按上游 `rust-toolchain.toml` 使用 Rust 1.99.1，首次运行 Cargo 需要下载锁定的依赖。运行时不依赖 Python、Node.js 或 WebView。

```sh
cargo build --locked --release -p winc -p winc-pty
./target/release/winc ./latex-enhanced/example
```

PowerShell 启动命令为 `.\target\release\winc.exe .\latex-enhanced\example`。需要发布或完整打包时参见[上游构建说明](../README.zh-CN.md)和[发布说明](../release/README.md)。新功能范围是本机项目。远程运行仍按原有插件和 Winc 的机制处理。

## 用示例走一遍

1. 确保打开的是 [example](example) 这一整个文件夹，以便读取隐藏的 [.winc/latex.json](example/.winc/latex.json)。打开 [parts/details.tex](example/parts/details.tex)，切换到分栏。预览默认使用 Winc 的工具发现逻辑。主文件由子文件首行的 `% !TEX root = ../main.tex` 指定。
2. 在预览右上角展开 **Winc ▾**，选择 **Two passes**。核对确认框内的主文件、输出目录、可执行文件路径和参数再允许运行。示例会生成 `build/main.pdf`、`build/main.synctex.gz`、`build/main.log`、`build/main.winc.log`。应有两页，第一页的页码引用指向第 2 页。
3. 把光标放到 `parts/details.tex` 第 4 行的正文，选择 **在 PDF 中定位光标**。预览滚到第二页并标出匹配区域。在第一页的正文上按 Ctrl 单击可返回 `chapters/intro.tex`。macOS 也支持 ⌘ 单击。
4. 鼠标移到预览右下角。点百分比适宽，点展开图标适页，点半圆图标选 Nord、Sepia、Solarized 或自定义纸色。彩色条形可用来对比保色效果。
5. 修改章节并保存。预览打开时会按项目选择重新编译。编译期间可从右上角取消。若引擎报告错误，从错误列表选择文件和行号跳转。增强配方保留上一轮成功的 PDF 和索引。

## 使用边界

- 原插件的编译、监视和清理仍以命令目标文件为准。多文件项目请从主文件运行原插件命令，或在章节的增强预览里选配方。监视同一主文件期间，预览优先使用插件输出。切换到增强配方前先在终端用 Ctrl+C 停止监视。
- 只批准可信项目。新增的项目工具使用逐项参数、Winc 的命令批准记录和直接进程启动。授权不提供系统沙箱。自定义工具须遵守 `%OUTDIR%`，外部脚本及独立的插件命令可能直接改写自己的文件。
- 移除增强版只需退出并用原版 Winc 启动。项目里的 `.winc/latex.json` 可保留。原插件安装、TeX 工具和原有项目不需要改动。

## 文档索引

[审查和基准提交](AUDIT.md) · [编译配置](RECIPES.md) · [双向定位](SYNCTEX.md) · [预览设置](PREVIEW.md) · [开发和复现](DEVELOPMENT.md) · [测试报告](TEST-REPORT.md)

本分支为非官方修改版。保留 Winc 的 [GPL-3.0-or-later 许可证](../LICENSE)、[版权及第三方声明](../NOTICE)。本次改动日期为 2026-12-29。
