fn main() {
    if std::env::var("DOCS_RS").is_ok() {
        return;
    }

    let explicit_version_feature = [
        "CARGO_FEATURE_V0_2",
        "CARGO_FEATURE_V0_3",
        "CARGO_FEATURE_V0_4",
    ]
    .iter()
    .any(|var| std::env::var_os(var).is_some());
    if explicit_version_feature {
        return;
    }

    let deps = system_deps::Config::new().probe().unwrap();
    let native_lib = deps.get_by_name("libdisplay-info").unwrap();
    let native_version = semver::Version::parse(&native_lib.version).unwrap();

    if semver::VersionReq::parse(">=0.4")
        .unwrap()
        .matches(&native_version)
    {
        println!("cargo:rustc-cfg=feature=\"v0_4\"");
    } else if semver::VersionReq::parse(">=0.3")
        .unwrap()
        .matches(&native_version)
    {
        println!("cargo:rustc-cfg=feature=\"v0_3\"");
    }
}
