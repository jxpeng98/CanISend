use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

use serde_json::Value;

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(label: &str) -> Self {
        Self(std::env::temp_dir().join(format!(
            "canisend-cli-v4-{label}-{}-{}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        )))
    }

    fn text(&self) -> &str {
        self.0.to_str().expect("test path is UTF-8")
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(arguments: &[&str]) -> std::process::Output {
    Command::new(
        std::env::var_os("CANISEND_TEST_CLI_BINARY")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_canisend").into()),
    )
    .args(arguments)
    .output()
    .expect("canisend binary runs")
}

fn run_json(arguments: &[&str]) -> Value {
    assert_json_output(run(arguments))
}

fn run_json_with_home(arguments: &[&str], home: &Path) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_canisend"))
        .args(arguments)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .output()
        .expect("canisend binary runs with isolated home");
    assert_json_output(output)
}

fn assert_json_output(output: std::process::Output) -> Value {
    assert!(
        output.status.success(),
        "stderr: {}\nstdout: {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        output.stderr.is_empty(),
        "successful JSON command wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert_eq!(stdout.lines().count(), 1, "JSON stdout is one object");
    serde_json::from_str(&stdout).expect("stdout is JSON")
}

fn file_snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, path: &Path, snapshot: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let mut entries = fs::read_dir(path)
            .expect("read snapshot directory")
            .collect::<Result<Vec<_>, _>>()
            .expect("read snapshot entries");
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path).expect("snapshot metadata");
            if metadata.is_dir() {
                visit(root, &path, snapshot);
            } else {
                snapshot.insert(
                    path.strip_prefix(root)
                        .expect("snapshot relative path")
                        .to_owned(),
                    fs::read(path).expect("snapshot file bytes"),
                );
            }
        }
    }

    let mut snapshot = BTreeMap::new();
    visit(root, root, &mut snapshot);
    snapshot
}

