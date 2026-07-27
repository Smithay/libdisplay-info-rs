fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Declaring the cfg avoids `unexpected_cfgs` warnings, but cargo only
    // understands it since 1.80 and warns about it on our MSRV otherwise.
    if supports_check_cfg() {
        println!("cargo:rustc-check-cfg=cfg(libdisplay_info_v0_4)");
    }

    // `libdisplay-info-sys` probes the native library (or honors an explicitly
    // enabled version feature) and publishes the version its bindings were built
    // for through its `links` metadata. Reusing that value is what keeps both
    // crates on exactly one version: probing the native library a second time
    // here could disagree with the bindings actually compiled into
    // `libdisplay-info-sys` (`SYSTEM_DEPS_*` overrides, a different
    // `PKG_CONFIG_PATH`, a disabled `auto` feature) and silently mismatch struct
    // layouts.
    //
    // Unlike the `v0_*` features, which opt into additional API, this only
    // tracks the ABI the bindings were generated for, so it must follow
    // `libdisplay-info-sys` even when no feature is enabled.
    let Some(minor) = std::env::var("DEP_DISPLAY_INFO_VERSION_MINOR")
        .ok()
        .and_then(|minor| minor.parse::<u64>().ok())
    else {
        return;
    };

    if minor >= 4 {
        println!("cargo:rustc-cfg=libdisplay_info_v0_4");
    }
}

/// Whether the toolchain understands `cargo:rustc-check-cfg` (since 1.80).
fn supports_check_cfg() -> bool {
    let rustc = match std::env::var_os("RUSTC") {
        Some(rustc) => rustc,
        None => return false,
    };
    let output = match std::process::Command::new(rustc).arg("--version").output() {
        Ok(output) => output,
        Err(_) => return false,
    };

    // `rustc 1.80.0 (3f5fd8dd4 2024-08-06)`
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .nth(1)
        .and_then(|version| version.split('.').nth(1))
        .and_then(|minor| minor.parse::<u64>().ok())
        .is_some_and(|minor| minor >= 80)
}
