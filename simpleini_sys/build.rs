use std::{env, path::PathBuf};

fn main() {
    let legacy_root = PathBuf::from("../simpleini");
    let shim = PathBuf::from("shim/simpleini_ffi.cpp");
    let header = PathBuf::from("shim/simpleini_ffi.h");

    let mut build = cc::Build::new();
    build.cpp(true);
    build.compiler("clang++");
    build.file(&shim);
    build.include(&legacy_root);
    build.include("shim");
    build.flag_if_supported("-std=c++17");
    build.flag("-DSI_SUPPORT_IOSTREAMS");
    build.flag("-DSIMPLEINI_COVERAGE");

    if env::var("CARGO_LLVM_COV").is_ok() {
        build.flag("-fprofile-instr-generate");
        build.flag("-fcoverage-mapping");
        build.flag("-DSIMPLEINI_COVERAGE");
    }

    build.compile("simpleini_ffi_shim");

    let bindings = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .clang_arg(format!("-I{}", legacy_root.display()))
        .clang_arg("-Ishim")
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