#[test]
fn version_truth_remains_bound_to_the_current_source_release() {
    let value = run_json(&["version", "--json"]);
    assert_eq!(value["protocol"], "canisend.agent/v4");
    assert_eq!(value["data"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(value["data"]["product"], "canisend");
    assert_eq!(value["data"]["protocol"], "canisend.agent/v4");
    assert_eq!(value["data"]["workspace_format"], "canisend.workspace/v4");
    assert_eq!(
        value["data"]["resource_format"],
        "canisend.agent-host-resources/v4"
    );
}

#[test]
fn standalone_install_relocation_and_reinstall_preserve_resources_and_workspace() {
    let root = TestDirectory::new("standalone 中文 path");
    let install = root.path().join("installed binary");
    let home = root.path().join("empty home");
    let cwd = root.path().join("unrelated cwd");
    let workspace = root.path().join("user workspace");
    for directory in [&install, &home, &cwd] {
        fs::create_dir_all(directory).expect("isolated directory");
    }
    let binary = install.join(format!("canisend{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_canisend"), &binary).expect("install standalone binary");
    let invoke = |arguments: &[&str]| {
        let mut command = Command::new(&binary);
        command
            .args(arguments)
            .current_dir(&cwd)
            .env_clear()
            .env("PATH", &cwd)
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("TMPDIR", &home)
            .env("TEMP", &home)
            .env("TMP", &home);
        // Windows needs its OS directory, not a developer toolchain or user profile.
        if let Some(system_root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", system_root);
        }
        assert_json_output(command.output().expect("standalone CLI runs"))
    };
    let value = invoke(&["doctor", "--json"]);
    assert_eq!(value["status"], "healthy");
    assert_eq!(value["data"]["resource_manifest"], "verified");
    assert_eq!(value["data"]["embedded_typst"], "verified");
    assert_eq!(value["data"]["runtime_package_downloads"], false);
    assert_eq!(value["data"]["python_required"], false);
    assert_eq!(value["data"]["system_font_scan"], false);
    assert_eq!(value["data"]["render_probe"]["page_count"], 2);

    let workspace_path = workspace.to_str().expect("UTF-8 Workspace path");
    invoke(&["--workspace", workspace_path, "workspace", "init", "--json"]);
    let setup = invoke(&[
        "--workspace",
        workspace_path,
        "host",
        "setup",
        "--host",
        "codex",
        "--json",
    ]);
    let registered = setup["data"]["mcp"]["executable"]
        .as_str()
        .expect("registered standalone executable");
    assert_eq!(
        fs::canonicalize(registered).expect("registered binary"),
        fs::canonicalize(&binary).expect("installed binary")
    );
    let before_uninstall = file_snapshot(&workspace);
    fs::remove_dir_all(&install).expect("uninstall binary only");
    assert!(!binary.exists());
    assert_eq!(file_snapshot(&workspace), before_uninstall);

    fs::create_dir(&install).expect("recreate install directory");
    fs::copy(env!("CARGO_BIN_EXE_canisend"), &binary)
        .expect("reinstall verified same-build binary");
    assert_eq!(invoke(&["doctor", "--json"])["status"], "healthy");
    assert_eq!(
        invoke(&[
            "--workspace",
            workspace_path,
            "host",
            "status",
            "--host",
            "codex",
            "--json",
        ])["data"]["skills"]["state"],
        "up-to-date"
    );
    assert_eq!(
        invoke(&[
            "--workspace",
            workspace_path,
            "workspace",
            "check",
            "--json"
        ])["data"]["ok"],
        true
    );
}

#[test]
fn public_catalogs_are_available_without_a_workspace() {
    let schemas = run_json(&["schema", "list", "--json"]);
    let resources = run_json(&["resource", "list", "--json"]);
    assert!(
        schemas["data"]["schemas"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );
    assert!(
        resources["data"]["resources"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
    );
}

#[test]
fn known_json_error_uses_stdout_only_and_validation_exit_code() {
    let output = run(&["schema", "show", "missing", "--json"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stderr.is_empty());
    let response: Value = serde_json::from_slice(&output.stdout).expect("error response JSON");
    assert_eq!(response["error"]["code"], "schema.not_found");
    assert_eq!(response["ok"], false);
}

#[test]
fn public_help_excludes_every_alpha6_legacy_command_family() {
    for path in canisend_cli::clap_leaf_paths()
        .iter()
        .map(String::as_str)
        .chain([
            "ws upgrade",
            "app show",
            "source list",
            "profile links list",
            "evidence links list",
            "review show",
        ])
    {
        let mut args = path.split_whitespace().collect::<Vec<_>>();
        args.push("--help");
        let output = run(&args);
        assert!(
            output.status.success(),
            "help failed for {path}: {output:?}"
        );
        assert!(output.stderr.is_empty());
        let help = String::from_utf8(output.stdout).unwrap();
        for option in ["--workspace <DIR>", "--json", "--text", "--help"] {
            assert!(help.contains(option), "{path} omits {option}: {help}");
        }
    }
    let help = run(&["--help"]);
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).expect("root help is UTF-8");
    for legacy in [
        "agent",
        "job",
        "content",
        "discovery",
        "task",
        "criteria",
        "match",
        "document",
        "package",
        "render",
        "workflow",
    ] {
        assert!(
            !help
                .lines()
                .any(|line| line.trim_start().starts_with(&format!("{legacy} "))),
            "legacy command `{legacy}` remains public:\n{help}"
        );
    }

    let application_help = run(&["application", "--help"]);
    assert!(application_help.status.success());
    let application_help =
        String::from_utf8(application_help.stdout).expect("Application help is UTF-8");
    assert!(!application_help.contains("generic-plan"));
    assert!(!application_help.contains("generic-compose"));
    assert!(!application_help.contains("generic-approve"));
    assert!(!application_help.contains("generic-export"));

    let profile_help = run(&["profile", "--help"]);
    assert!(profile_help.status.success());
    let profile_help = String::from_utf8(profile_help.stdout).expect("Profile help is UTF-8");
    assert!(profile_help.contains("association"));
    assert!(!profile_help.contains("source-list"));
}

#[test]
fn output_flags_are_global_explicit_and_keep_mcp_stdio_clean() {
    let default = run_json(&["version"]);
    for args in [["--json", "version"], ["version", "--json"]] {
        assert_eq!(run_json(&args), default);
    }
    for args in [["--text", "version"], ["version", "--text"]] {
        let output = run(&args);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains(env!("CARGO_PKG_VERSION")));
        assert!(serde_json::from_str::<Value>(&text).is_err());
    }
    let error = run(&["--text", "schema", "show", "missing"]);
    assert_eq!(error.status.code(), Some(3));
    assert!(error.stdout.is_empty());
    assert!(String::from_utf8_lossy(&error.stderr).contains("schema.not_found"));
    let conflicting = run(&["--text", "version", "--json"]);
    assert_eq!(conflicting.status.code(), Some(2));
    assert!(conflicting.stdout.is_empty());

    let workspace = TestDirectory::new("output-mode-no-mcp-start");
    for mode in ["--text", "--json"] {
        let output = run(&["-w", workspace.text(), "mcp", "serve", mode]);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("JSON-RPC"));
        assert!(!workspace.path().exists());
    }
}

#[test]
fn legacy_commands_fail_before_workspace_discovery_or_mutation() {
    let workspace = TestDirectory::new("legacy-refusal");
    fs::create_dir_all(workspace.path().join(".canisend")).expect("legacy fixture directory");
    fs::write(
        workspace.path().join("canisend.toml"),
        b"format = \"canisend.workspace/v3\"\nprivate = \"LEGACY-SENTINEL\"\n",
    )
    .expect("legacy config fixture");
    fs::write(
        workspace.path().join(".canisend/state.sqlite3"),
        b"LEGACY-DATABASE-SENTINEL",
    )
    .expect("legacy database fixture");
    let before = file_snapshot(workspace.path());

    for command in [
        vec!["job", "list", "--json"],
        vec!["agent", "capabilities", "--json"],
        vec![
            "application",
            "generic-plan",
            "--application",
            "019f3e88-6630-7000-8000-000000000001",
            "--candidate",
            "/does/not/exist.json",
            "--json",
        ],
    ] {
        let mut arguments = vec!["--workspace", workspace.text()];
        arguments.extend(command);
        let output = run(&arguments);
        assert_eq!(output.status.code(), Some(4));
        assert!(output.stderr.is_empty());
        let response: Value =
            serde_json::from_slice(&output.stdout).expect("legacy refusal is JSON");
        assert_eq!(response["protocol"], "canisend.agent/v4");
        assert_eq!(response["operation"], "compatibility.refuse");
        assert_eq!(response["status"], "unsupported-legacy-surface");
        assert_eq!(response["error"]["code"], "compatibility.unavailable");
        assert_eq!(response["error"]["details"]["mutation_attempted"], false);
        assert_eq!(response["submission_performed"], false);
        assert_eq!(file_snapshot(workspace.path()), before);
    }

    let missing = TestDirectory::new("legacy-refusal-missing");
    let output = run(&[
        "--workspace",
        missing.text(),
        "task",
        "show",
        "019f3e88-6630-7000-8000-000000000001",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(4));
    assert!(!missing.path().exists(), "refusal created a Workspace path");
}

#[test]
fn workspace_v4_initialize_check_backup_restore_and_repair_round_trip() {
    let workspace = TestDirectory::new("workspace");
    let backup = TestDirectory::new("backup");
    let restored = TestDirectory::new("restored");

    let initialized = run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);
    let status = run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "status",
        "--json",
    ]);
    let check = run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "check",
        "--json",
    ]);
    let backup_result = run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "backup",
        backup.text(),
        "--json",
    ]);
    let restore_result = run_json(&[
        "workspace",
        "restore",
        backup.text(),
        restored.text(),
        "--json",
    ]);
    let repair_result = run_json(&[
        "--workspace",
        restored.text(),
        "workspace",
        "repair",
        "--json",
    ]);

    assert_eq!(initialized["operation"], "workspace.initialize.commit");
    assert_eq!(status["data"]["workspace_format"], "canisend.workspace/v4");
    assert_eq!(check["data"]["ok"], true);
    assert_eq!(backup_result["operation"], "workspace.backup.commit");
    assert_eq!(restore_result["operation"], "workspace.restore.commit");
    assert_eq!(repair_result["operation"], "workspace.repair.commit");
    assert_eq!(
        restore_result["data"]["workspace_id"],
        status["data"]["workspace_id"]
    );
}

