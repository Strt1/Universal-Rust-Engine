fn main() {
    slint_build::compile("ui/main.slint").expect("failed to compile Slint UI");

    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|target_os| target_os == "android") {
        println!("cargo:rustc-link-lib=dylib=c++_shared");
    }
}
