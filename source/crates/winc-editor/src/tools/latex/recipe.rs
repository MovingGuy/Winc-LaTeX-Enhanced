//! 本机 LaTeX 配方。以项目配置描述命令，复用 Winc 的进程控制和授权记录。
#![allow(clippy::disallowed_methods, reason = "仅处理本机 TeX 项目")]
use super::*;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use winc_config::{Json, RunConfig};

/// 预览下拉菜单内置的工具。
pub const BUILTINS: [&str; 4] = ["latexmk", "pdfLaTeX", "XeLaTeX", "LuaLaTeX"];

/// 从 .winc/latex.json 读到的项目配方。
#[derive(Default, Debug)]
pub struct Recipes {
    /// 仅用于显示的 PDF 配色。
    pub style: super::colors::Style,
    tools: BTreeMap<String, RunConfig>,
    recipes: Vec<(String, Vec<String>)>,
    out: Option<PathBuf>,
    /// 保存后是否重新编译。
    pub auto_build: Option<bool>,
}

fn name(row: &Json, key: &str) -> Result<String, String> {
    row.get(key)
        .and_then(Json::as_str)
        .filter(|v| !v.trim().is_empty() && v.len() <= 128 && !v.chars().any(char::is_control))
        .map(str::to_owned)
        .ok_or_else(|| format!("Invalid {key}"))
}
fn list<'a>(row: &'a Json, key: &str) -> Result<&'a [Json], String> {
    match row.get(key) {
        None => Ok(&[]),
        Some(v) => v
            .as_array()
            .filter(|v| v.len() <= 64)
            .ok_or_else(|| format!("Invalid {key}")),
    }
}
fn strings(row: &Json, key: &str) -> Result<Vec<String>, String> {
    list(row, key)?
        .iter()
        .map(|v| {
            v.as_str()
                .filter(|s| !s.contains('\0'))
                .map(str::to_owned)
                .ok_or_else(|| format!("Invalid {key}"))
        })
        .collect()
}

impl Recipes {
    /// 在后台读取项目设置。未配置时仅列出内置配方。
    /// # Errors
    /// 返回文件读取、格式或引用错误。
    pub fn read(folder: &Path) -> Result<Self, String> {
        let path = folder.join(".winc/latex.json");
        let mut source = String::new();
        match fs::metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Ok(m) if m.is_file() && m.len() <= 65536 => {}
            _ => return Err("Expected .winc/latex.json (≤ 64 KiB)".into()),
        }
        fs::File::open(&path)
            .and_then(|f| f.take(65537).read_to_string(&mut source))
            .map_err(|e| e.to_string())?;
        let (json, _) = Json::parse_jsonc(&source).ok_or("Invalid .winc/latex.json")?;
        Self::parse(&json)
    }
    fn parse(j: &Json) -> Result<Self, String> {
        let mut config = Self::default();
        j.as_object().ok_or("Expected an object")?;
        if let Some(v) = j.get("preview") {
            config.style = super::colors::Style::parse(v)?;
        }
        if let Some(v) = j.get("outDir") {
            config.out = Some(
                winc_config::plugin::relative_path(
                    v.as_str().ok_or("Invalid outDir")?.trim_end_matches('/'),
                )
                .ok_or("Invalid outDir")?
                .into(),
            );
        }
        if let Some(v) = j.get("autoBuild") {
            config.auto_build = Some(v.as_bool().ok_or("Invalid autoBuild")?);
        }
        for row in list(j, "tools")? {
            let key = name(row, "name")?;
            let command = name(row, "command")?;
            if !command
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".+_-".contains(&b))
                || command.starts_with(['.', '-'])
                || row.get("shell").is_some()
                || row.get("env").is_some()
            {
                return Err(format!("Invalid tool {key}"));
            }
            let args = strings(row, "args")?;
            if BUILTINS.contains(&key.as_str())
                || config
                    .tools
                    .insert(
                        key.clone(),
                        RunConfig {
                            name: key.clone(),
                            command,
                            args,
                            ..Default::default()
                        },
                    )
                    .is_some()
            {
                return Err(format!("Duplicate tool {key}"));
            }
        }
        for row in list(j, "recipes")? {
            let key = name(row, "name")?;
            let steps = strings(row, "tools")?;
            if config.names().any(|s| s == key)
                || key == "Winc"
                || steps.is_empty()
                || steps
                    .iter()
                    .any(|s| !BUILTINS.contains(&s.as_str()) && !config.tools.contains_key(s))
            {
                return Err(format!("Invalid recipe {key}"));
            }
            config.recipes.push((key, steps));
        }
        Ok(config)
    }
    /// 按菜单顺序枚举可用名称。
    pub fn names(&self) -> impl Iterator<Item = &str> {
        BUILTINS
            .into_iter()
            .chain(self.recipes.iter().map(|(key, _)| key.as_str()))
    }
    /// 将用户选择解析为直接执行的命令，不展开成 shell 命令行。
    /// # Errors
    /// 工具未安装或配方不存在。
    pub fn plan(
        &self,
        shell: &Shell,
        root: &Path,
        default_out: &Path,
        selected: &str,
    ) -> Result<Plan, String> {
        let dir = root.parent().ok_or("No parent directory")?;
        let out = self
            .out
            .as_ref()
            .map_or_else(|| default_out.to_owned(), |o| dir.join(o));
        let steps = if BUILTINS.contains(&selected) {
            vec![selected]
        } else {
            self.recipes
                .iter()
                .find(|(name, _)| name == selected)
                .ok_or_else(|| format!("Unknown recipe {selected}"))?
                .1
                .iter()
                .map(String::as_str)
                .collect()
        };
        let mut jobs = Vec::new();
        let confirm = self.out.is_some() || !BUILTINS.contains(&selected);
        for step in steps {
            let builtin = BUILTINS.contains(&step);
            let command = if builtin {
                step.to_ascii_lowercase()
            } else {
                self.tools[step].command.clone()
            };
            let program = shell
                .find(&command)
                .filter(|p| p.is_absolute())
                .ok_or_else(|| format!("Tool not found: {command}"))?;
            let stem = program
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            if matches!(
                stem.as_str(),
                "cmd"
                    | "powershell"
                    | "pwsh"
                    | "sh"
                    | "bash"
                    | "zsh"
                    | "fish"
                    | "dash"
                    | "csh"
                    | "ksh"
            ) || cfg!(windows)
                && !program
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
            {
                return Err(format!("Expected an executable: {command}"));
            }
            let mut job = if builtin {
                let engine = Engine::named(step).unwrap_or(Engine::Pdf);
                let chain = if step == "latexmk" {
                    Toolchain::Latexmk(program)
                } else {
                    Toolchain::Engines(vec![(engine, program)])
                };
                job(&chain, root, engine, Path::new("%OUTDIR%"), None)
            } else {
                let mut item = job(
                    &Toolchain::Engines(vec![]),
                    root,
                    Engine::Pdf,
                    Path::new("%OUTDIR%"),
                    None,
                );
                item.program = program;
                item.args = self.tools[step].args.iter().map(OsString::from).collect();
                item
            };
            // 不允许项目在用户确认以外自动提供 Perl 启动文件。
            if stem == "latexmk" || step == "latexmk" {
                job.args.insert(0, "-norc".into());
            }
            if builtin && step != "latexmk" {
                job.args.insert(0, "-no-shell-escape".into());
            }
            jobs.push(job);
        }
        Ok(Plan { out, jobs, confirm })
    }
}

