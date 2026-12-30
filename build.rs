fn main() {
    println!("cargo:rerun-if-changed=assets/terminal.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/terminal.ico")
        .set("ProductName", "tweakterm")
        .set("FileDescription", "tweakterm")
        .compile()
        .expect("the app icon can be embedded");
}
