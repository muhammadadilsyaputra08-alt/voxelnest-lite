fn main() {
    // Android: paksa tautan ke libc++_shared (oboe/cpal butuh __cxa_pure_virtual dkk.).
    // Diletakkan di crate akhir agar tidak dibuang oleh --as-needed.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-lib=c++_shared");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
