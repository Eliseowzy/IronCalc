// Finx vendors a fixed crates.io release; report that release deterministically.
fn main() {
    println!("cargo:rustc-env=GIT_VERSION={}", env!("CARGO_PKG_VERSION"));
}
