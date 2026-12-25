fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // NativeActivity loads the library before android_main. Fail at link
        // time if the NDK cannot resolve a symbol required by prebuilt Skia.
        println!("cargo:rustc-link-arg-cdylib=-Wl,--no-undefined,-z,max-page-size=16384");
    }
    // Keep JPEGs compressed in the library instead of embedding decoded pixel
    // textures. The image decoder is already needed for the glass backdrop.
    let config = slint_build::CompilerConfiguration::new()
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/app.slint", config).expect("failed to compile Slint UI");
}
