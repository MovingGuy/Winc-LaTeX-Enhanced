# 开发与复现

## 取得改动

基线为 DEEIX-AI/winc 的 `7a1504cc5889ed073f94dbcb3edd17fbac2dbf90`。交付包中 `source/` 为可直接编译的完整源代码。已有仓库可在包含该基线的本地克隆内导入增量 bundle，还原五次提交及原哈希。请在干净工作区操作。以下命令假设解压目录与克隆在同一级。

```sh
git bundle verify ../Winc-LaTeX-Enhanced/changes.bundle
git fetch ../Winc-LaTeX-Enhanced/changes.bundle refs/heads/latex-enhanced
git switch -c review-latex FETCH_HEAD
git log -5 --oneline
```

也可在基线的新分支用 `git am ../Winc-LaTeX-Enhanced.patch` 逐个导入补丁。两种方式择一。`git am` 会生成新的提交哈希。参考项目版本、原有能力和差距见 [AUDIT.md](AUDIT.md)。本实现沿用上游引擎、CPUI 和 PDF 后端，未修改 Cargo 依赖或插件协议。

## 代码路径

下表的路径相对 `crates/`。

| 代码位置 | 负责的工作 |
|---|---|
| `winc-config/src/state.rs` | `latex_recipe` 与 `set_latex_recipe` 保存项目选择，继续使用 Winc 的命令授权记录。 |
| `winc-editor/src/tools/latex/recipe.rs` | `Recipes::read` 读取项目 JSONC，`plan` 解析工具为 `Job` 序列，`Plan::approval` 生成授权内容，`run` 执行并发布。 |
| `winc-editor/src/tools/latex.rs` | 复用引擎发现、`job`、`process::run_watched`、进度与日志诊断。`root_of`、`magic_root`、`inputs` 负责纯文本解析。 |
| `winc-app/src/app/preview/latex.rs` | `build_latex`、`latex_saved`、`poll_latex` 管理文档代次、取消、刷新、错误、授权和主文件。`resolve_root` 与 `candidates` 在本机后台读取引用。 |
| `winc-app/src/app/preview/latex/plugin.rs` | `latex_shared` 优先使用官方命令，其余兼容插件仍可参与。复用 `prepare_plugin_run`、`RunEntry`、终端和后台命令的占用状态。 |
| `winc-app/src/app/preview/latex/recipes.rs`、`winc-app/src/app/input/context_menu/` | 复用菜单的选择、勾选和文档校验，新增配方操作、定位、配色和适页。 |
| `winc-editor/src/tools/latex/sync.rs`、`winc-app/src/app/preview/latex/sync.rs` | 直接运行 `synctex`，查询与反查，回退到内存索引。鼠标命中见 `winc-app/src/app/input/mouse/target.rs`。 |
| `winc-preview/src/pdf/outline.rs`、`winc-preview/src/pdf.rs` | 从现有 PDF 页树提取旋转角。 |
| `winc-app/src/app/preview/pdf.rs`、`winc-app/src/view/preview/{pdf,latex}.rs` | 渲染请求、图像缓存、阅读位置、页矩形、工具栏及高亮。 |
| `winc-editor/src/tools/latex/colors.rs`、`winc-i18n/locales/{en-US,zh-CN}/preview.ftl` | 预设和自定义颜色、亮度以及中英文界面文字。 |

## 调度与安全边界

