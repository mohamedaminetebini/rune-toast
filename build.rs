//! Windows gives a program 1 MiB of stack, which a debug build of a Rune window overflows.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-examples=/STACK:8388608");
    }
}
