// The launcher's own icon (the "VI" cut on the slant, `ui/cta.ico`) put in the exe, for the file explorer
// and the taskbar. The same drawing as `logo::mark64`, which the window uses.
fn main() {
    println!("cargo:rerun-if-changed=cta.rc");
    println!("cargo:rerun-if-changed=ui/cta.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("cta.rc", embed_resource::NONE).manifest_optional().unwrap();
    }
}
