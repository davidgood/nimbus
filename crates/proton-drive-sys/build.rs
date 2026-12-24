
fn main() {
    let sdk_dir = std::env::var("PROTON_DRIVE_SDK_DIR")
        .expect("PROTON_DRIVE_SDK_DIR must be set");

    println!("cargo:rustc-link-search=native={sdk_dir}");
    println!("cargo:rerun-if-env-changed=PROTON_DRIVE_SDK_DIR");
}