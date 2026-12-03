fn main() {
    let t = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if t == "android" {
        println!("cargo:rustc-link-lib=c++abi");
    }
}