#[test]
fn workspace_v4_discovers_parent_and_explicit_marker_without_mutation_on_missing() {
    let workspace = TestDirectory::new("workspace-discovery");
    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);

    let nested = workspace.path().join("projects/example");
    fs::create_dir_all(&nested).expect("nested fixture directory");
    let nested_status = assert_json_output(
        Command::new(env!("CARGO_BIN_EXE_canisend"))
            .args(["workspace", "status", "--json"])
            .current_dir(&nested)
            .output()
            .expect("canisend discovers a parent Workspace"),
    );
    let marker = workspace.path().join("canisend.toml");
    let marker_status = run_json(&[
        "--workspace",
        marker.to_str().expect("marker path is UTF-8"),
        "workspace",
        "status",
        "--json",
    ]);
    assert_eq!(nested_status["operation"], "workspace.status");
    assert_eq!(nested_status["data"], marker_status["data"]);
    assert_eq!(
        nested_status["data"]["workspace_format"],
        "canisend.workspace/v4"
    );

    let missing = TestDirectory::new("workspace-discovery-missing");
    fs::create_dir_all(missing.path()).expect("missing Workspace fixture directory");
    fs::write(missing.path().join("sentinel.txt"), b"UNCHANGED")
        .expect("missing Workspace sentinel");
    let before = file_snapshot(missing.path());
    let missing_marker = missing.path().join("canisend.toml");
    let output = run(&[
        "--workspace",
        missing_marker
            .to_str()
            .expect("missing marker path is UTF-8"),
        "workspace",
        "status",
        "--json",
    ]);
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stderr.is_empty());
    let response: Value =
        serde_json::from_slice(&output.stdout).expect("missing Workspace response is JSON");
    assert_eq!(response["operation"], "workspace.status");
    assert_eq!(response["error"]["code"], "workspace.not_found");
    assert_eq!(file_snapshot(missing.path()), before);
}

#[test]
fn workspace_v4_host_setup_status_and_remove_work_without_the_app() {
    let workspace = TestDirectory::new("host-workflows");
    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);

    for (host, manifest, skill_root) in [
        ("codex", ".agents/canisend-agent-v4.json", ".agents/skills"),
        ("claude", ".claude/canisend-agent-v4.json", ".claude/skills"),
    ] {
        let setup = run_json(&[
            "--workspace",
            workspace.text(),
            "host",
            "setup",
            "--host",
            host,
            "--json",
        ]);
        assert_eq!(setup["operation"], "host.setup");
        assert_eq!(setup["status"], "ready");
        assert_eq!(setup["data"]["host"], host);
        assert_eq!(setup["data"]["scope"], "project");
        assert_eq!(setup["data"]["skills"]["state"], "installed");
        assert_eq!(setup["data"]["mcp"]["transport"], "stdio");
        assert_eq!(
            setup["data"]["mcp"]["tools"].as_array().map(Vec::len),
            Some(canisend_app::CANISEND_MCP_TOOLS.len())
        );
        assert_eq!(
            setup["data"]["mcp"]["read_only_tools"]
                .as_array()
                .map(Vec::len),
            Some(canisend_app::CANISEND_MCP_READ_ONLY_TOOLS.len())
        );
        assert_eq!(
            setup["data"]["mcp"]["guarded_write_tools"]
                .as_array()
                .map(Vec::len),
            Some(canisend_app::CANISEND_MCP_GUARDED_WRITE_TOOLS.len())
        );
        assert_eq!(setup["data"]["mcp_configuration_mutated"], false);
        assert!(workspace.path().join(manifest).is_file());
        assert!(workspace.path().join(skill_root).is_dir());
        let registration = setup["data"]["mcp"]["registration_command"]
            .as_str()
            .expect("Codex and Claude have registration commands");
        assert!(registration.contains("canisend"));
        assert!(registration.contains("mcp serve"));

        let status = run_json(&[
            "--workspace",
            workspace.text(),
            "host",
            "status",
            "--host",
            host,
            "--json",
        ]);
        assert_eq!(status["next_actions"][0]["action"], "host.reconnect");
        assert_eq!(status["operation"], "host.status");
        assert_eq!(status["status"], "ready");
        assert_eq!(status["data"]["scope"], "project");
        assert_eq!(status["data"]["skills"]["state"], "up-to-date");
        assert_eq!(status["data"]["mcp_configuration_mutated"], false);
    }
    let agy = run_json(&[
        "--workspace",
        workspace.text(),
        "host",
        "setup",
        "--host",
        "antigravity",
        "--json",
    ]);
    assert_eq!(agy["data"]["skills"]["state"], "up-to-date");
    assert_eq!(
        agy["data"]["mcp"]["configuration_target"],
        ".agents/mcp_config.json"
    );
    let snippet: Value = serde_json::from_str(
        agy["data"]["mcp"]["configuration_snippet"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        snippet["mcpServers"]["canisend"]["args"],
        serde_json::json!([
            "--workspace",
            agy["data"]["mcp"]["workspace"],
            "mcp",
            "serve"
        ])
    );
    assert!(!workspace.path().join(".agents/mcp_config.json").exists());
    assert!(!workspace.path().join(".codex/config.toml").exists());
    assert!(!workspace.path().join(".mcp.json").exists());

    let removed = run_json(&[
        "--workspace",
        workspace.text(),
        "host",
        "remove",
        "--host",
        "codex",
        "--json",
    ]);
    assert_eq!(removed["operation"], "host.remove");
    assert_eq!(removed["status"], "removed");
    assert_eq!(removed["data"]["scope"], "project");
    assert_eq!(removed["data"]["mcp_configuration_removed"], false);
    assert!(
        !workspace
            .path()
            .join(".agents/canisend-agent-v4.json")
            .exists()
    );
    assert!(
        workspace
            .path()
            .join(".claude/canisend-agent-v4.json")
            .is_file()
    );

    let global_home = TestDirectory::new("host-global-home");
    fs::create_dir_all(global_home.path()).expect("isolated global home");
    for (host, manifest) in [
        ("codex", ".agents/canisend-agent-v4.json"),
        ("antigravity", ".gemini/config/canisend-agent-v4.json"),
    ] {
        let global_setup = run_json_with_home(
            &[
                "--workspace",
                workspace.text(),
                "host",
                "setup",
                "--host",
                host,
                "--scope",
                "global",
                "--json",
            ],
            global_home.path(),
        );
        assert_eq!(global_setup["data"]["scope"], "global");
        assert!(global_home.path().join(manifest).is_file());
        assert!(!workspace.path().join(manifest).exists());

        let global_status = run_json_with_home(
            &[
                "--workspace",
                workspace.text(),
                "host",
                "status",
                "--host",
                host,
                "--scope",
                "global",
                "--json",
            ],
            global_home.path(),
        );
        assert_eq!(global_status["status"], "ready");
        assert_eq!(global_status["data"]["scope"], "global");

        let global_removed = run_json_with_home(
            &[
                "--workspace",
                workspace.text(),
                "host",
                "remove",
                "--host",
                host,
                "--scope",
                "global",
                "--json",
            ],
            global_home.path(),
        );
        assert_eq!(global_removed["status"], "removed");
        assert_eq!(global_removed["data"]["scope"], "global");
        assert!(!global_home.path().join(manifest).exists());
    }
}

