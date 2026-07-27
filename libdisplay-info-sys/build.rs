use system_deps::Dependencies;

/// Native minor version assumed for doc builds, where no native library is available.
const DOCS_RS_MINOR: u64 = 4;

fn main() {
    // The version explicitly requested by the user, if any.
    let feature_minor = feature_minor();

    if std::env::var("DOCS_RS").is_ok() {
        // don't link against unavailable native lib in doc.rs builds
        emit_native_version(feature_minor.unwrap_or(DOCS_RS_MINOR));
        return;
    }

    let deps = system_deps::Config::new().probe().unwrap();

    // An explicitly enabled version feature always wins over auto-detection,
    // mirroring the cfg cascade in `lib.rs` where the highest version wins.
    let minor = auto_detect(&deps).max(feature_minor).unwrap_or(1);
    emit_native_version(minor);
}

/// The highest version feature explicitly enabled for this crate.
fn feature_minor() -> Option<u64> {
    if cfg!(feature = "v0_4") {
        Some(4)
    } else if cfg!(feature = "v0_3") {
        Some(3)
    } else if cfg!(feature = "v0_2") {
        Some(2)
    } else if cfg!(feature = "v0_1") {
        Some(1)
    } else {
        None
    }
}

/// Publish the API version the bindings were built for to dependent build scripts.
///
/// Dependents must not probe the native library themselves: a second, independent
/// probe can disagree with the bindings actually compiled here (`SYSTEM_DEPS_*`
/// overrides, an explicitly selected version feature, a different `PKG_CONFIG_PATH`)
/// and that would silently mismatch struct layouts.
fn emit_native_version(minor: u64) {
    println!("cargo:version_major=0");
    println!("cargo:version_minor={}", minor);
}

#[cfg(feature = "auto")]
fn auto_detect(deps: &Dependencies) -> Option<u64> {
    let native_lib = deps.get_by_name("libdisplay-info").unwrap();
    let native_version = semver::Version::parse(&native_lib.version).unwrap();

    let minor = [4, 3, 2]
        .into_iter()
        .find(|minor| {
            semver::VersionReq::parse(&format!(">=0.{}", minor))
                .unwrap()
                .matches(&native_version)
        })
        .unwrap_or(1);

    println!("cargo:rustc-cfg=feature=\"v0_{}\"", minor);

    Some(minor)
}

#[cfg(not(feature = "auto"))]
fn auto_detect(_: &Dependencies) -> Option<u64> {
    None
}