/// 单个项目的一次有序编译，目录、工具和参数模板在授权后不变。
#[derive(Debug)]
pub struct Plan {
    /// 发布目录。调用方以该目录为键串行调度。
    pub out: PathBuf,
    jobs: Vec<Job>,
    confirm: bool,
}
impl Plan {
    /// 项目命令的批准内容和显示文字。工作目录、根文件、目标、工具和参数均参与比较。
    pub fn approval(&self) -> Option<String> {
        if !self.confirm {
            return None;
        }
        let rows = self.jobs.iter().map(|j| {
            Json::object([
                (
                    "command",
                    Json::String(j.program.to_string_lossy().into_owned()),
                ),
                (
                    "args",
                    Json::Array(
                        j.args
                            .iter()
                            .map(|a| Json::String(a.to_string_lossy().into_owned()))
                            .collect(),
                    ),
                ),
            ])
        });
        let first = self.jobs.first()?;
        Some(
            Json::object([
                (
                    "root",
                    Json::String(first.root.to_string_lossy().into_owned()),
                ),
                (
                    "outDir",
                    Json::String(self.out.to_string_lossy().into_owned()),
                ),
                ("steps", Json::Array(rows.collect())),
            ])
            .compact(),
        )
    }

    /// 在独立目录依次运行，只有全部成功才发布。取消时返回 None。
    /// # Errors
    /// 返回 I/O 或产物检查错误，命令诊断在 Compiled 中。
    pub fn run(
        self,
        shell: &Shell,
        cancel: &Cancel,
        progress: impl Fn(Progress) + Send + Sync + 'static,
    ) -> Result<Option<(Job, Compiled)>, String> {
        let first = self.jobs.first().ok_or("Empty recipe")?;
        let stem = first
            .root
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("Invalid root")?
            .to_owned();
        let path = |ext: &str| self.out.join(format!("{stem}.{ext}"));
        fs::create_dir_all(&self.out).map_err(|e| e.to_string())?;
        let stage = Stage::new(&self.out).map_err(|e| e.to_string())?;
        let mut log = fs::File::create(stage.0.join("steps.txt")).map_err(|e| e.to_string())?;
        let progress = Arc::new(progress);
        let mut result = None;
        for mut item in self.jobs {
            if cancel.is_cancelled() {
                return Ok(None);
            }
            let substitution = [
                (
                    "%DOC%",
                    format!(
                        "./{}",
                        item.root.file_name().unwrap_or_default().to_string_lossy()
                    ),
                ),
                ("%DOCFILE%", stem.clone()),
                ("%DIR%", item.dir.to_string_lossy().into_owned()),
                ("%OUTDIR%", stage.0.to_string_lossy().into_owned()),
            ];
            for arg in &mut item.args {
                *arg = expand(&arg.to_string_lossy(), &substitution).into();
            }
            item.pdf = stage.0.join(format!("{stem}.pdf"));
            item.log = item.pdf.with_extension("log");
            item.synctex = item.pdf.with_extension("synctex.gz");
            writeln!(log, "{:?} {:?}", item.program, item.args).map_err(|e| e.to_string())?;
            let notify = Arc::clone(&progress);
            let Some(status) = run_step(shell, &item, cancel, move |p| notify(p), Some(&mut log))
            else {
                return Ok(None);
            };
            let failed = status.failure.is_some();
            result = Some((item, status));
            if failed {
                break;
            }
        }
        drop(log);
        let (mut item, mut status) = result.ok_or("Empty recipe")?;
        if cancel.is_cancelled() {
            return Ok(None);
        }
        fs::rename(stage.0.join("steps.txt"), path("winc.log")).map_err(|e| e.to_string())?;
        if item.log.is_file() {
            fs::rename(&item.log, path("log")).map_err(|e| e.to_string())?;
        }
        if status.failure.is_some() || !status.problems.is_empty() {
            status.pdf = false;
            return Ok(Some((item, status)));
        }
        for file in [&item.pdf, &item.synctex] {
            if !fs::symlink_metadata(file).is_ok_and(|m| m.is_file() && m.len() > 0) {
                return Err(format!("Missing {}", file.display()));
            }
        }
        let mut header = [0; 5];
        fs::File::open(&item.pdf)
            .and_then(|mut f| f.read_exact(&mut header))
            .map_err(|e| e.to_string())?;
        if &header != b"%PDF-" {
            return Err("Invalid PDF".into());
        }
        if cancel.is_cancelled() {
            return Ok(None);
        }
        // 同卷替换。PDF 最后发布，失败则恢复原来的索引。
        let index = path("synctex.gz");
        let backup = stage.0.join("previous.gz");
        let saved = index.is_file();
        if saved {
            fs::copy(&index, &backup).map_err(|e| e.to_string())?;
        }
        fs::rename(&item.synctex, &index).map_err(|e| e.to_string())?;
        if let Err(e) = fs::rename(&item.pdf, path("pdf")) {
            if saved {
                let _ = fs::rename(backup, &index);
            } else {
                let _ = fs::remove_file(index);
            }
            return Err(e.to_string());
        }
        item.pdf = path("pdf");
        item.synctex = index;
        item.log = path("log");
        Ok(Some((item, status)))
    }
}

