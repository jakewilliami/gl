use std::process::Command;

#[test]
fn no_colour_also_disables_dimmed_tag_tree_parents() {
    let repo = tempfile::tempdir().unwrap();
    let in_repo = |binary: &str| {
        let mut cmd = Command::new(binary);
        cmd.current_dir(repo.path())
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", repo.path().join("empty-config"));
        cmd
    };
    let git = |args: &[&str]| {
        let out = in_repo("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.org"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "--template="]);
    git(&["commit", "--allow-empty", "-m", "Initial commit"]);
    // An orphan patch release makes the tree render dimmed parent versions.
    git(&["tag", "-a", "v1.2.3", "-m", "Example"]);

    for key in ["NO_COLOR", "NO_COLOUR"] {
        let out = in_repo(env!("CARGO_BIN_EXE_gl"))
            .args(["--tags", "tree"])
            .env_remove("NO_COLOR")
            .env_remove("NO_COLOUR")
            .env("CLICOLOR_FORCE", "1")
            .env(key, "1")
            .output()
            .unwrap();
        let tree = String::from_utf8(out.stdout).unwrap();
        assert!(out.status.success());
        assert!(tree.contains("v1.2.3") && tree.contains("v1.2.0"));
        assert!(!tree.contains('\x1b'), "{key}: {tree:?}");
    }
}
