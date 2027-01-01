//! LaTeX 页面的显示选项。在渲染器输出的 RGBA 副本上工作。
use winc_config::Json;

/// 自定义颜色以外的预设。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scheme {
    /// 使用 Winc 原有主题策略。
    #[default]
    Theme,
    /// PDF 原色。
    Original,
    /// 深灰底。
    Dark,
    /// 暖纸色。
    Sepia,
    /// 冷灰蓝。
    Nord,
    /// 浅色 Solarized。
    Solarized,
    /// 项目指定。
    Custom,
}
/// 项目或当前预览的显示效果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// 纸张和文字颜色来源。
    pub scheme: Scheme,
    /// 自定义纸色。
    pub background: [u8; 3],
    /// 自定义墨色。
    pub foreground: [u8; 3],
    /// 输出明暗反转。
    pub invert: bool,
    /// 百分比。
    pub brightness: u16,
    /// 跳过彩色像素。
    pub preserve: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            scheme: Scheme::Theme,
            background: [246, 242, 235],
            foreground: [49, 46, 44],
            invert: false,
            brightness: 100,
            preserve: true,
        }
    }
}
fn rgb(v: &Json) -> Result<[u8; 3], String> {
    let value = v
        .as_str()
        .and_then(|s| s.strip_prefix('#'))
        .filter(|v| v.len() == 6 && v.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or("Expected #RRGGBB")?;
    let [_, r, g, b] = u32::from_str_radix(value, 16)
        .map_err(|e| e.to_string())?
        .to_be_bytes();
    Ok([r, g, b])
}
impl Style {
    pub(super) fn parse(json: &Json) -> Result<Self, String> {
        let mut style = Self::default();
        json.as_object().ok_or("Invalid preview")?;
        if let Some(value) = json.get("scheme") {
            style.scheme = match value.as_str() {
                Some("theme") => Scheme::Theme,
                Some("original") => Scheme::Original,
                Some("dark") => Scheme::Dark,
                Some("sepia") => Scheme::Sepia,
                Some("nord") => Scheme::Nord,
                Some("solarized") => Scheme::Solarized,
                Some("custom") => Scheme::Custom,
                _ => return Err("Invalid preview.scheme".into()),
            };
        }
        if let Some(v) = json.get("background") {
            style.background = rgb(v)?;
        }
        if let Some(v) = json.get("foreground") {
            style.foreground = rgb(v)?;
        }
        if let Some(v) = json.get("invert") {
            style.invert = v.as_bool().ok_or("Invalid invert")?;
        }
        if let Some(v) = json.get("preserveColors") {
            style.preserve = v.as_bool().ok_or("Invalid preserveColors")?;
        }
        if let Some(v) = json.get("brightness") {
            style.brightness = v
                .as_number()
                .filter(|n| n.fract() == 0. && (25.0..=200.0).contains(n))
                .ok_or("Invalid brightness")? as u16;
        }
        Ok(style)
    }
    /// 返回纸色和墨色。
    pub fn palette(self) -> ([u8; 3], [u8; 3]) {
        match self.scheme {
            Scheme::Original | Scheme::Theme => ([255; 3], [0; 3]),
            Scheme::Dark => ([30, 32, 36], [230, 232, 237]),
            Scheme::Sepia => ([248, 239, 216], [79, 57, 39]),
            Scheme::Nord => ([46, 52, 64], [216, 222, 233]),
            Scheme::Solarized => ([253, 246, 227], [88, 110, 117]),
            Scheme::Custom => (self.background, self.foreground),
        }
    }
    /// 在渲染线程内映射像素。具有明显色差的图表像素可保持原样。
    pub fn apply(self, rgba: &mut [u8]) {
        if matches!(self.scheme, Scheme::Original | Scheme::Theme)
            && !self.invert
            && self.brightness == 100
        {
            return;
        }
        let (paper, ink) = self.palette();
        let table: [[u8; 3]; 256] = std::array::from_fn(|lum| {
            std::array::from_fn(|i| {
                let value =
                    (lum * usize::from(paper[i]) + (255 - lum) * usize::from(ink[i]) + 127) / 255;
                let value = if self.invert { 255 - value } else { value };
                ((value * usize::from(self.brightness) + 50) / 100).min(255) as u8
            })
        });
        for px in rgba.as_chunks_mut::<4>().0 {
            let [r, g, b, _] = *px;
            if self.preserve && r.max(g).max(b) - r.min(g).min(b) > 20 {
                continue;
            }
            if matches!(self.scheme, Scheme::Original | Scheme::Theme) {
                for i in 0..3 {
                    px[i] = table[usize::from(px[i])][i];
                }
            } else {
                let lum =
                    (54 * usize::from(r) + 183 * usize::from(g) + 19 * usize::from(b) + 128) >> 8;
                px[..3].copy_from_slice(&table[lum]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn latex_tints_leave_alpha_and_figures_alone() {
        for scheme in [
            Scheme::Sepia,
            Scheme::Nord,
            Scheme::Solarized,
            Scheme::Custom,
            Scheme::Dark,
            Scheme::Original,
        ] {
            let style = Style {
                scheme,
                ..Style::default()
            };
            let mut pixels = [255, 255, 255, 125, 0, 0, 0, 23, 230, 42, 17, 255];
            style.apply(&mut pixels);
            let (bg, fg) = style.palette();
            assert_eq!(pixels[..3], bg);
            assert_eq!(pixels[4..7], fg);
            assert_eq!(pixels[3], 125);
            assert_eq!(pixels[7..], [23, 230, 42, 17, 255]);
        }
    }
    #[test]
    fn latex_preview_accepts_hex_colors_and_bounds_brightness() {
        let style=Style::parse(&Json::parse(r##"{"scheme":"custom","background":"#FEEDD0","foreground":"#000000","brightness":50,"invert":true,"preserveColors":false}"##).unwrap()).unwrap();
        assert_eq!(style.background, [254, 237, 208]);
        let mut px = [0, 0, 0, 255];
        style.apply(&mut px);
        assert_eq!(px, [128, 128, 128, 255]);
        assert!(Style::parse(&Json::parse(r#"{"brightness":201}"#).unwrap()).is_err());
        assert!(Style::parse(&Json::parse(r##"{"background":"#ZZZZZZ"}"##).unwrap()).is_err());
    }
}
