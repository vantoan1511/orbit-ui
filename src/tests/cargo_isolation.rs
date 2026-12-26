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
