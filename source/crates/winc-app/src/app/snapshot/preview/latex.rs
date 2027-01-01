//! 分栏 LaTeX 的离屏交互。
use super::*;
use crate::app::input::context_menu::MenuCommand;
use crate::app::preview::latex::LatexAction;

#[test]
fn latex_toolbar_selects_a_recipe_and_cancels_a_build() {
    let dir = sample_folder("latex-recipes");
    let file = dir.join("main.tex");
    std::fs::write(&file, "\\documentclass{article}\n").unwrap();
    let mut app = app_with(&file, false);
    app.format.formatter = winc_editor::format::Formatter::with_vars(vec![]);
    app.set_preview_mode(PreviewMode::Split);
    paint(&mut app);
    let bar = app.hits.latex_status;
    assert!(bar.w > 1.0);
    click(&mut app, (bar.x + 5.0, bar.y + 5.0));
    let Some(MenuTarget::LatexProblems(_, items)) =
        app.overlays.context_menu.as_ref().map(|m| &m.target)
    else {
        panic!("no menu")
    };
    let i = items.iter().position(|a| a.label() == "XeLaTeX").unwrap();
    app.run_menu_command(MenuCommand::PageOption(i));
    assert_eq!(app.state.latex_recipe(&dir), Some("XeLaTeX"));
    app.latex_action(&LatexAction::Cancel);
    assert!(!app.latex_waiting());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
#[ignore = "Requires pdflatex, synctex and the platform PDF backend"]
fn latex_split_real_preview_and_inverse_click() {
    use std::time::{Duration, Instant};
    fn until(app: &mut App, ready: impl Fn(&App) -> bool) {
        let start = Instant::now();
        while !ready(app) {
            app.advance_previews();
            paint(app);
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "{:?}",
                app.latex_status_tip()
            );
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    let dir = sample_folder("latex-split-sync");
    let file = dir.join("main.tex");
    std::fs::write(&file,"\\documentclass{article}\n\\begin{document}\nFirst page.\n\\newpage\nA second page.\n\\end{document}\n").unwrap();
    let mut app = app_with(&file, false);
    app.format.formatter = winc_editor::format::Formatter::with_vars(std::env::vars_os().collect());
    app.set_preview_mode(PreviewMode::Split);
    app.latex_action(&LatexAction::Recipe(Some("pdfLaTeX".into())));
    until(&mut app, |a| !a.preview.pdf.rendered.is_empty());
    let doc = app.editor.active_mut().unwrap();
    doc.selection = winc_core::Selection::point(doc.text().line_col_to_pos(4, 3));
    app.latex_action(&LatexAction::Locate);
    until(&mut app, |a| a.preview.pdf.tex_hit.is_some());
    let (page, hit) = app.preview.pdf.tex_hit.unwrap();
    assert_eq!(page, 1);
    paint(&mut app);
    let rect = app
        .preview
        .pdf
        .tex_pages
        .iter()
        .find(|(i, _)| *i == page)
        .unwrap()
        .1;
    let (x, y) = (
        rect.x + rect.w * (hit.x + 0.02),
        rect.y + rect.h * (hit.y + hit.h * 0.5),
    );
    app.editor.active_mut().unwrap().selection = winc_core::Selection::point(0);
    app.pointer.modifiers = winit::keyboard::ModifiersState::CONTROL;
    click(&mut app, (x, y));
    app.pointer.modifiers = winit::keyboard::ModifiersState::empty();
    until(&mut app, |a| {
        let d = a.editor.active().unwrap();
        d.text().pos_to_line_col(d.selection.head).0 == 4
    });
    use winc_editor::latex::colors::Scheme;
    let (_, pdf, serial) = app.latex_pdf().unwrap();
    let path = pdf.to_owned();
    let bytes = std::fs::read(&path).unwrap();
    app.latex_action(&LatexAction::Scheme(Scheme::Nord));
    paint(&mut app);
    until(&mut app, |a| {
        a.preview
            .pdf
            .rendered
            .values()
            .any(|px| px.rgba[..3] == [46, 52, 64])
    });
    assert_eq!(bytes, std::fs::read(&path).unwrap());
    app.reveal_pdf_tools();
    shoot_if_asked(&mut app, "latex-nord");
    app.latex_action(&LatexAction::FitPage);
    paint(&mut app);
    assert!(app.preview.pdf.zoom <= 1.);
    app.latex_action(&LatexAction::FitWidth);
    assert_eq!(app.preview.pdf.zoom, 1.);
    app.preview.pdf.zoom_motion = None;
    app.preview.pdf.zoom = 1.5;
    paint(&mut app);
    app.preview.pdf.scroll_x = 30.;
    assert!(app.preview.pdf.scroll_to_place(1, 0.08));
    paint(&mut app);
    let old = app.preview.pdf.scroll;
    app.latex_action(&LatexAction::Build);
    until(&mut app, |a| {
        a.latex_pdf().is_some_and(|(_, _, n)| n != serial)
            && !a.preview.pdf.rendered.is_empty()
            && a.preview.pdf.tex_pages.iter().any(|(i, _)| *i == 1)
    });
    assert_eq!(app.latex_style().unwrap().scheme, Scheme::Nord);
    assert_eq!(app.preview.pdf.zoom, 1.5);
    assert!((app.preview.pdf.scroll - old).abs() < 1.);
    assert_eq!(app.preview.pdf.scroll_x, 30.);
    // 在同一窗口正常打开另一份 PDF。检查工具栏、原色和阅读缩放。
    let plain = dir.join("plain.pdf");
    std::fs::copy(&path, &plain).unwrap();
    app.open_path(&plain);
    app.advance_previews();
    paint(&mut app);
    until(&mut app, |a| {
        a.preview
            .pdf
            .rendered
            .values()
            .any(|p| p.rgba[..3] == [255; 3])
    });
    assert!(app.latex_style().is_none());
    assert_eq!(app.preview.pdf.zoom, 1.);
    assert!(app.preview.pdf.tex_pages.is_empty());
    assert!(app.preview.pdf.tex_hit.is_none());
    drop(app);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
#[ignore = "Requires pdflatex and synctex"]
fn latex_project_recipe_waits_for_approval_and_rechecks_changes() {
    use std::time::{Duration, Instant};
    use winc_editor::latex::recipe::Recipes;
    let dir = sample_folder("latex-trust");
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../latex-enhanced/example");
    for relative in [
        ".winc/latex.json",
        "main.tex",
        "chapters/intro.tex",
        "parts/details.tex",
    ] {
        let target = dir.join(relative);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(example.join(relative), target).unwrap();
    }
    let config = dir.join(".winc/latex.json");
    let sample = std::fs::read_to_string(&config).unwrap();
    let file = dir.join("main.tex");
    let child = dir.join("parts/details.tex");
    let mut app = app_with(&dir, false);
    app.open_path(&child);
    app.format.formatter = winc_editor::format::Formatter::with_vars(std::env::vars_os().collect());
    app.set_preview_mode(PreviewMode::Split);
    let id = app.editor.active().unwrap().id;
    let action = LatexAction::Recipe(Some("Two passes".into()));
    let wait = |app: &mut App| {
        let start = Instant::now();
        while app.overlays.alert.is_none() {
            app.poll_latex();
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "{:?}",
                app.latex_status_tip()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    app.latex_action(&action);
    wait(&mut app);
    assert!(!dir.join("build").exists());
    app.overlays.alert = None;
    let token = Recipes::read(&dir)
        .unwrap()
        .plan(app.format.formatter.shell(), &file, &dir, "Two passes")
        .unwrap()
        .approval()
        .unwrap();
    app.latex_rc_approved(id, &config, &token);
    let start = Instant::now();
    while app.latex_pdf().is_none() {
        app.poll_latex();
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            app.latex_status_tip()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = dir.join("build/main.pdf");
    assert_eq!(app.latex_pdf().unwrap().1, output);
    let log = std::fs::read_to_string(dir.join("build/main.log")).unwrap();
    assert!(!log.contains("undefined references"));
    let serial = app.latex_pdf().unwrap().2;
    if std::env::var_os("WINC_SNAPSHOT_DIR").is_some() {
        let frame = Instant::now();
        while !app
            .preview
            .pdf
            .rendered
            .values()
            .any(|px| px.rgba[..3] == [247, 240, 220])
        {
            app.advance_previews();
            paint(&mut app);
            assert!(frame.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(12));
        }
        app.reveal_pdf_tools();
        shoot_if_asked(&mut app, "latex-example");
    }
    // 第一次保存发起一次构建，其余保存合并为一次跟进。
    for _ in 0..8 {
        app.latex_saved(id);
    }
    while app.latex_pdf().unwrap().2 < serial + 2 || app.latex_status().is_some() {
        app.poll_latex();
        app.advance_latex();
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "{:?}",
            app.latex_status_tip()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(app.latex_pdf().unwrap().2, serial + 2);
    let old = std::fs::read(&output).unwrap();
    let chapter = dir.join("chapters/intro.tex");
    std::fs::write(&chapter, "% error in sibling\n\\missingControlSequence\n").unwrap();
    app.latex_saved(id);
    while app.latex_problem_count() == 0 {
        app.poll_latex();
        assert!(
            start.elapsed() < Duration::from_secs(40),
            "{:?}",
            app.latex_status_tip()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(std::fs::read(&output).unwrap(), old);
    assert!(
        app.latex_problem_label(0)
            .subtitle
            .as_deref()
            .unwrap()
            .ends_with("intro.tex:2")
    );
    std::fs::write(
        &config,
        sample.replace("-no-shell-escape", "-halt-on-error"),
    )
    .unwrap();
    app.latex_action(&action);
    wait(&mut app);
    assert_eq!(std::fs::read(&output).unwrap(), old);
    drop(app);
    let _ = std::fs::remove_dir_all(dir);
}