#[test]
fn host_setup_validates_inputs_and_refuses_pre_v4_resources_without_mutation() {
    let workspace = TestDirectory::new("host-refusal");
    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);

    let invalid_executable = run(&[
        "--workspace",
        workspace.text(),
        "host",
        "setup",
        "--host",
        "codex",
        "--executable",
        "/does/not/exist/canisend",
        "--json",
    ]);
    assert!(!invalid_executable.status.success());
    assert!(!workspace.path().join(".agents").exists());

    let old_skill = workspace
        .path()
        .join(".agents/skills/canisend-application/SKILL.md");
    fs::create_dir_all(old_skill.parent().expect("old skill directory"))
        .expect("create pre-v4 fixture directory");
    fs::write(&old_skill, b"PRE-V4-SENTINEL").expect("write pre-v4 fixture");
    let before = file_snapshot(workspace.path());
    let output = run(&[
        "--workspace",
        workspace.text(),
        "host",
        "setup",
        "--host",
        "codex",
        "--json",
    ]);
    assert!(!output.status.success());
    let response: Value = serde_json::from_slice(&output.stdout).expect("refusal JSON");
    assert_eq!(response["operation"], "host.setup");
    assert!(
        response["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("unsupported pre-v4 host resources"))
    );
    assert_eq!(file_snapshot(workspace.path()), before);
    assert!(
        !workspace
            .path()
            .join(".agents/canisend-agent-v4.json")
            .exists()
    );
}

#[test]
fn host_permission_guidance_is_not_a_grant_or_host_config_write() {
    let workspace = TestDirectory::new("host-permissions");
    run_json(&["-w", workspace.text(), "ws", "init", "--no-skills"]);
    fs::create_dir_all(workspace.path().join(".codex")).unwrap();
    let config = workspace.path().join(".codex/config.toml");
    fs::write(
        &config,
        b"# USER POLICY\n[mcp_servers.personal]\ncommand = \"personal\"\n",
    )
    .unwrap();
    fs::write(workspace.path().join("AGENTS.md"), b"USER INSTRUCTIONS").unwrap();
    let before = file_snapshot(workspace.path());
    for extra in [
        vec!["--host", "codex", "--guided", "--text"], // No TTY: never consume piped consent.
        vec!["--host", "claude", "--permission-profile", "guarded"],
        vec!["--host", "generic", "--permission-profile", "guarded"],
        vec!["--host", "codex", "--permission-profile", "unknown"],
    ] {
        let mut arguments = vec!["-w", workspace.text(), "host", "setup"];
        arguments.extend(extra);
        assert!(!run(&arguments).status.success());
        assert_eq!(file_snapshot(workspace.path()), before);
    }
    let setup = run_json(&[
        "-w",
        workspace.text(),
        "host",
        "setup",
        "--host",
        "codex",
        "--permission-profile",
        "guarded",
    ]);
    assert_eq!(
        setup["data"]["mcp"]["permission_plan"]["profile"],
        "guarded"
    );
    assert_eq!(
        setup["data"]["mcp"]["permission_plan"]["grants_consent"],
        false
    );
    assert_eq!(setup["data"]["mcp_configuration_mutated"], false);
    assert_eq!(setup["data"]["effective_permissions_verified"], false);
    assert_eq!(setup["data"]["mcp"]["registration_command"], Value::Null);
    assert!(
        workspace
            .path()
            .join(".agents/skills/canisend-workspace/SKILL.md")
            .is_file()
    );
    let installed = file_snapshot(workspace.path());
    for (path, bytes) in before {
        assert_eq!(
            installed.get(&path),
            Some(&bytes),
            "preserve {}",
            path.display()
        );
    }
    // Status reports the requested plan, never guesses a stored grant or effective Host policy.
    let status = run_json(&["-w", workspace.text(), "host", "status", "--host", "codex"]);
    assert_eq!(
        status["data"]["mcp"]["permission_plan"]["profile"],
        "strict"
    );
    assert_eq!(status["data"]["effective_permissions_verified"], false);
    let status_guarded = run_json(&[
        "-w",
        workspace.text(),
        "host",
        "status",
        "--host",
        "codex",
        "--permission-profile",
        "guarded",
    ]);
    assert_eq!(status_guarded["data"]["mcp"], setup["data"]["mcp"]);
    assert_eq!(file_snapshot(workspace.path()), installed);
    let text = run(&[
        "-w",
        workspace.text(),
        "host",
        "status",
        "--host",
        "codex",
        "--permission-profile",
        "guarded",
        "--text",
    ]);
    assert!(text.status.success());
    let output = String::from_utf8(text.stdout).unwrap();
    assert!(output.contains("no consent granted"));
    assert!(output.contains("[mcp_servers.canisend.tools.canisend_export_prepare_commit]"));
    assert_eq!(file_snapshot(workspace.path()), installed);
}

