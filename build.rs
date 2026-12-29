fn main() {
    cc::Build::new()
        .file("c/cimage.c")
        .include("c")
        .compile("cimage");

    println!("cargo:rerun-if-changed=c/cimage.c");
    println!("cargo:rerun-if-changed=c/cimage.h");
}