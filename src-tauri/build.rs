fn main() {
    if std::env::var_os("CARGO_FEATURE_GPU_VULKAN").is_some() {
        graphics_card();
    }
    tauri_build::build()
}

/// voxxa must start, and load a model on the processor, on a PC with no Vulkan driver.
fn graphics_card() {
    println!("cargo:rerun-if-env-changed=CMAKE_PROJECT_INCLUDE");
    let include = std::env::var("CMAKE_PROJECT_INCLUDE").unwrap_or_default();
    assert!(
        include.replace('\\', "/").ends_with("cmake/gpu-vulkan.cmake"),
        "gpu-vulkan needs CMAKE_PROJECT_INCLUDE set to the full path of src-tauri/cmake/gpu-vulkan.cmake; \
         then run cargo clean --release -p whisper-rs-sys, which does not build again by itself \
         (without --release for a debug build)"
    );
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // A whisper.cpp built without that file lacks this name, so the link fails and says what to do.
        // Programs only: some tests have no whisper.cpp in them.
        println!(
            "cargo:rustc-link-arg-bins=/INCLUDE:voxxa_run_cargo_clean_release_p_whisper_rs_sys"
        );
        println!("cargo:rustc-link-arg=/DELAYLOAD:vulkan-1.dll");
        println!("cargo:rustc-link-arg=delayimp.lib");
    }
}
