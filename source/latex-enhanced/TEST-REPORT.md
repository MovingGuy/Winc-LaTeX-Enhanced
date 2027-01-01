# Winc LaTeX Enhanced 测试报告

**2026-12-29 · Linux x86_64 实测，Windows x86_64 与 macOS ARM64 跨目标检查。** 五个阶段都完成了 `cargo check --locked -p winc` 和相关单元测试。最终代码在本次选择的 Rust 测试范围内通过 **211 个不同的测试，失败 0 个**。结果按测试全名去重，未运行 Winc 全工作区测试。

## 基线与交付形态

Winc 0.4.0 的基线为 `7a1504cc5889ed073f94dbcb3edd17fbac2dbf90`。官方插件仓库为 `cc47daae3ec2344517cf4ce97934c811df752efd`，使用原始 `winc.latex` 1.3.0 清单。增强入口位于 Winc 的原生预览。测试没有修改官方插件、用户设备或远端仓库。参考版本及审查范围见包内 `source/latex-enhanced/AUDIT.md`。提交哈希按顺序列在包内 `COMMITS.txt`。

| 阶段 | 常规 LaTeX 测试通过 | 额外集成测试通过 | 检查重点 |
|---|---:|---:|---|
| 1 · 源码审查 | 4 | — | 现有插件共享、主文件、工具输出和解析 |
| 2 · 编译配方 | 8 | 1 | 原生菜单、用户状态、四种工具、多阶段编译、失败保护 |
| 3 · 双向定位 | 10 | 3 | CLI、多文件、行框、分栏反查和角度换算 |
| 4 · 配色与阅读位置 | 13 | 3 | 位图颜色、适页、重编译和滚动恢复 |
| 5 · 项目和兼容性 | 16 | 5 | 限量扫描、根指令链、官方清单、保存合并、失败后重试授权 |

每行反映当时的累计覆盖，不跨阶段求和。要求本机程序的测试标记为 `#[ignore]`，随后通过 `--ignored` 单独运行。

## 最终验证

- 编译环境为 Debian 13 x86_64，Rust 1.99.1，锁定原 Cargo.lock。TeX Live 2025/dev（Debian），pdfTeX 1.40.26，XeTeX 0.999996，LuaHBTeX 1.18.0，latexmk 4.86，系统 synctex，Poppler 26.05.0，TexLab 5.26.0。
- 格式检查、`git diff --check` 和对 winc-config、winc-app、winc-editor、winc-preview 的 `cargo clippy --locked --no-deps --all-targets -- -D warnings` 通过。Linux 的 `cargo build --locked -p winc -p winc-pty` 通过。去掉符号后的程序报告 `winc 0.4.0`。版本沿用上游。
- 相关测试选集通过 29 项，含 16 项常规 LaTeX 测试。系统集成测试另通过 5 项。补跑全部 winc-config 86 项、全部 winc-preview 82 项、winc-editor 的 `tools::shell` 19 项。两组库与相关选集重叠 10 项，共 211 项。
- 官方仓库 `scripts/validate.py` 验证 51 个插件。自带的独立 LSP 探针在临时会话打开三个示例文件，向已安装的 TexLab 请求 `main.tex` 中的定义，返回 `chapters/intro.tex`。这项检查与 Winc 的 LSP 调度测试分开统计。

| 集成用例 | 观测和断言 |
|---|---|
| `real_latex_recipes_keep_last_good_pair` | 在带空格的路径运行 latexmk、pdfLaTeX、XeLaTeX、LuaLaTeX 和自定义两步配方。注入错误后命中第 2 行，PDF 和 SyncTeX 均与成功版本逐字节相同。预先取消的任务不发布输出。 |
| `real_latex_sync_round_trip` | 从子文件第 2 行第 4 列定位到旋转 90° 的第 2 页。Winc 读取页树、页尺寸并往返转换坐标，`synctex edit` 返回同一子文件第 2 行。单元测试覆盖 0°、90°、180° 和 270°。 |
| `latex_split_real_preview_and_inverse_click` | 1280 × 820 逻辑像素、2 倍设备比例的 CPUI 离屏分栏。定位高亮后模拟 Ctrl 按下、鼠标按下和松开，光标回到第 5 行。Nord 纸色为 RGB(46,52,64)，配色前后 PDF 字节相同。重编译保持第 2 页、150% 缩放、横向 30 逻辑像素，纵向偏差小于 1 逻辑像素。切到普通 PDF 后白底、100% 且无定位标记。 |
| `latex_project_recipe_waits_for_approval_and_rechecks_changes` | 从随包示例的子文件打开。批准前无输出目录，批准后两步完成，日志无未定义引用提示。8 次保存合并为 2 次执行。另一章节引入错误后显示 `intro.tex:2` 且上一版 PDF 不变。改动参数后再次出示授权。 |
| `latex_official_manifest_preserves_commands_and_texlab` | 在临时 Winc 插件目录加载官方清单、图标和本地化。检测三个命令、TexLab 声明、非 shell 方式、PDF 目标和 `-synctex=1` 参数。 |

## 平台和未覆盖项

| 平台 | 已完成 | 未完成 |
|---|---|---|
| Linux x86_64 | 本机编译、链接、版本启动、真实 TeX 工具、Poppler、TexLab、CPUI 离屏交互及截图 | 未在有显示器的 X11 或 Wayland 桌面手工操作，未测长时间帧率、超大项目或其他发行版 |
| Windows x86_64 MSVC | `cargo check --locked -p winc --target x86_64-pc-windows-msvc` | 未链接或运行，Windows.Data.Pdf、文件替换、TeX 路径及多个 DPI 屏幕需真机复测 |
| macOS ARM64 | `cargo check --locked -p winc --target aarch64-apple-darwin` | 未链接或运行，CoreGraphics、Retina、⌘ 单击及签名需真机复测 |

增强配方的失败保护依赖工具把输出写到约定的临时目录。没有验证外部 watch 直接覆盖输出、掉电恢复、带额外裁切或拼版的 PDF、动态 TeX 宏图、远程项目、所有发行版及插件在线安装流程。仅在离屏界面验证过交互，未做 UI 线程延迟基准。彩色图表保护按通道差判断，低饱和度像素仍可能变色。

## 复测

解压后先读 `source/latex-enhanced/README.md`，再按同目录 `DEVELOPMENT.md` 的命令准备环境。`verification/` 存放最终检查和测试输出、CPUI 截图以及官方插件验证记录。检查普通 PDF 时请在同一窗口先将 TeX 预览设为 Nord 并放大，再打开一份独立 PDF。检查多文件时请从示例子文件定位到第 2 页，再点击第 1 页正文并核对编辑器路径。
