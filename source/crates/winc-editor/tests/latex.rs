//! 系统 TeX 集成测试，用生产超时和真实文件系统。
#![allow(
    clippy::disallowed_methods,
    reason = "集成测试在本机临时目录创建 TeX 项目"
)]
use std::fs;
use winc_editor::{
    format::Cancel,
    latex::recipe::{BUILTINS, Recipes},
    shell::Shell,
};
#[test]
#[ignore = "Requires TeX Live with latexmk and three engines"]
fn real_latex_recipes_keep_last_good_pair() {
    let project = std::env::temp_dir().join(format!("winc-latex-test-{}", std::process::id()));
    fs::create_dir(&project).unwrap();
    fs::create_dir(project.join(".winc")).unwrap();
    let root = project.join("two words.tex");
    let out = project.join("build here");
    fs::write(
        &root,
        "\\documentclass{article}\n\\begin{document}Test\\end{document}\n",
    )
    .unwrap();
    let shell = Shell::with_vars(std::env::vars_os().collect());
    fs::write(project.join(".winc/latex.json"),r#"{
            "tools":[{"name":"custom","command":"pdflatex","args":["-interaction=nonstopmode","-file-line-error","-synctex=1","-output-directory=%OUTDIR%","%DOC%"]}],
            "recipes":[{"name":"twice","tools":["custom","pdfLaTeX"]}]
        }"#).unwrap();
    let config = Recipes::read(&project).unwrap();
    let plan = |n| config.plan(&shell, &root, &out, n).unwrap();
    assert!(
        plan("twice")
            .approval()
            .unwrap()
            .contains("-file-line-error")
    );
    assert!(plan("latexmk").approval().is_none());
    for engine in BUILTINS.into_iter().chain(["twice"]) {
        let (job, status) = plan(engine)
            .run(&shell, &Cancel::default(), |_| {})
            .unwrap()
            .unwrap();
        assert!(status.pdf, "{engine} {status:?}");
        assert!(job.pdf.exists() && job.synctex.exists());
    }
    let pair = || {
        [
            fs::read(out.join("two words.pdf")).unwrap(),
            fs::read(out.join("two words.synctex.gz")).unwrap(),
        ]
    };
    let old = pair();
    fs::write(
        &root,
        "\\documentclass{article}\n\\begin{document}\\badcmd Text\\end{document}",
    )
    .unwrap();
    let (_, status) = plan("twice")
        .run(&shell, &Cancel::default(), |_| {})
        .unwrap()
        .unwrap();
    assert!(!status.pdf && status.failure.is_some());
    assert!(status.problems.iter().any(|d| d.line == Some(2)));
    assert_eq!(pair(), old);
    let cancel = Cancel::default();
    cancel.cancel();
    assert!(
        plan("twice")
            .run(&shell, &cancel, |_| {})
            .unwrap()
            .is_none()
    );
    assert_eq!(pair(), old);
    fs::remove_dir_all(project).unwrap();
}

#[test]
#[ignore = "Requires pdfLaTeX, SyncTeX and the platform PDF backend"]
fn real_latex_sync_round_trip() {
    use winc_editor::latex::sync;
    let project = std::env::temp_dir().join(format!("winc sync {}", std::process::id()));
    fs::create_dir(&project).unwrap();
    fs::create_dir(project.join("src")).unwrap();
    let root = project.join("main.tex");
    let child = project.join("src/chapter.tex");
    fs::write(&root,"\\documentclass{article}\n\\begin{document}\nOne\n\\newpage\n\\pdfpageattr{/Rotate 90}\n\\input{src/chapter}\n\\end{document}\n").unwrap();
    fs::write(
        &child,
        "% !TEX root = ../main.tex\nHere is the second page.\n",
    )
    .unwrap();
    let shell = Shell::with_vars(std::env::vars_os().collect());
    let cancel = Cancel::default();
    let (job, status) = Recipes::default()
        .plan(&shell, &root, &project.join("output dir"), "pdfLaTeX")
        .unwrap()
        .run(&shell, &cancel, |_| {})
        .unwrap()
        .unwrap();
    assert!(status.pdf);
    let input = sync::Source {
        path: child.clone(),
        line: 2,
        column: 4,
    };
    let hit = sync::view(&shell, &project, &job.pdf, &input, &cancel).unwrap();
    assert_eq!(hit.page, 1);
    let doc = winc_preview::pdf::Document::open(&job.pdf).unwrap();
    assert_eq!(doc.pages().len(), 2);
    assert_eq!(
        winc_preview::pdf::rotations(&fs::read(&job.pdf).unwrap()),
        vec![0, 90]
    );
    let size = doc.pages()[hit.page];
    assert!(size.width > size.height);
    let display = sync::display(size, 90, hit.at);
    let point = sync::paper(size, 90, display);
    let pos = sync::edit(&shell, &project, &job.pdf, hit.page, point, &cancel).unwrap();
    assert_eq!(pos.path, child);
    assert_eq!(pos.line, 2);
    drop(doc);
    fs::remove_dir_all(project).unwrap();
}
