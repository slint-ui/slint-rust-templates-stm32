use std::path::PathBuf;

fn main() {
    let mut config = slint_build::CompilerConfiguration::new();

    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "none" {
        // The board draws with the software renderer, which needs the images and fonts prepared.
        config = config.embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer);

        // Put memory.x first in the search path, because some crates bring their own.
        let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        std::fs::copy("memory.x", out_dir.join("memory.x")).unwrap();
        println!("cargo:rerun-if-changed=memory.x");
        println!("cargo:rustc-link-search={}", out_dir.display());
        for arg in ["--nmagic", "-Tlink.x", "-Tdefmt.x"] {
            println!("cargo:rustc-link-arg-bins={arg}");
        }
    }

    slint_build::compile_with_config(".", config).unwrap();
}
