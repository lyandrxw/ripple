//! Gives ripple.exe its icon and version details.
fn main() {
    println!("cargo:rerun-if-changed=assets/ripple.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("assets/ripple.ico").set("ProductName", "Ripple").set("FileDescription", "Ripple").set("CompanyName", "lyandrxw").set("LegalCopyright", "Copyright (c) 2026 lyandrxw. MIT licence.").set("OriginalFilename", "ripple.exe");
    r.compile().unwrap();
}
