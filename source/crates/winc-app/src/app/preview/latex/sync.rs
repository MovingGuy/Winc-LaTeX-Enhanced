//! 显式定位只在用户请求时启动系统 CLI。旧文档、旧构建或旧查询的应答全部丢弃。
use super::*;
use cpui_render::Rect;
use winc_editor::latex::sync::{self, Hit, Source};

pub(super) enum Answer {
    Pdf(Hit),
    Editor(Source),
}
pub(super) struct Reply {
    doc: DocumentId,
    revision: u64,
    query: u64,
    value: Result<Answer, String>,
}
impl App {
    pub(in crate::app) fn latex_source_at(&mut self, x: f32, y: f32) -> bool {
        let Some(pos) = self.preview.pdf.page_at(x, y) else {
            return false;
        };
        self.latex_query(Some(pos))
    }

    pub(super) fn latex_query(&mut self, click: Option<(usize, f32, f32)>) -> bool {
        let Some((doc, pdf, revision)) = self.latex_pdf() else {
            return false;
        };
        let pdf = pdf.to_owned();
        let Some(active) = self.editor.active() else {
            return false;
        };
        let Some(path) = active.path.clone() else {
            return false;
        };
        let (line, col) = active.text().pos_to_line_col(active.selection.head);
        let latex = &mut self.preview.latex;
        let Some(build) = latex.builds.get_mut(&doc) else {
            return false;
        };
        let Some(dir) = build.sync_dir.clone() else {
            return false;
        };
        let fallback = build.synctex.clone();
        let target = if let Some((page, u, v)) = click {
            let Some(Ok(pages)) = &self.preview.pdf.pages else {
                return false;
            };
            let Some(size) = pages.get(page) else {
                return false;
            };
            Some((page, sync::paper(*size, build.angle(page), (u, v))))
        } else {
            None
        };
        if self.preview.pdf.reopening {
            return false;
        }
        latex.serial += 1;
        let query = latex.serial;
        let cancel = Cancel::default();
        if let Some((_, old)) = build.query.replace((query, cancel.clone())) {
            old.cancel();
        }
        let sender = latex.sender.clone();
        let proxy = self.link.proxy.clone();
        let shell = self.format.formatter.shell().clone();
        winc_editor::background::spawn_blocking(move || {
            let value = if let Some((page, (x, y))) = target {
                sync::edit(&shell, &dir, &pdf, page, (x, y), &cancel)
                    .or_else(|e| {
                        let (path, line) = fallback
                            .as_ref()
                            .and_then(|s| s.inverse(page, x, y))
                            .ok_or(e)?;
                        Ok(Source {
                            path,
                            line,
                            column: 1,
                        })
                    })
                    .and_then(|s| {
                        if !winc_backend::is_remote(&s.path)
                            && winc_backend::fs::is_file(&s.path)
                            && s.path.extension().is_some_and(|ext| {
                                ["tex", "ltx", "sty", "cls", "bib", "dtx", "bbl", "tikz"]
                                    .iter()
                                    .any(|e| ext.eq_ignore_ascii_case(e))
                            })
                        {
                            Ok(Answer::Editor(s))
                        } else {
                            Err("SyncTeX: invalid source".into())
                        }
                    })
            } else {
                let source = Source {
                    path,
                    line: line + 1,
                    column: col + 1,
                };
                sync::view(&shell, &dir, &pdf, &source, &cancel)
                    .or_else(|e| {
                        let (page, x, y) = fallback
                            .as_ref()
                            .and_then(|s| s.forward(&source.path, source.line))
                            .ok_or(e)?;
                        Ok(Hit {
                            page,
                            at: (x, y),
                            bounds: [x - 3., y - 9., x + 12., y + 3.],
                        })
                    })
                    .map(Answer::Pdf)
            };
            if !cancel.is_cancelled()
                && sender
                    .send(Done::Located(Reply {
                        doc,
                        revision,
                        query,
                        value,
                    }))
                    .is_ok()
                && let Some(proxy) = proxy
            {
                let _ = proxy.send_event(UserEvent::Latex);
            }
        });
        true
    }
    pub(super) fn latex_located(&mut self, reply: Reply) {
        let Reply {
            doc,
            revision,
            query,
            value,
        } = reply;
        if self.latex_pdf().map(|(id, _, rev)| (id, rev)) != Some((doc, revision)) {
            return;
        }
        let Some(build) = self.preview.latex.builds.get_mut(&doc) else {
            return;
        };
        if build.query.as_ref().map(|(q, _)| *q) != Some(query) {
            return;
        }
        build.query = None;
        match value {
            Ok(Answer::Editor(source)) => {
                self.show_tex_source(&source.path, source.line, source.column)
            }
            Ok(Answer::Pdf(hit)) => {
                let pdf = &mut self.preview.pdf;
                let Some(Ok(pages)) = &pdf.pages else { return };
                let Some(&size) = pages.get(hit.page) else {
                    return;
                };
                let angle = build.angle(hit.page);
                let [l, t, r, b] = hit.bounds;
                let (x0, y0) = sync::display(size, angle, (l, t));
                let (x1, y1) = sync::display(size, angle, (r, b));
                let rect = Rect::new(x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs());
                pdf.reveal_tex(hit.page, sync::display(size, angle, hit.at), rect);
                if let Some(active) = self.editor.active() {
                    pdf.synced = Some((doc, revision, active.scroll_line.to_bits()));
                }
                self.request_redraw();
            }
            Err(error) => self.flash(error),
        }
    }
}
impl Build {
    pub(super) fn angle(&self, page: usize) -> u16 {
        self.rotations.get(page).copied().unwrap_or(0)
    }
}