fn expand(arg: &str, vars: &[(&str, String)]) -> String {
    let mut rest = arg;
    let mut result = String::new();
    while let Some((before, after)) = rest.split_once('%') {
        result.push_str(before);
        rest = after;
        if let Some((key, value)) = vars.iter().find(|(key, _)| after.starts_with(&key[1..])) {
            result.push_str(value);
            rest = &after[key.len() - 1..];
        } else {
            result.push('%');
        }
    }
    result.push_str(rest);
    result
}

pub(super) struct Backup(Stage);
impl Backup {
    pub(super) fn save(job: &Job) -> std::io::Result<Self> {
        let dir = Stage::new(job.pdf.parent().unwrap_or(&job.dir))?;
        fs::copy(&job.pdf, dir.0.join("good.pdf"))?;
        if job.synctex.is_file() {
            fs::copy(&job.synctex, dir.0.join("good.gz"))?;
        }
        Ok(Self(dir))
    }
    pub(super) fn restore(self, job: &Job) -> std::io::Result<()> {
        let Self(dir) = self;
        fs::rename(dir.0.join("good.pdf"), &job.pdf)?;
        if dir.0.join("good.gz").is_file() {
            fs::rename(dir.0.join("good.gz"), &job.synctex)?;
        }
        Ok(())
    }
}

struct Stage(PathBuf);
impl Stage {
    fn new(dir: &Path) -> std::io::Result<Self> {
        static ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        for _ in 0..128 {
            let path = dir.join(format!(
                ".winc-tex-{}-{}",
                std::process::id(),
                ID.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::other("Cannot create TeX staging directory"))
    }
}
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn template_arguments_do_not_split_or_reexpand() {
        let value = expand(
            "dir=%OUTDIR%/%DOCFILE%",
            &[
                ("%OUTDIR%", "abc %DOCFILE% & more".into()),
                ("%DOCFILE%", "论文".into()),
            ],
        );
        assert_eq!(value, "dir=abc %DOCFILE% & more/论文");
    }
    #[test]
    fn malformed_recipes_are_rejected() {
        for text in [
            r#"{"outDir":"../bad"}"#,
            r#"{"tools":[{"name":"a","command":"sh -c"}]}"#,
            r#"{"recipes":[{"name":"a","tools":["missing"]}]}"#,
            r#"{"recipes":[{"name":"a","tools":[]}]}"#,
            r#"{"tools":[{"name":"x","command":"tool","shell":true}]}"#,
        ] {
            assert!(
                Recipes::parse(&Json::parse(text).unwrap()).is_err(),
                "{text}"
            )
        }
    }
}
