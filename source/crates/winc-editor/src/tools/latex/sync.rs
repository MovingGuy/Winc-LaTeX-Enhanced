//! 与系统 `SyncTeX` 客户端通信。页码在此处转成从零开始，坐标始终为未旋转的 bp。
use super::*;
use std::time::Duration;
use winc_preview::pdf::PageSize;

/// 正向定位结果。目标和行框均从未旋转纸张左上角计量。
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    /// 从零开始的页号。
    pub page: usize,
    /// 基线上的目标。
    pub at: (f32, f32),
    /// 行框的左、上、右、下。
    pub bounds: [f32; 4],
}

/// 反向定位返回的源位置。
#[derive(Debug)]
pub struct Source {
    /// 源文件。
    pub path: PathBuf,
    /// 从 1 起。
    pub line: usize,
    /// 从 1 起，未记录列时为 1。
    pub column: usize,
}

fn invoke(shell: &Shell, dir: &Path, args: &[OsString], cancel: &Cancel) -> Result<String, String> {
    let program = shell.find("synctex").ok_or("SyncTeX CLI not found")?;
    let mut cmd = shell.command(&program);
    cmd.args(args)
        .current_dir(dir)
        .env_remove("SYNCTEX_EDITOR")
        .env_remove("SYNCTEX_VIEWER")
        .env("LC_NUMERIC", "C")
        .stderr(std::process::Stdio::piped());
    let result = process::run_limited(&mut cmd, vec![], Duration::from_secs(8), cancel, 1 << 20)
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err("SyncTeX failed".into());
    }
    Ok(winc_backend::local::decode_console_output(&result.stdout).into_owned())
}

fn field<'a>(record: &'a str, key: &str) -> Option<&'a str> {
    record.lines().find_map(|line| {
        let (k, v) = line.split_once(':')?;
        (k == key).then(|| v.trim())
    })
}
fn parse_hit(text: &str) -> Option<Hit> {
    text.split("SyncTeX result begin")
        .nth(1)?
        .split("SyncTeX result end")
        .next()?
        .split("\nPage:")
        .skip(1)
        .find_map(|row| {
            let page = row
                .lines()
                .next()?
                .trim()
                .parse::<usize>()
                .ok()?
                .checked_sub(1)?;
            let number = |key: &str| {
                field(row, key)?
                    .parse::<f32>()
                    .ok()
                    .filter(|n| n.is_finite() && n.abs() < 1e7)
            };
            let (x, y) = (number("x")?, number("y")?);
            let (left, bottom) = (number("h").unwrap_or(x), number("v").unwrap_or(y));
            let width = number("W").unwrap_or(8.).abs().max(2.);
            let height = number("H").unwrap_or(10.).abs().max(2.);
            Some(Hit {
                page,
                at: (x, y),
                bounds: [left, bottom - height, left + width, bottom],
            })
        })
}
fn parse_source(dir: &Path, text: &str) -> Option<Source> {
    let body = text
        .split("SyncTeX result begin")
        .nth(1)?
        .split("SyncTeX result end")
        .next()?;
    body.split("\nInput:").skip(1).find_map(|row| {
        let path = row.lines().next()?.trim();
        let line = field(row, "Line")?
            .parse::<usize>()
            .ok()
            .filter(|v| *v > 0)?;
        let column = field(row, "Column")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1)
            .max(1);
        Some(Source {
            path: normalize(&dir.join(path)),
            line,
            column,
        })
    })
}

/// 在主文件目录执行 view，源行、列均从 1 起。
/// # Errors
/// 程序不可用、超时或没有匹配项。
pub fn view(
    shell: &Shell,
    dir: &Path,
    pdf: &Path,
    source: &Source,
    cancel: &Cancel,
) -> Result<Hit, String> {
    let mut input = OsString::from(format!("{}:{}:", source.line, source.column));
    input.push(&source.path);
    let out = invoke(
        shell,
        dir,
        &["view".into(), "-i".into(), input, "-o".into(), pdf.into()],
        cancel,
    )?;
    parse_hit(&out).ok_or_else(|| "SyncTeX: no PDF location".into())
}

/// 在主文件目录执行 edit。
/// # Errors
/// 程序不可用、超时或没有匹配项。
pub fn edit(
    shell: &Shell,
    dir: &Path,
    pdf: &Path,
    page: usize,
    point: (f32, f32),
    cancel: &Cancel,
) -> Result<Source, String> {
    let mut output = OsString::from(format!("{}:{:.5}:{:.5}:", page + 1, point.0, point.1));
    output.push(pdf);
    let text = invoke(shell, dir, &["edit".into(), "-o".into(), output], cancel)?;
    parse_source(dir, &text).ok_or_else(|| "SyncTeX: no source location".into())
}

/// 从页面点坐标换算到旋转后的显示区域比例。
pub fn display(size: PageSize, rotation: u16, (x, y): (f32, f32)) -> (f32, f32) {
    let (w, h) = (size.width as f32, size.height as f32);
    match rotation {
        90 => (1. - y / w, x / h),
        180 => (1. - x / w, 1. - y / h),
        270 => (y / w, 1. - x / h),
        _ => (x / w, y / h),
    }
}
/// 从显示区域比例还原未旋转的页面点坐标。
pub fn paper(size: PageSize, rotation: u16, (u, v): (f32, f32)) -> (f32, f32) {
    let (w, h) = (size.width as f32, size.height as f32);
    match rotation {
        90 => (v * h, (1. - u) * w),
        180 => ((1. - u) * w, (1. - v) * h),
        270 => ((1. - v) * h, u * w),
        _ => (u * w, v * h),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn latex_sync_transforms_are_reversible() {
        for angle in [0, 90, 180, 270] {
            let (width, height) = if angle % 180 == 0 {
                (612., 792.)
            } else {
                (792., 612.)
            };
            let size = PageSize { width, height };
            for original in [(0., 0.), (612., 792.), (57.25, 433.125)] {
                let screen = display(size, angle, original);
                let (x, y) = paper(size, angle, screen);
                assert!((x - original.0).abs() < 0.001 && (y - original.1).abs() < 0.001);
            }
        }
    }
    #[test]
    fn latex_sync_multiple_results_and_windows_paths() {
        let hit=parse_hit("SyncTeX result begin\r\nPage:2\r\nx:11\ny:27\nh:4\nv:25\nW:12\nH:7\nPage:9\nx:0\ny:1\nSyncTeX result end").unwrap();
        assert_eq!(hit.page, 1);
        assert_eq!(hit.bounds, [4., 18., 16., 25.]);
        let pos=parse_source(Path::new(""),"SyncTeX result begin\nInput:C:\\my dir\\a.tex\r\nLine:19\nColumn:-1\nInput:b.tex\nLine:2\nSyncTeX result end").unwrap();
        assert_eq!(pos.path, Path::new("C:\\my dir\\a.tex"));
        assert_eq!((pos.line, pos.column), (19, 1));
        assert!(
            parse_hit("SyncTeX result begin\nPage:1\nx:NaN\ny:1\nSyncTeX result end").is_none()
        );
    }
}
