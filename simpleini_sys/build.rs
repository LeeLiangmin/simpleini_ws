use std::{env, path::PathBuf};

fn active_defines() -> Vec<(&'static str, Option<&'static str>)> {
    let mut defs = vec![("SIMPLEINI_COVERAGE", None)];
    if cfg!(feature = "iostream") {
        defs.push(("SI_SUPPORT_IOSTREAMS", None));
    }

    // Converter selection: these four macros are mutually exclusive (SimpleIni.h:2818-2825).
    // Exactly one must be active; priority order: convert-generic > convert-win32 > convert-icu > none.
    if cfg!(feature = "convert-generic") {
        defs.push(("SI_CONVERT_GENERIC", None));
    } else if cfg!(feature = "convert-win32") {
        defs.push(("SI_CONVERT_WIN32", None));
    } else if cfg!(feature = "convert-icu") {
        defs.push(("SI_CONVERT_ICU", None));
    } else {
        defs.push(("SI_NO_CONVERSION", None));
    }

    defs
}

fn main() {
    let legacy_root = PathBuf::from("../simpleini");
    let shim = PathBuf::from("shim/simpleini_ffi.cpp");
    let header = PathBuf::from("shim/simpleini_ffi.h");

    let defines = active_defines();

    let mut build = cc::Build::new();
    build.cpp(true);
    build.compiler("clang++");
    build.file(&shim);
    build.include(&legacy_root);
    build.include("shim");
    build.flag_if_supported("-std=c++17");
    for (k, v) in &defines {
        build.define(k, v.as_deref());
    }

    if env::var("CARGO_LLVM_COV").is_ok() {
        build.flag("-fprofile-instr-generate");
        build.flag("-fcoverage-mapping");
    }

    build.compile("simpleini_ffi_shim");

    let mut bindgen_builder = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .clang_arg(format!("-I{}", legacy_root.display()))
        .clang_arg("-Ishim");
    for (k, v) in &defines {
        bindgen_builder = bindgen_builder.clang_arg(match v {
            Some(val) => format!("-D{}={}", k, val),
            None => format!("-D{}", k),
        });
    }

    let bindings = bindgen_builder
        .allowlist_function("simpleini_.*")
        .allowlist_type("simpleini_.*")
        .allowlist_var("SIMPLEINI_.*")
        .generate()
        .expect("bindgen generate");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings.write_to_file(out.join("bindings.rs")).unwrap();

    println!("cargo:rerun-if-changed={}", shim.display());
    println!("cargo:rerun-if-changed={}", header.display());
}
