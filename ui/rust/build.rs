fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // libsteam_api.so is bundled next to this library. The rpath of the runner
    // does not apply to our dependencies, so we need our own.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-cdylib=-Wl,-rpath,$ORIGIN");
    }
}
