//! 预览工具栏的可用操作。菜单持有打开时的配方，后台刷新不会改变选中项的含义。
use super::*;
use winc_editor::latex::colors::{Scheme, Style};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LatexAction {
    Scheme(Scheme),
    Invert,
    Preserve,
    Brightness(u16),
    FitPage,
    FitWidth,
    Locate,
    Build,
    Cancel,
    Recipe(Option<String>),
}
impl LatexAction {
    pub(in crate::app) fn label(&self) -> &str {
        match self {
            Self::Scheme(s) => match s {
                Scheme::Theme => t!("latex-theme"),
                Scheme::Original => t!("latex-original"),
                Scheme::Dark => t!("latex-dark"),
                Scheme::Sepia => "Sepia",
                Scheme::Nord => "Nord",
                Scheme::Solarized => "Solarized",
                Scheme::Custom => t!("latex-custom"),
            },
            Self::Invert => t!("latex-invert"),
            Self::Preserve => t!("latex-preserve"),
            Self::Brightness(75) => t!("latex-dim"),
            Self::Brightness(100) => t!("latex-normal"),
            Self::Brightness(_) => t!("latex-bright"),
            Self::FitPage => t!("latex-fit-page"),
            Self::FitWidth => t!("latex-fit-width"),
            Self::Locate => t!("latex-locate"),
            Self::Build => t!("latex-recipe-build"),
            Self::Cancel => t!("latex-recipe-cancel"),
            Self::Recipe(name) => name.as_deref().unwrap_or("Winc"),
        }
    }
}
impl App {
    pub(crate) fn latex_style(&self) -> Option<Style> {
        let (id, _, _) = self.latex_pdf()?;
        let build = self.preview.latex.builds.get(&id)?;
        Some(build.style.unwrap_or(build.recipes.style))
    }
    pub(in crate::app) fn show_tex_colors(&mut self) {
        let Some((id, _, _)) = self.latex_pdf() else {
            return;
        };
        let bar = self.preview.pdf.tools.rect;
        let mut list = vec![LatexAction::FitWidth, LatexAction::FitPage];
        list.extend(
            [
                Scheme::Theme,
                Scheme::Original,
                Scheme::Dark,
                Scheme::Sepia,
                Scheme::Nord,
                Scheme::Solarized,
                Scheme::Custom,
            ]
            .map(LatexAction::Scheme),
        );
        list.extend([LatexAction::Invert, LatexAction::Preserve]);
        list.extend([75, 100, 125].map(LatexAction::Brightness));
        self.open_context_menu(MenuTarget::LatexProblems(id, list.into()), (bar.x, bar.y));
    }
    fn latex_project(&self) -> Option<&Path> {
        let (_, path) = self.latex_doc()?;
        self.editor.root().or_else(|| path.parent())
    }
    pub(crate) fn latex_toolbar(&self) -> Option<(String, bool)> {
        let name = self
            .state
            .latex_recipe(self.latex_project()?)
            .unwrap_or("Winc");
        let (status, error) = self.latex_status().unwrap_or_default();
        Some((
            if status.is_empty() {
                format!("{name}  ▾")
            } else {
                format!("{name}  ·  {status}  ▾")
            },
            error,
        ))
    }
    pub(super) fn latex_actions(&self) -> Vec<LatexAction> {
        let mut actions = Vec::new();
        let Some((id, _)) = self.latex_doc() else {
            return actions;
        };
        let build = self.preview.latex.builds.get(&id);
        actions.push(if build.is_some_and(|b| b.running.is_some()) {
            LatexAction::Cancel
        } else {
            LatexAction::Build
        });
        if self.latex_pdf().is_some() {
            actions.push(LatexAction::Locate);
        }
        actions.push(LatexAction::Recipe(None));
        let default = Recipes::default();
        let config = build.map_or(&default, |b| &b.recipes);
        actions.extend(config.names().map(|s| LatexAction::Recipe(Some(s.into()))));
        actions
    }
    pub(in crate::app) fn latex_action_checked(&self, action: &LatexAction) -> Option<bool> {
        match action {
            LatexAction::Scheme(s) => Some(self.latex_style()?.scheme == *s),
            LatexAction::Invert => Some(self.latex_style()?.invert),
            LatexAction::Preserve => Some(self.latex_style()?.preserve),
            LatexAction::Brightness(n) => Some(self.latex_style()?.brightness == *n),
            LatexAction::Recipe(name) => {
                Some(self.state.latex_recipe(self.latex_project()?) == name.as_deref())
            }
            _ => None,
        }
    }
    pub(in crate::app) fn latex_action(&mut self, action: &LatexAction) {
        let Some((id, _)) = self.latex_doc() else {
            return;
        };
        match action {
            LatexAction::FitPage => return self.fit_tex_page(),
            LatexAction::FitWidth => {
                self.zoom_pdf(None, None);
                return;
            }
            LatexAction::Scheme(_)
            | LatexAction::Invert
            | LatexAction::Preserve
            | LatexAction::Brightness(_) => {
                if let Some(build) = self.preview.latex.builds.get_mut(&id) {
                    let style = build.style.get_or_insert(build.recipes.style);
                    match action {
                        LatexAction::Scheme(s) => {
                            style.scheme = *s;
                            style.brightness = 100;
                            style.invert = false;
                        }
                        LatexAction::Brightness(n) => style.brightness = *n,
                        LatexAction::Invert => style.invert = !style.invert,
                        LatexAction::Preserve => style.preserve = !style.preserve,
                        _ => {}
                    }
                }
                self.request_redraw();
                return;
            }
            LatexAction::Locate => {
                self.latex_query(None);
                return;
            }
            LatexAction::Cancel => {
                if let Some(build) = self.preview.latex.builds.get_mut(&id) {
                    if let Some((_, cancel)) = build.running.take() {
                        cancel.cancel();
                    }
                    build.done = true;
                    build.refresh = None;
                    build.progress = None;
                }
                self.request_redraw();
                return;
            }
            LatexAction::Recipe(name) => {
                let Some(project) = self.latex_project().map(Path::to_owned) else {
                    return;
                };
                let name = name.clone();
                self.update_state(move |state| state.set_latex_recipe(&project, name.as_deref()));
            }
            LatexAction::Build => {}
        }
        if let Some(build) = self.preview.latex.builds.get_mut(&id) {
            build.refresh = Some(Refresh::Source);
        }
        self.preview
            .latex
            .asked
            .retain(|(key, _)| !key.ends_with(".winc/latex.json"));
        self.build_latex(id);
        self.request_redraw();
    }
}
