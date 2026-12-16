fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // NativeActivity loads the library before android_main. Fail at link
        // time if the NDK cannot resolve a symbol required by prebuilt Skia.
        println!("cargo:rustc-link-arg-cdylib=-Wl,--no-undefined,-z,max-page-size=16384");
    }
    slint_build::compile("ui/app.slint").expect("failed to compile Slint UI");
}