#[test]
fn workspace_v4_holds_generic_and_academic_applications_together() {
    let workspace = TestDirectory::new("mixed-pack");
    let candidates = TestDirectory::new("mixed-pack-candidates");
    fs::create_dir_all(candidates.path()).expect("candidate directory");
    let generic_candidate = candidates.path().join("generic.json");
    let academic_candidate = candidates.path().join("academic.json");
    write_application_candidate(
        &generic_candidate,
        "Community programme",
        "organization",
        "Example Foundation",
        "Applicants must provide a project narrative.",
        "format",
    );
    write_application_candidate(
        &academic_candidate,
        "Research fellowship",
        "institution",
        "Example University",
        "Applicants must submit an academic CV.",
        "qualification",
    );

    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);
    let generic = create_application(
        &workspace,
        "org.canisend.generic-application",
        &generic_candidate,
    );
    let academic = create_application(&workspace, "org.canisend.academic-job", &academic_candidate);
    assert_eq!(generic["operation"], "application.create.commit");
    assert_eq!(academic["operation"], "application.create.commit");

    let listed = run_json(&[
        "--workspace",
        workspace.text(),
        "application",
        "list",
        "--json",
    ]);
    assert_eq!(listed["data"].as_array().map(Vec::len), Some(2));
    let academic_id = academic["data"]["stored"]["snapshot"]["application"]["id"]
        .as_str()
        .expect("academic Application ID");
    let shown = run_json(&[
        "--workspace",
        workspace.text(),
        "application",
        "show",
        "--application",
        academic_id,
        "--json",
    ]);
    assert_eq!(
        shown["data"]["snapshot"]["pack"]["id"],
        "org.canisend.academic-job"
    );
    assert_eq!(shown["next_actions"][0]["action"], "requirement.list");
    let list = run(&["-w", workspace.text(), "app", "list", "--text"]);
    assert!(list.status.success());
    assert!(
        String::from_utf8(list.stdout)
            .unwrap()
            .contains(&format!("canisend app show -a {academic_id}"))
    );
    let progress = run(&[
        "-w",
        workspace.text(),
        "app",
        "show",
        "-a",
        academic_id,
        "--text",
    ]);
    assert!(progress.status.success());
    let text = String::from_utf8(progress.stdout).unwrap();
    assert!(text.contains(&format!("canisend requirement list -a {academic_id}")));
    assert!(!text.contains("requirement.list"));
    let pack = run_json(&[
        "--workspace",
        workspace.text(),
        "application",
        "pack",
        "show",
        "--application",
        academic_id,
        "--json",
    ]);
    assert_eq!(pack["operation"], "application.pack.show");
    assert_eq!(
        pack["data"],
        serde_json::to_value(
            canisend_app::built_in_academic_job_pack()
                .expect("verified Pack")
                .manifest()
        )
        .expect("Manifest JSON")
    );

    let generic_id = generic["data"]["stored"]["snapshot"]["application"]["id"]
        .as_str()
        .expect("generic Application ID");
    for (application_id, pack_id) in [
        (generic_id, "org.canisend.generic-application"),
        (academic_id, "org.canisend.academic-job"),
    ] {
        for command in [
            &["deliverable", "list"][..],
            &["review", "show", "--confirm-private-read"],
            &["export", "list"],
        ] {
            let mut args = vec!["-w", workspace.text(), "--text"];
            args.extend_from_slice(command);
            args.extend(["-a", application_id]);
            let empty = run(&args);
            assert!(empty.status.success());
            assert!(
                String::from_utf8(empty.stdout)
                    .unwrap()
                    .contains(&format!("canisend app show -a {application_id}"))
            );
        }
        let requirements = run_json(&[
            "--workspace",
            workspace.text(),
            "requirement",
            "list",
            "--application",
            application_id,
            "--json",
        ]);
        assert_eq!(requirements["operation"], "requirement.list");
        assert_eq!(requirements["data"]["context"]["pack"]["id"], pack_id);
        let requirement_id = requirements["data"]["requirements"][0]["id"]
            .as_str()
            .expect("Requirement ID");
        let requirement = run_json(&[
            "--workspace",
            workspace.text(),
            "requirement",
            "show",
            "--application",
            application_id,
            "--requirement",
            requirement_id,
            "--json",
        ]);
        assert_eq!(requirement["operation"], "requirement.show");
        assert_eq!(requirement["data"]["requirement"]["id"], requirement_id);
        let text = run(&[
            "-w",
            workspace.text(),
            "requirement",
            "list",
            "-a",
            application_id,
            "--text",
        ]);
        assert!(text.status.success());
        let text = String::from_utf8(text.stdout).unwrap();
        assert!(text.contains(requirement_id));
        assert!(
            text.contains(
                requirement["data"]["requirement"]["statement"]
                    .as_str()
                    .unwrap()
            )
        );

        let read_args = [
            "-w",
            workspace.text(),
            "review",
            "show",
            "-a",
            application_id,
            "--json",
        ];
        let denied = run(&read_args);
        assert!(!denied.status.success());
        let denied: Value = serde_json::from_slice(&denied.stdout).unwrap();
        assert_eq!(denied["operation"], "review.inspect");
        assert!(
            denied["error"]["code"]
                .as_str()
                .unwrap()
                .contains("consent")
        );
        let mut approved = read_args.to_vec();
        approved.push("--confirm-private-read");
        assert_eq!(run_json(&approved)["operation"], "review.inspect");

        let plan = run_json(&[
            "--workspace",
            workspace.text(),
            "plan",
            "show",
            "--application",
            application_id,
            "--json",
        ]);
        assert_eq!(plan["operation"], "plan.show");
        assert_eq!(plan["status"], "not-created");
        assert!(plan["data"]["plan"].is_null());

        let deliverables = run_json(&[
            "--workspace",
            workspace.text(),
            "deliverable",
            "list",
            "--application",
            application_id,
            "--json",
        ]);
        assert_eq!(deliverables["operation"], "deliverable.list");
        assert_eq!(
            deliverables["data"]["deliverables"]
                .as_array()
                .map(Vec::len),
            Some(0)
        );
    }
}

