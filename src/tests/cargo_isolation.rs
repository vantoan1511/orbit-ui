#[test]
fn test_orbit_ui_manifest_excludes_domain_and_k8s_dependencies() {
    let manifest = include_str!("../../Cargo.toml");

    assert!(
        manifest.contains("gpui-pre"),
        "orbit-ui must depend on gpui-pre"
    );
    assert!(
        manifest.contains("[lints.clippy]")
            && manifest.contains("unwrap_used = \"deny\"")
            && manifest.contains("expect_used = \"deny\""),
        "orbit-ui must enforce clippy unwrap_used and expect_used deny lints"
    );

    for forbidden in [
        "gpui-kit",
        "gpui-component",
        "gpui-base",
        "gpui-kit-assets",
        "kube",
        "k8s-openapi",
        "orbit-core",
        "tokio",
        "serde",
    ] {
        assert!(
            !manifest.contains(forbidden),
            "orbit-ui must not depend on unnecessary or domain crate: {forbidden}"
        );
    }
}

#[test]
fn test_orbit_ui_manifest_is_crates_io_publish_ready() {
    let manifest = include_str!("../../Cargo.toml");

    for required in [
        "version = \"0.1.3\"",
        "readme = \"README.md\"",
        "homepage = \"https://github.com/vantoan1511/orbit-ui\"",
        "license = \"MIT OR Apache-2.0\"",
        "exclude = [",
        "\".github/\"",
        "gpui = { package = \"gpui-pre\", version = \"=0.3.14\" }",
        "gpui_platform = { package = \"gpui-pre-platform\", version = \"=0.3.14\" }",
    ] {
        assert!(
            manifest.contains(required),
            "orbit-ui Cargo.toml must contain required publish metadata: {required}"
        );
    }

    for forbidden in ["git =", "path ="] {
        assert!(
            !manifest.contains(forbidden),
            "orbit-ui Cargo.toml must not contain non-crates.io dependency source: {forbidden}"
        );
    }
}

#[test]
fn test_orbit_ui_workflows_enforce_packaging_and_tag_parity() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let workflows_dir = manifest_dir.join(".github").join("workflows");

    // `.github/` is excluded from `.crate` tarballs; skip only when running from
    // an extracted package without a `.git` checkout.
    if !workflows_dir.exists() && !manifest_dir.join(".git").exists() {
        return;
    }

    let ci_path = workflows_dir.join("ci.yml");
    let ci = match std::fs::read_to_string(&ci_path) {
        Ok(content) => content,
        Err(err) => panic!("failed to read {}: {err}", ci_path.display()),
    };

    for required in [
        "cargo clippy --all-targets -- -D warnings",
        "cargo test",
        "cargo package",
    ] {
        assert!(
            ci.contains(required),
            "ci.yml must enforce required check: {required}"
        );
    }

    let publish_path = workflows_dir.join("publish.yml");
    let publish = match std::fs::read_to_string(&publish_path) {
        Ok(content) => content,
        Err(err) => panic!("failed to read {}: {err}", publish_path.display()),
    };

    for required in [
        "cargo metadata --no-deps --format-version 1",
        "v${VERSION}",
        "cargo clippy --all-targets -- -D warnings",
        "cargo test",
        "cargo publish --dry-run",
        "rust-lang/crates-io-auth-action",
        "CARGO_REGISTRY_TOKEN",
        "cargo publish",
        "gh release create",
    ] {
        assert!(
            publish.contains(required),
            "publish.yml must enforce required publish contract: {required}"
        );
    }

    for line in publish.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("if:") {
            assert!(
                !trimmed.contains("secrets."),
                "publish.yml must not reference `secrets` directly in a step `if:` expression: {trimmed}"
            );
        }
    }
}
