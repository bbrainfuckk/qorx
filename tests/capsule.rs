use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn unique_temp_dir() -> PathBuf {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before unix epoch")
        .as_nanos();
    let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!(
        "qorx-capsule-test-{}-{suffix}-{sequence}",
        std::process::id()
    ))
}

fn run_json(args: &[&str], qorx_home: &Path, sidecar: Option<&Path>) -> serde_json::Value {
    let mut command = Command::new(env!("CARGO_BIN_EXE_qorx"));
    command.args(args).env("QORX_HOME", qorx_home);
    if let Some(path) = sidecar {
        command.env("QORX_SIDECAR_PATH", path);
    }
    let output = command
        .output()
        .unwrap_or_else(|err| panic!("run qorx {args:?}: {err}"));
    assert!(
        output.status.success(),
        "qorx {args:?} failed: status={:?} stderr={} stdout={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&output.stdout).unwrap_or_else(|err| {
        panic!(
            "parse qorx {args:?} JSON: {err}\nstdout={}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn run_text(args: &[&str], qorx_home: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_qorx"))
        .args(args)
        .env("QORX_HOME", qorx_home)
        .output()
        .unwrap_or_else(|err| panic!("run qorx {args:?}: {err}"));
    assert!(
        output.status.success(),
        "qorx {args:?} failed: status={:?} stderr={} stdout={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    String::from_utf8(output.stdout).expect("stdout is utf8")
}

fn run_json_in_dir(args: &[&str], qorx_home: &Path, cwd: &Path, home: &Path) -> serde_json::Value {
    let _ = home;
    let output = Command::new(env!("CARGO_BIN_EXE_qorx"))
        .args(args)
        .current_dir(cwd)
        .env("QORX_HOME", qorx_home)
        .output()
        .unwrap_or_else(|err| panic!("run qorx {args:?}: {err}"));
    assert!(
        output.status.success(),
        "qorx {args:?} failed: status={:?} stderr={} stdout={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&output.stdout).unwrap_or_else(|err| {
        panic!(
            "parse qorx {args:?} JSON: {err}\nstdout={}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

#[test]
fn capsule_points_to_folder_memory_and_sidecar_with_tiny_prompt() {
    let root = unique_temp_dir();
    let qorx_home = root.join("qorx-home");
    let brain = root.join("brain");
    let notes = brain.join("notes");
    let secrets = brain.join("secrets");
    fs::create_dir_all(&notes).expect("create notes");
    fs::create_dir_all(&secrets).expect("create secrets");
    fs::create_dir_all(&qorx_home).expect("create qorx home");
    fs::write(
        notes.join("rag.md"),
        "The RAG brain capsule keeps exact evidence local while the model sees a tiny pointer for B2C savings.\nThe capsule supports project folders, note vaults, and exported database folders.",
    )
    .expect("write rag note");
    fs::write(
        secrets.join("api-key.md"),
        "superhidden credential should never appear in the default capsule index",
    )
    .expect("write secret note");
    // A note saved on one computer, carried to this one in a sidecar.
    let other_computer = root.join("other-computer");
    let sidecar = root.join("notes-to-go.pb");
    let _ = run_json(
        &[
            "memory",
            "create",
            "decision",
            "Invoices are rounded on every line, never on the total.",
        ],
        &other_computer,
        None,
    );
    let saved = run_json(
        &["sidecar", "--save", sidecar.to_str().unwrap()],
        &other_computer,
        None,
    );
    assert_eq!(saved["found"], true);
    assert_eq!(saved["metadata"]["notes"], 1);

    let memory = run_json(
        &[
            "memory",
            "create",
            "decision",
            "B2C capsule mode includes Marvin memory as local indexed evidence only.",
        ],
        &qorx_home,
        None,
    );
    assert_eq!(memory["schema"], "qorx.memory.v1");

    let capsule = run_json(
        &[
            "capsule",
            "create",
            brain.to_str().unwrap(),
            "--include-memory",
            "--include-sidecar",
            "--max-files",
            "64",
        ],
        &qorx_home,
        Some(&sidecar),
    );
    assert_eq!(capsule["schema"], "qorx.capsule.v1");
    assert!(capsule["handle"].as_str().unwrap().starts_with("qorx://c/"));
    assert!(capsule["visible_tokens"].as_u64().unwrap() < 90);
    assert!(
        capsule["indexed_tokens"].as_u64().unwrap() > capsule["visible_tokens"].as_u64().unwrap()
    );
    assert!(capsule["context_reduction_x"].as_f64().unwrap() > 1.0);
    assert_eq!(capsule["sources"].as_array().unwrap().len(), 3);
    assert!(!capsule["prompt_block"]
        .as_str()
        .unwrap()
        .contains("superhidden credential"));
    assert!(!serde_json::to_string(&capsule)
        .unwrap()
        .contains("superhidden credential"));

    let prompt_block = run_text(&["capsule", "session", "--block"], &qorx_home);
    assert!(prompt_block.starts_with("QORX_CAPSULE qorx://c/"));
    assert!(prompt_block.contains("est=char4"));
    assert!(prompt_block.contains("b2c=accounting"));
    assert!(!prompt_block.contains("RAG brain capsule keeps exact evidence"));

    let supported = run_json(
        &["capsule", "strict-answer", "rag brain capsule b2c pointer"],
        &qorx_home,
        None,
    );
    assert_eq!(supported["schema"], "qorx.capsule.strict-answer.v1");
    assert_ne!(supported["answer"]["coverage"], "not_found");
    assert!(supported["answer"]["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["path"].as_str().unwrap().contains("rag.md")));

    let memory_supported = run_json(
        &["capsule", "strict-answer", "marvin memory b2c capsule"],
        &qorx_home,
        None,
    );
    assert_ne!(memory_supported["answer"]["coverage"], "not_found");
    assert!(memory_supported["answer"]["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["path"].as_str().unwrap().starts_with("qorx-memory/")));

    let carried = run_json(
        &["capsule", "strict-answer", "invoices rounded every line"],
        &qorx_home,
        None,
    );
    assert_ne!(carried["answer"]["coverage"], "not_found");
    assert!(carried["answer"]["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["path"].as_str().unwrap().starts_with("qorx-sidecar/")));

    let missing = run_json(
        &["capsule", "strict-answer", "superhidden credential"],
        &qorx_home,
        None,
    );
    assert_eq!(missing["answer"]["coverage"], "not_found");
    assert_eq!(missing["answer"]["answer"], "");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn bootstrap_loads_cosmos_capsule_for_selected_folder_without_provider_calls() {
    let root = unique_temp_dir();
    let home = root.join("user");
    let qorx_home = root.join("qorx-home");
    let project = root.join("project");
    fs::create_dir_all(home.join("Documents").join("brain")).expect("create home brain");
    fs::create_dir_all(&qorx_home).expect("create qorx home");
    fs::create_dir_all(&project).expect("create project");
    fs::write(
        project.join("README.md"),
        "Qorx bootstrap loads this project folder into a local cosmos capsule.",
    )
    .expect("write project readme");

    let report = run_json_in_dir(
        &[
            "bootstrap",
            "--json",
            "--no-integrations",
            "--path",
            project.to_str().unwrap(),
        ],
        &qorx_home,
        &project,
        &home,
    );

    assert_eq!(report["schema"], "qorx.bootstrap.v1");
    assert_eq!(report["message"], "Qorx cosmos capsule is loaded");
    assert!(report["prompt_block"]
        .as_str()
        .unwrap()
        .starts_with("QORX_CAPSULE qorx://c/"));
    assert_eq!(report["cosmos"]["loaded"], true);
    assert!(
        report["cosmos"]["capsule"]["visible_tokens"]
            .as_u64()
            .unwrap()
            < 90
    );
    assert!(report["next"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item.as_str().unwrap().contains("another project")));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn capsule_handle_is_stable_for_same_folder_memory_and_sidecar() {
    let root = unique_temp_dir();
    let qorx_home = root.join("qorx-home");
    let project = root.join("project");
    fs::create_dir_all(&project).expect("create project");
    fs::create_dir_all(&qorx_home).expect("create qorx home");
    fs::write(
        project.join("notes.md"),
        "Stable capsule handles are required so warmed cache and pointer reuse can work.",
    )
    .expect("write notes");

    let _ = run_json(
        &[
            "memory",
            "create",
            "decision",
            "stable capsule memory must hash deterministically",
        ],
        &qorx_home,
        None,
    );
    let sidecar = root.join("sidecar.pb");
    let _ = run_json(
        &["sidecar", "--save", sidecar.to_str().unwrap()],
        &qorx_home,
        None,
    );

    let first = run_json(
        &[
            "capsule",
            "create",
            project.to_str().unwrap(),
            "--include-memory",
            "--include-sidecar",
        ],
        &qorx_home,
        Some(&sidecar),
    );
    let second = run_json(
        &[
            "capsule",
            "create",
            project.to_str().unwrap(),
            "--include-memory",
            "--include-sidecar",
        ],
        &qorx_home,
        Some(&sidecar),
    );

    assert_eq!(first["handle"], second["handle"]);
    assert_eq!(first["index_sha256"], second["index_sha256"]);
    // The note is saved here and in the sidecar too. It counts once, so the sidecar adds only its facts.
    assert_eq!(first["sources"][1]["quarks"], 1);
    assert_eq!(first["sources"][2]["quarks"], 1);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn sidecar_leaves_other_files_alone_and_a_damaged_one_stops_nothing() {
    let root = unique_temp_dir();
    let qorx_home = root.join("qorx-home");
    let project = root.join("project");
    fs::create_dir_all(&project).expect("create project");
    fs::write(project.join("notes.md"), "This project still loads.").expect("write notes");
    let file = root.join("thesis.txt");
    fs::write(&file, "not a sidecar").expect("write other file");

    let refusal = |out: &Path| {
        let output = Command::new(env!("CARGO_BIN_EXE_qorx"))
            .args(["sidecar", "--save", out.to_str().unwrap()])
            .env("QORX_HOME", &qorx_home)
            .output()
            .expect("run qorx sidecar");
        assert!(!output.status.success());
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    assert!(refusal(&file).contains("left alone"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "not a sidecar");
    let empty = root.join("empty.pb");
    assert!(refusal(&empty).contains("no notes"));
    assert!(!empty.exists());

    let report = run_json(&["sidecar"], &qorx_home, Some(&file));
    assert_eq!(report["found"], true);
    assert!(report["problem"].is_string());

    let capsule = run_json(
        &[
            "capsule",
            "create",
            project.to_str().unwrap(),
            "--include-sidecar",
        ],
        &qorx_home,
        Some(&file),
    );
    assert_eq!(capsule["sources"][1]["included"], false);
    assert_eq!(capsule["sources"][1]["note"], report["problem"]);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn indexing_another_project_says_which_one_it_replaced() {
    let root = unique_temp_dir();
    let home = root.join("qorx-home");
    for name in ["one", "two"] {
        fs::create_dir_all(root.join(name)).expect("create project");
        fs::write(root.join(name).join("notes.md"), "Invoices are rounded.").expect("write file");
    }
    let index = |name: &str| run_text(&["index", root.join(name).to_str().unwrap()], &home);
    let one = format!("{}one.", std::path::MAIN_SEPARATOR);

    assert!(!index("one").contains("Qorx Void"));
    assert!(
        !index("one").contains("Qorx Void"),
        "the same project again"
    );
    let two = index("two");
    assert!(two.contains(&one) && two.contains("Qorx Void"), "{two}");
    let _ = fs::remove_dir_all(root);
}
