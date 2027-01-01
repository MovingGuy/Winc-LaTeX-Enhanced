# Winc LaTeX Enhanced · 阶段一审查

以下是改动前基线，在 2026-12-29（美国太平洋时间）抓取。范围覆盖编辑器到外部进程和渲染器的调用链、插件清单与授权、状态及测试入口。没有修改参考项目，也未检查用户本机的安装目录。

| 仓库 | 提交 |
|---|---|
| [Winc](https://github.com/DEEIX-AI/winc) dev，VERSION 0.4.0 | 7a1504cc5889ed073f94dbcb3edd17fbac2dbf90 |
| [winc-plugins](https://github.com/DEEIX-AI/winc-plugins) | cc47daae3ec2344517cf4ce97934c811df752efd |
| [LaTeX Workshop](https://github.com/James-Yu/LaTeX-Workshop) | ce1e0bba68ddc8d01659cf5f6968b8c74e636a36 |
| [Workshop Wiki](https://github.com/James-Yu/LaTeX-Workshop/wiki) | 8fce5260f8112670241cbbdb70480be040c87e3f |

## 可复用的实际入口与差距

下表的 Winc 路径以 crates/ 为根。A 表示 winc-app/src，E 表示 winc-editor/src，P 表示 winc-preview/src，C 表示 winc-config/src。

| 入口 | 审查结果和后续用途 |
|---|---|
| winc-plugins 仓库的 plugins/latex/plugin.json、README.zh-CN.md | winc.latex 1.3.0，manifestVersion 1，declarative。process 权限仅 latexmk、texlab、brew、cargo。engine、outdir、auxdir 三项设置。build-pdf 保存全部后后台直接运行并打开输出，watch 使用终端 -pvc，clean 使用 -c。已有 -synctex=1、problemPatterns.build、TexLab 语言服务及根标记。插件命令以目标文件为准。 |
| C/plugin/{command,permissions,main}.rs，A/app/plugins/code/messages.rs | permits_direct 检查直接进程。代码插件可贡献自己的 Page，Preview 只有 languages 与 patterns 匹配。协议没有向内置 PDF 注入渲染步骤、读取其布局并控制滚动的接口。只替换 manifest 无法完成需求。 |
| A/app/terminal/run.rs、run/plugin.rs、A/app/plugins/{background,running}.rs，C/run.rs、state.rs | prepare_plugin_run 展开设置及目标，RunEntry 追踪命令。resolve_run_plan 可按 Sequence 展开依赖。项目运行配置经 RunConfig::approval 和 State::command_approved 等按内容授权。普通运行配置 command 支持 shell，增强配方须走独立 argv 的 Job。 |
| A/app/preview/latex/plugin.rs | builds_pdf 只认特定后台 latexmk 命令。latex_shared 取输出、目录、参数，latex_plugin_busy 跟踪终端和后台任务。plugin_ran、latex_output_changed 在监视期间读产物，避免再次构建。 |
| A/app/preview/latex.rs、images.rs，A/app/workspace/{files/save,background_save}.rs | LatexBuilds 按文档维护序号、Cancel、刷新标记。advance_latex、latex_saved、build_latex 与 poll_latex 在预览打开时工作。spawn_blocking、mpsc、UserEvent::Latex 分离 UI 和编译。BUILDING 以输出目录串行。项目 latexmkrc 按目录和内容确认。需要可选配方、持久选择、手动取消、连续保存合并。 |
| E/tools/latex.rs、E/tools/shell.rs、E/tools/shell/process.rs | find、job、compile、problems、read_output 已有引擎、进度、日志和错误行。Shell::command 构造进程，process::run_watched 有超时、输出上限、进程组取消。compile 的成功或新鲜度判断可能接受非零退出产生的 PDF，配方应隔离中间输出。 |
| E/tools/latex.rs、A/app/preview/latex.rs | magic 读前 20 行，root_of 识别主文件和直接 input、include、subfile。candidates 查同目录及上级。缺嵌套引用和循环处理。show_source_line 用 open_path_then、line_col_to_pos、scroll_to_line、select。 |
| P/synctex.rs，A/app/input/mouse/{target,click}.rs | 原生解析 .synctex.gz，有 forward 和 inverse。sync_latex_pdf 以分栏源视口首行定位。latex_source_at 接收修饰键点击。缺按光标行列显式查询、CLI、区域高亮和旋转逆变换。 |
| P/pdf.rs、P/pdf/{win,mac,poppler,objects,outline}.rs | Windows.Data.Pdf、CoreGraphics、pdfinfo/pdftoppm。PageSize 为旋转后 1/72 英寸点，未保留角度。outline 的 page_numbers 按页树继承 Rotate，适合提取角度。 |
| A/app/preview/pdf.rs、pdf/tools.rs，A/view/preview/{pdf,latex}.rs | page_rects 排逻辑像素，page_at 去正文原点、加双轴滚动再转比例。Frame::scale 到物理像素。现有 PdfTool、zoom_pdf、缩略图、百分比、适宽、深色主题转换和渲染队列。reopen/opened 用 Place 保存页与页内比例。需补适页、独立配色、重编译时避免自动对齐覆盖阅读位置。 |

## 参考设计与拟修改文件

Workshop 的 package.json 中 tools、recipes、recipe.default、outDir 和 autoBuild 对照 src/compile/{build,recipe,plan,step,executor}.ts 及 src/compile/README.md。按名字选工具、重复步骤、逐步检查退出状态。src/core/root.ts、src/locate/synctex.ts 和 viewer/components/synctex.ts 用于核对主文件、行列、页码、矩形和点击转换。另读 viewer/README.md、[Compile](https://github.com/James-Yu/LaTeX-Workshop/wiki/Compile) 和 [View](https://github.com/James-Yu/LaTeX-Workshop/wiki/View)。只参考行为。保留原 Winc GPL-3.0-or-later、LICENSE 和 NOTICE，未移植 Workshop 或官方插件的 MIT 源码。

1. 配方改 E/tools/latex.rs 及子模块、C/state.rs、A/app/preview/latex.rs、A/view/preview/latex.rs、A/app/input/context_menu 下菜单和 winc-i18n/locales。新项目配置与插件设置分离。默认沿用原插件共享机制。
2. 定位改 E/tools/latex 下 CLI、P/pdf/outline.rs、P/pdf.rs、A/app/preview/{latex,pdf}.rs 与 A/view/preview/pdf.rs。显式定位用 CLI，保留连续滚动原生快路径。
3. 配色与适页改 A/app/preview/pdf.rs 及子模块、A/view/preview/pdf.rs、LaTeX 菜单和状态。普通 PDF 和 PPTX 走原路径。
4. 多文件改 E/tools/latex.rs、A/app/preview/latex.rs 及相关测试。沿用插件 TexLab 配置。补项目样例、安装、测试及开发说明。无需新 crate 或新的 GUI 运行时。

验收基线以 rust-toolchain.toml 中的 1.99.1 和 Cargo.lock 为准。先检查 winc 并运行配置、编辑、预览和应用层 LaTeX 测试，再开始功能提交。
