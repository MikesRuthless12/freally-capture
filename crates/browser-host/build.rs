//! Build script for the browser host.
//!
//! Without the `cef` feature this is a no-op — the skeleton host needs no SDK.
//! With `cef`, it binds the CEF **C API** headers (bindgen, so struct layouts
//! are exact, never hand-transcribed) and links `libcef` from the SDK at
//! `CEF_ROOT`. The SDK is the on-demand component, never vendored into the repo.

fn main() {
    #[cfg(feature = "cef")]
    cef::build();
}

#[cfg(feature = "cef")]
mod cef {
    use std::env;
    use std::path::PathBuf;

    /// CEF 127+ versions its C ABI: the struct layouts (and libcef's ctocpp
    /// validation) depend on this. It is stated ONCE here — bindgen is given it
    /// as a define, and the same value is written into `OUT_DIR` for the
    /// backend to include, so the layout the bindings assume and the version
    /// the backend hands `cef_api_hash` cannot drift. A mismatch is not a
    /// compile error: libcef reads every struct as version -1 and aborts.
    const CEF_API_VERSION: u32 = 13300;

    pub fn build() {
        // The staged CEF SDK (headers + Release/libcef.lib). The component build
        // exports this; locally it points at the fetched, hash-verified SDK.
        let root = env::var("CEF_ROOT").unwrap_or_else(|_| {
            panic!(
                "CEF_ROOT is not set. Build the `cef` feature against the pinned CEF SDK: \
                 set CEF_ROOT to the extracted cef_binary_… directory."
            )
        });
        let root = PathBuf::from(root);
        let include = root.join("include");
        let capi = include.join("capi");
        assert!(
            capi.join("cef_app_capi.h").is_file(),
            "CEF_ROOT/{} does not look like a CEF SDK (no include/capi/cef_app_capi.h)",
            root.display()
        );

        // How CEF is linked differs per platform, and the name is NOT the same
        // everywhere: Windows ships the import library `libcef.lib` (so the
        // link name really is `libcef`), Linux ships `libcef.so` (so the name
        // is `cef` — rustc adds the `lib` prefix itself), and macOS ships no
        // library at all, only the "Chromium Embedded Framework" bundle.
        // Passing the Windows name everywhere is why Linux and macOS both died
        // with "cannot find -llibcef" / "library 'libcef' not found".
        let release = root.join("Release");
        let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
        match target_os.as_str() {
            "macos" => {
                println!("cargo:rustc-link-search=framework={}", release.display());
                println!("cargo:rustc-link-lib=framework=Chromium Embedded Framework");
            }
            "windows" => {
                println!("cargo:rustc-link-search=native={}", release.display());
                println!("cargo:rustc-link-lib=dylib=libcef");
            }
            _ => {
                println!("cargo:rustc-link-search=native={}", release.display());
                println!("cargo:rustc-link-lib=dylib=cef");
            }
        }

        // ⛔ No `cef_sandbox.lib` (Gemini's review, S-18). CEF 138+ no longer
        // ships it: on Windows the renderer sandbox comes from CEF's
        // `bootstrapc.exe`, which the component ships renamed
        // `freally-browser-host.exe` and which loads this crate's DLL
        // (`browser_host.dll`, shipped as `freally-browser-host.dll`) through
        // `RunConsoleMain`. The old path linked the library only when the SDK
        // had it and otherwise built an unsandboxed host with a warning, which
        // with this SDK line was every time.

        println!("cargo:rerun-if-env-changed=CEF_ROOT");
        println!("cargo:rerun-if-changed=cef_bindings.h");

        // Generate the bindings for exactly the C API we drive. A small umbrella
        // header (checked into the crate) includes just what OSR needs; bindgen
        // pulls in the transitive struct/enum definitions from there.
        let bindings = bindgen::Builder::default()
            .header("cef_bindings.h")
            .clang_arg(format!("-I{}", include.parent().unwrap().display()))
            .clang_arg(format!("-I{}", include.display()))
            // The C API only — no C++.
            .clang_arg("-DWIN32")
            // Pin the SDK's documented baseline so bindgen lays out exactly
            // what this libcef expects — without it the headers fall back to
            // the experimental layout.
            .clang_arg(format!("-DCEF_API_VERSION={CEF_API_VERSION}"))
            .allowlist_function("cef_.*")
            .allowlist_type("cef_.*")
            .allowlist_var("CEF_.*")
            .derive_default(true)
            .layout_tests(false)
            .generate()
            .expect("bindgen could not generate the CEF C API bindings");

        let out = PathBuf::from(env::var("OUT_DIR").unwrap());
        bindings
            .write_to_file(out.join("cef_bindings.rs"))
            .expect("could not write cef_bindings.rs");

        // The one definition the backend includes, so it cannot state a
        // different version than the bindings were generated against.
        std::fs::write(
            out.join("cef_api_version.rs"),
            format!("const CEF_API_VERSION: i32 = {CEF_API_VERSION};\n"),
        )
        .expect("could not write cef_api_version.rs");
    }
}
