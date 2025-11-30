use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    #[cfg(feature = "v2")]
    let (memory_x_name, memory_x) = (
        "memory_microbit_v2.x",
        include_bytes!("memory_microbit_v2.x"),
    );

    #[cfg(feature = "v1")]
    let (memory_x_name, memory_x) = (
        "memory_microbit_v1.x",
        include_bytes!("memory_microbit_v1.x"),
    );

    // Put the linker script somewhere the linker can find it
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join(memory_x_name))
        .unwrap()
        .write_all(memory_x)
        .unwrap();
    println!("cargo:rustc-link-search={}", out.display());

    // Only re-run the build script when memory.x is changed,
    // instead of when any part of the source code changes.
    println!("cargo:rerun-if-changed={}", memory_x_name);
}