1. 激活预览时，主线程只取得文档快照、插件任务信息、选择和授权记录。`spawn_blocking` 处理项目文件、候选主文件、工具发现和编译。首次发现实际主文件与插件目标不同会回到 UI 重新展开官方命令。已有插件任务运行时读取它的输出。
2. 原生配方通过现有 `RunConfig` 存放参数，用 `Shell::find` 解析绝对程序路径，逐项替换变量并传给 `Shell::command`。不调用项目的 shell 命令拼接逻辑。项目自定义配方或项目指定输出位置需确认。令牌以项目配置文件为键，包含根文件、最终目录、可执行文件路径、顺序及参数模板。授权返回后重新解析，内容不同会重新询问。批准针对命令而非可执行文件的二进制内容，不能替代操作系统级隔离。
3. 每个文档至多保留一个运行标志和一个待刷新标志。同一输出目录按锁串行，锁仅在后台持有。切换配方取消旧任务。进度和完成事件附带文档及序号，UI 丢弃过期结果。连续保存合并为一次跟进，不保证不同标签上的独立手动请求合并。进程沿用 Winc 的取消、超时和输出限制。
4. 增强配方每次使用新的同卷临时目录，中间步骤共享它。退出失败会停止后续步骤，保留日志。成功时检查非空 PDF、文件头和非空压缩索引，先替换索引，后替换 PDF。PDF 替换失败时尝试恢复旧索引。它不是跨文件事务，掉电、文件被外部程序锁定、非约定路径写入等仍可能导致不一致。Winc 模式增量编译前备份已有 PDF 和索引。独立插件进程按原语义执行。
5. PDF 渲染器线程对位图处理配色。UI 只计算工具栏、命中和高亮。显式定位异步运行，文档、PDF 序号与查询序号都匹配才应用。连续滚动继续使用内存索引。详见 [SYNCTEX.md](SYNCTEX.md) 和 [PREVIEW.md](PREVIEW.md)。

## 多文件与 LSP

- 优先识别文件头 20 行内的 `% !TEX root = ../main.tex`，允许引号、BOM 和省略扩展名。最多跟随 16 层，检测循环，提示无法读取的目标。
- 其次判断当前文档是否包含 `\documentclass`。再按同目录、上级目录和文件名顺序找候选，静态追踪 `\input{…}`、`\include{…}`、`\subfile{…}`，兼顾主文件及当前章节所在目录。项目内最多向上查看 12 层，单文件模式 3 层。每层枚举至多 4096 项，扫描至多 256 个候选，单文件 1 MiB，累计到 8 MiB 停止继续读。动态宏、多个主文件共享同一章节或超出扫描范围时请写明根指令。
- 日志优先使用引擎 `-file-line-error`，补读标准错误和失败时的标准输出。问题通过 Winc 的 `open_path_then` 和行列转换导航。错误列表最多展示前 20 条。没有行号的引用警告可在日志查看。
- TexLab 由官方插件 manifest 的 `languageServers` 声明和 Winc LSP 管理。没有另外启动常驻服务器。可用 `.texlabroot` 作为语言服务的根标记。增强配方的 `outDir` 不会改写 TexLab 的独立设置。

## 验证命令

在仓库根目录执行。第二组依赖本机 TeX 工具、PDF 后端和与 [审查](AUDIT.md) 一致的官方插件仓库。插件测试只在临时目录中构造安装状态。`texlab_smoke.py` 是独立的开发测试，使用 Python 3.8+ 标准库，向 PATH 中的 TexLab 请求示例项目的跨文件定义。

```sh
cargo fmt --all -- --check
cargo check --locked -p winc
cargo clippy --locked -p winc-config -p winc-app -p winc-editor -p winc-preview --no-deps --all-targets -- -D warnings
cargo test --locked -p winc-config -p winc-app -p winc-editor -p winc-preview --lib -- latex synctex pdf:: snapshot::lsp::plugin
```

```sh
export WINC_LATEX_PLUGIN="$(cd ../winc-plugins/plugins/latex && pwd)"
cargo test --locked -p winc-config -p winc-app -p winc-editor -p winc-preview latex -- --ignored
python3 latex-enhanced/texlab_smoke.py
```

如需保留 CPUI 原始离屏截图，先将 `WINC_SNAPSHOT_DIR` 设置为已创建的绝对目录。PowerShell 用 `$env:WINC_LATEX_PLUGIN = (Resolve-Path ..\winc-plugins\plugins\latex).Path`。跨目标检查要求安装相应 Rust 标准库，不会验证链接、系统 API 运行行为或桌面输入。

```sh
cargo check --locked -p winc --target x86_64-pc-windows-msvc
cargo check --locked -p winc --target aarch64-apple-darwin
```