#[test]
fn workspace_v4_profile_sources_import_and_list_without_the_app() {
    let workspace = TestDirectory::new("profile-sources");
    let inputs = TestDirectory::new("profile-source-inputs");
    fs::create_dir_all(inputs.path()).expect("Profile Source input directory");
    let public_source = inputs.path().join("public.md");
    let private_source = inputs.path().join("private.txt");
    let application_candidate = inputs.path().join("application.json");
    let private_sentinel = "PRIVATE-PROFILE-BODY-MUST-NOT-LEAK";
    fs::write(
        &public_source,
        "# Public profile\n\nPublished programme lead.\n",
    )
    .expect("write public Profile Source");
    fs::write(&private_source, private_sentinel).expect("write private Profile Source");
    write_application_candidate(
        &application_candidate,
        "Profile association fixture",
        "organization",
        "Example Cooperative",
        "Applicants must provide a short narrative.",
        "format",
    );

    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);
    let application = create_application(
        &workspace,
        "org.canisend.generic-application",
        &application_candidate,
    );
    let application_id = application["data"]["stored"]["snapshot"]["application"]["id"]
        .as_str()
        .expect("Application ID");

    let before_denied = file_snapshot(workspace.path());
    let denied = run(&[
        "--workspace",
        workspace.text(),
        "profile-source",
        "import",
        private_source
            .to_str()
            .expect("private source path is UTF-8"),
        "--sensitivity",
        "private-local",
        "--json",
    ]);
    assert!(!denied.status.success());
    assert!(denied.stderr.is_empty());
    let denied: Value = serde_json::from_slice(&denied.stdout).expect("consent refusal JSON");
    assert_eq!(denied["error"]["code"], "consent.required");
    assert_eq!(file_snapshot(workspace.path()), before_denied);

    let public = run_json(&[
        "--workspace",
        workspace.text(),
        "profile-source",
        "import",
        public_source.to_str().expect("public source path is UTF-8"),
        "--sensitivity",
        "public",
        "--json",
    ]);
    assert_eq!(public["operation"], "profile-source.import");
    assert_eq!(public["data"]["source"]["sensitivity"], "public");

    let private = run_json(&[
        "--workspace",
        workspace.text(),
        "profile-source",
        "import",
        private_source
            .to_str()
            .expect("private source path is UTF-8"),
        "--sensitivity",
        "private-local",
        "--confirm-private-read",
        "--json",
    ]);
    assert_eq!(private["operation"], "profile-source.import");
    assert_eq!(private["data"]["source"]["sensitivity"], "private-local");

    let listed = run_json(&[
        "--workspace",
        workspace.text(),
        "profile-source",
        "list",
        "--json",
    ]);
    assert_eq!(listed["operation"], "profile-source.list");
    assert_eq!(listed["data"]["profile_revision"], 2);
    assert_eq!(listed["data"]["sources"].as_array().map(Vec::len), Some(2));

    let profile_links = run_json(&[
        "--workspace",
        workspace.text(),
        "profile",
        "association",
        "list",
        "--application",
        application_id,
        "--json",
    ]);
    assert_eq!(profile_links["operation"], "profile.association.list");
    assert_eq!(
        profile_links["data"]["profile_sources"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
    assert_eq!(
        profile_links["data"]["associations"]
            .as_array()
            .map(Vec::len),
        Some(0)
    );

    let evidence_links = run_json(&[
        "--workspace",
        workspace.text(),
        "evidence",
        "association",
        "list",
        "--application",
        application_id,
        "--json",
    ]);
    assert_eq!(evidence_links["operation"], "evidence.association.list");
    assert_eq!(
        evidence_links["data"]["evidence"].as_array().map(Vec::len),
        Some(0)
    );

    for response in [public, private, listed, profile_links, evidence_links] {
        assert!(
            !serde_json::to_string(&response)
                .expect("serialize response")
                .contains(private_sentinel)
        );
    }
}

fn write_application_candidate(
    path: &Path,
    title: &str,
    metadata_key: &str,
    metadata_value: &str,
    source: &str,
    category: &str,
) {
    fs::write(
        path,
        serde_json::to_vec(&serde_json::json!({
            "title": title,
            "opportunity_metadata": {
                (metadata_key): {"type": "short-text", "value": metadata_value}
            },
            "application_metadata": {},
            "source_text": source,
            "requirements": [{
                "category": category,
                "statement": source,
                "priority": "mandatory",
                "start_byte": 0,
                "end_byte": source.len()
            }]
        }))
        .expect("candidate JSON"),
    )
    .expect("write Application candidate");
}

fn create_application(workspace: &TestDirectory, pack: &str, candidate: &Path) -> Value {
    run_json(&[
        "--workspace",
        workspace.text(),
        "application",
        "create",
        "--pack",
        pack,
        "--candidate",
        candidate.to_str().expect("candidate path is UTF-8"),
        "--json",
    ])
}

#[test]
fn local_task_handoff_preserves_application_and_requires_private_read() {
    let workspace = TestDirectory::new("local-task");
    let inputs = TestDirectory::new("local-task-inputs");
    let backup = TestDirectory::new("local-task-backup");
    let restored = TestDirectory::new("local-task-restored");
    fs::create_dir_all(inputs.path()).unwrap();
    let application_candidate = inputs.path().join("application.json");
    write_application_candidate(
        &application_candidate,
        "Synthetic local work",
        "organization",
        "Example Foundation",
        "Provide a narrative.",
        "format",
    );
    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);
    let created = create_application(
        &workspace,
        "org.canisend.generic-application",
        &application_candidate,
    );
    let application = created["data"]["stored"]["snapshot"]["application"]["id"]
        .as_str()
        .unwrap();
    let before = run_json(&[
        "--workspace",
        workspace.text(),
        "application",
        "show",
        "--application",
        application,
        "--json",
    ]);
    let prepared = run_json(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "prepare",
        "--application",
        application,
        "--expected-revision",
        "1",
        "--json",
    ]);
    assert_eq!(prepared["operation"], "local-task.prepare");
    let task = prepared["data"]["id"].as_str().unwrap();
    let generation = prepared["data"]["generation"].to_string();
    let claimed = run_json(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "claim",
        "--task",
        task,
        "--expected-generation",
        &generation,
        "--json",
    ]);
    let conflict = run(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "claim",
        "--task",
        task,
        "--expected-generation",
        &generation,
        "--json",
    ]);
    assert!(!conflict.status.success());
    let generation = claimed["data"]["generation"].to_string();
    let lease = claimed["data"]["lease_id"].as_str().unwrap();
    let candidate_path = inputs.path().join("candidate.json");
    let candidate =
        serde_json::json!({"untrusted_text": "LOCAL-TASK-PRIVATE-SENTINEL\n\nSecond paragraph."});
    fs::write(&candidate_path, serde_json::to_vec(&candidate).unwrap()).unwrap();
    let submitted = run_json(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "submit",
        "--task",
        task,
        "--expected-generation",
        &generation,
        "--lease",
        lease,
        "--candidate",
        candidate_path.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(submitted["operation"], "local-task.submit");
    assert!(
        !submitted
            .to_string()
            .contains("LOCAL-TASK-PRIVATE-SENTINEL")
    );
    let metadata = run_json(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "show",
        "--task",
        task,
        "--json",
    ]);
    assert_eq!(metadata["data"], submitted["data"]);
    let denied = run(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "candidate-show",
        "--task",
        task,
        "--json",
    ]);
    assert!(!denied.status.success());
    assert!(!String::from_utf8_lossy(&denied.stdout).contains("LOCAL-TASK-PRIVATE-SENTINEL"));
    let read = run_json(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "candidate-show",
        "--task",
        task,
        "--confirm-private-read",
        "--json",
    ]);
    assert_eq!(read["data"], candidate);
    for (leaf, consent, succeeds) in [
        ("show", false, true),
        ("candidate-show", false, false),
        ("candidate-show", true, true),
    ] {
        let mut args = vec![
            "-w",
            workspace.text(),
            "local-task",
            leaf,
            "--task",
            task,
            "--text",
        ];
        if consent {
            args.push("--confirm-private-read");
        }
        let output = run(&args);
        assert_eq!(output.status.success(), succeeds);
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(text.contains("LOCAL-TASK-PRIVATE-SENTINEL"), consent);
        if consent {
            assert!(text.contains("LOCAL-TASK-PRIVATE-SENTINEL\n\nSecond paragraph."));
            assert!(!text.contains("\\n"));
        }
    }
    let after = run_json(&[
        "--workspace",
        workspace.text(),
        "application",
        "show",
        "--application",
        application,
        "--json",
    ]);
    assert_eq!(before["data"], after["data"]);
    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "backup",
        backup.text(),
        "--json",
    ]);
    run_json(&[
        "workspace",
        "restore",
        backup.text(),
        restored.text(),
        "--json",
    ]);
    let restored_read = run_json(&[
        "--workspace",
        restored.text(),
        "local-task",
        "candidate-show",
        "--task",
        task,
        "--confirm-private-read",
        "--json",
    ]);
    assert_eq!(restored_read["data"], candidate);
    let listed = run_json(&[
        "--workspace",
        restored.text(),
        "local-task",
        "list",
        "--application",
        application,
        "--json",
    ]);
    assert_eq!(listed["data"][0], submitted["data"]);
    assert!(!listed.to_string().contains("LOCAL-TASK-PRIVATE-SENTINEL"));
    let generation = submitted["data"]["generation"].to_string();
    run_json(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "cancel",
        "--task",
        task,
        "--expected-generation",
        &generation,
        "--lease",
        lease,
        "--json",
    ]);
    let replay = run(&[
        "--workspace",
        workspace.text(),
        "local-task",
        "submit",
        "--task",
        task,
        "--expected-generation",
        &generation,
        "--lease",
        lease,
        "--candidate",
        candidate_path.to_str().unwrap(),
        "--json",
    ]);
    assert!(!replay.status.success());
}

