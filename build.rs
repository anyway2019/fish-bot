use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let win32_lib_dir = manifest_dir.join("tools").join("mingw").join("lib");
    println!("cargo:rustc-link-search=native={}", win32_lib_dir.display());
    println!("cargo:rerun-if-changed={}", win32_lib_dir.display());
    let icon = manifest_dir.join("assets").join("autofish.ico");
    let resource = manifest_dir.join("assets").join("autofish_res.o");
    println!("cargo:rustc-link-arg={}", resource.display());
    println!("cargo:rerun-if-changed={}", icon.display());
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("app.rc").display()
    );
}