#[test]
fn first_run_relative_registration_survives_changing_folders() {
    let parent = TestDirectory::new("host path");
    fs::create_dir_all(parent.path()).unwrap();
    let run_from = |cwd: &Path, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_canisend"))
            .current_dir(cwd)
            .args(args)
            .output()
            .unwrap()
    };
    let folder = "申请 O'Brien";
    let root = parent.path().join(folder);
    let init = assert_json_output(run_from(
        parent.path(),
        &["-w", folder, "ws", "init", "--host", "codex", "--json"],
    ));
    let other = parent.path().join("other");
    fs::create_dir(&other).unwrap();
    // The same relative path even exists under the Host's new working directory.
    let shadow = assert_json_output(run_from(
        &other,
        &["-w", folder, "ws", "init", "--no-skills", "--json"],
    ));
    assert_ne!(init["data"]["workspace_id"], shadow["data"]["workspace_id"]);
    for host in ["codex", "claude", "antigravity", "generic"] {
        let status = assert_json_output(run_from(
            &root,
            &["-w", ".", "host", "status", "--host", host, "--json"],
        ));
        let mcp = &status["data"]["mcp"];
        let path = mcp["workspace"].as_str().unwrap();
        assert!(Path::new(path).is_absolute());
        assert_eq!(
            Path::new(path),
            Path::new(
                init["data"]["host_setup"]["mcp"]["workspace"]
                    .as_str()
                    .unwrap()
            )
        );
        let reopened =
            assert_json_output(run_from(&other, &["-w", path, "ws", "status", "--json"]));
        assert_eq!(
            reopened["data"]["workspace_id"],
            init["data"]["workspace_id"]
        );
        let snippet = mcp["configuration_snippet"].as_str().unwrap();
        assert!(snippet.contains(&serde_json::to_string(path).unwrap()));
    }
}

#[test]
fn first_run_repeated_init_points_to_existing_work_without_changing_it() {
    let workspace = TestDirectory::new("repeat");
    let args = [
        "-w",
        workspace.text(),
        "ws",
        "init",
        "--host",
        "codex",
        "--json",
    ];
    run_json(&args);
    let before = file_snapshot(workspace.path());
    let repeated = run(&args);
    assert!(!repeated.status.success());
    let error = serde_json::from_slice::<Value>(&repeated.stdout).unwrap()["error"].clone();
    assert_eq!(error["code"], "workspace.conflict");
    assert!(
        error["remediation"]["description"]
            .as_str()
            .unwrap()
            .contains("canisend app list")
    );
    assert_eq!(file_snapshot(workspace.path()), before);
}

#[test]
fn workspace_welcome_gives_one_connection_route_and_a_usable_first_request() {
    for host in ["codex", "claude", "antigravity", "generic"] {
        let workspace = TestDirectory::new(&format!("welcome {host}"));
        let root = workspace.text();
        let result = run(&["-w", root, "ws", "init", "--host", host, "--text"]);
        assert!(result.status.success());
        let welcome = String::from_utf8(result.stdout).unwrap();
        let status = run_json(&["-w", root, "host", "status", "--host", host]);
        let mcp = &status["data"]["mcp"];
        let first_request = welcome
            .lines()
            .position(|line| line.starts_with("Use CanISend"))
            .expect("copyable request before technical details");
        assert!(first_request < 5);
        let prompt = welcome.lines().nth(first_request).unwrap();
        let guide = fs::read_to_string(workspace.path().join("README.md")).unwrap();
        assert!(guide.contains(prompt));
        assert!(welcome.contains("No permissions granted"));
        assert!(welcome.contains(mcp["verification_command"].as_str().unwrap()));
        let snippet = mcp["configuration_snippet"].as_str().unwrap().trim();
        if let Some(command) = mcp["registration_command"].as_str() {
            assert!(welcome.contains(command));
            assert!(!welcome.contains(snippet));
        } else {
            assert!(welcome.contains(mcp["configuration_target"].as_str().unwrap()));
            assert!(welcome.contains(snippet));
        }
        assert!(
            !workspace
                .path()
                .join(mcp["configuration_target"].as_str().unwrap())
                .exists()
        );
        let listed = run_json(&["-w", root, "app", "list"]);
        assert_eq!(listed["data"], serde_json::json!([]));
        let empty = run(&["-w", root, "app", "list", "--text"]);
        assert!(empty.status.success());
        assert!(String::from_utf8(empty.stdout).unwrap().contains(prompt));
    }
}

#[test]
fn workspace_init_installs_selected_skills_without_interactive_input() {
    let workspace = TestDirectory::new("init-skills");
    let initialized = run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);
    assert!(!workspace.path().join(".agents/skills").exists());
    assert_eq!(initialized["next_actions"][0]["action"], "host.setup");
    for (host, folder) in [("codex", ".agents"), ("claude", ".claude")] {
        let workspace = TestDirectory::new(host);
        let result = run_json(&[
            "--workspace",
            workspace.text(),
            "workspace",
            "init",
            "--host",
            host,
            "--scope",
            "project",
            "--json",
        ]);
        assert_eq!(result["data"]["host_setup"]["skills"]["state"], "installed");
        assert_eq!(
            result["data"]["host_setup"]["mcp_configuration_mutated"],
            false
        );
        assert!(
            workspace
                .path()
                .join(folder)
                .join("skills/canisend-workspace/SKILL.md")
                .is_file()
        );
    }
    let workspace = TestDirectory::new("init-skills-conflict");
    let modified = workspace
        .path()
        .join(".agents/skills/canisend-workspace/SKILL.md");
    fs::create_dir_all(modified.parent().unwrap()).unwrap();
    fs::write(&modified, "user-owned edit").unwrap();
    let failure = run(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--host",
        "codex",
        "--json",
    ]);
    assert!(!failure.status.success());
    let response: Value = serde_json::from_slice(&failure.stdout).unwrap();
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Workspace initialized")
    );
    let status = run_json(&[
        "--workspace",
        workspace.text(),
        "host",
        "status",
        "--host",
        "codex",
        "--json",
    ]);
    assert_eq!(status["next_actions"][0]["action"], "host.review-conflicts");
    assert_eq!(fs::read_to_string(modified).unwrap(), "user-owned edit");
    assert!(
        run(&[
            "--workspace",
            workspace.text(),
            "workspace",
            "check",
            "--json"
        ])
        .status
        .success()
    );
    assert!(
        !run(&["workspace", "init", "--host", "codex", "--no-skills"])
            .status
            .success()
    );
    assert!(
        !run(&["workspace", "init", "--scope", "global"])
            .status
            .success()
    );
}

#[test]
fn workspace_upgrade_refreshes_existing_skills_and_preserves_customizations() {
    let workspace = TestDirectory::new("upgrade-skills");
    run_json(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "init",
        "--json",
    ]);
    let upgrade = || {
        run_json(&[
            "--workspace",
            workspace.text(),
            "workspace",
            "upgrade",
            "--json",
        ])
    };
    assert_eq!(upgrade()["data"]["skills"], serde_json::json!([]));
    assert!(!workspace.path().join(".agents").exists());
    assert!(!workspace.path().join(".claude").exists());
    let mut manifests = Vec::new();
    let mut skill_files = Vec::new();
    for (host, folder) in [
        ("codex", ".agents"),
        ("claude", ".claude"),
        ("generic", "."),
    ] {
        let installed = run_json(&[
            "--workspace",
            workspace.text(),
            "workspace",
            "upgrade",
            "--host",
            host,
            "--json",
        ]);
        assert_eq!(installed["data"]["skills"][0]["state"], "installed");
        let manifest = workspace.path().join(folder).join("canisend-agent-v4.json");
        let skill = workspace
            .path()
            .join(folder)
            .join("skills/canisend-workspace/SKILL.md");
        let mut previous: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
        previous["product_version"] = "1.0.0-beta.5".into();
        fs::write(&manifest, serde_json::to_vec(&previous).unwrap()).unwrap();
        let original = fs::read(&skill).unwrap();
        fs::remove_file(&skill).unwrap();
        manifests.push(manifest);
        skill_files.push((skill, original));
    }
    let updated = upgrade();
    assert_eq!(updated["operation"], "workspace.upgrade");
    assert_eq!(
        updated["data"]["product_version"],
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(updated["data"]["skills"].as_array().unwrap().len(), 3);
    for skills in updated["data"]["skills"].as_array().unwrap() {
        assert_eq!(skills["state"], "updated");
    }
    for (skill, original) in &skill_files {
        assert_eq!(&fs::read(skill).unwrap(), original);
    }
    for skills in upgrade()["data"]["skills"].as_array().unwrap() {
        assert_eq!(skills["state"], "up-to-date");
    }
    // A later host conflict must not partially upgrade an earlier host.
    fs::remove_file(&skill_files[0].0).unwrap();
    fs::write(&skill_files[1].0, "user-owned edit").unwrap();
    let before = manifests
        .iter()
        .map(|p| fs::read(p).unwrap())
        .collect::<Vec<_>>();
    let failure = run(&[
        "--workspace",
        workspace.text(),
        "workspace",
        "upgrade",
        "--json",
    ]);
    assert!(!failure.status.success());
    assert!(!skill_files[0].0.exists());
    assert_eq!(
        fs::read_to_string(&skill_files[1].0).unwrap(),
        "user-owned edit"
    );
    for (manifest, original) in manifests.iter().zip(before) {
        assert_eq!(fs::read(manifest).unwrap(), original);
    }
    // An unmanaged file is also preserved when explicitly selecting its host.
    fs::remove_file(&manifests[1]).unwrap();
    assert!(
        !run(&[
            "--workspace",
            workspace.text(),
            "workspace",
            "upgrade",
            "--host",
            "claude",
            "--json"
        ])
        .status
        .success()
    );
    assert_eq!(
        fs::read_to_string(&skill_files[1].0).unwrap(),
        "user-owned edit"
    );
}

#[cfg(unix)]
#[test]
fn symlink_entry_installs_skills_but_explicit_symlink_is_rejected() {
    let root = TestDirectory::new("symlink-entry");
    fs::create_dir_all(root.path()).unwrap();
    let entry = root.path().join("canisend");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_canisend"), &entry).unwrap();
    let workspace = root.path().join("workspace");
    let output = Command::new(&entry)
        .args([
            "--workspace",
            workspace.to_str().unwrap(),
            "workspace",
            "init",
            "--host",
            "codex",
            "--json",
        ])
        .output()
        .unwrap();
    assert_json_output(output);
    let output = Command::new(&entry)
        .args([
            "--workspace",
            workspace.to_str().unwrap(),
            "host",
            "setup",
            "--host",
            "codex",
            "--executable",
            entry.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let response: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(response["error"]["code"], "input.invalid");
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("non-symlink")
    );
}
