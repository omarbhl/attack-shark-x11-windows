#[cfg(target_os = "windows")]
fn main() {
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .set("ProductName", "AttackShark X11 Windows")
        .set(
            "FileDescription",
            "Attack Shark X11 mouse settings for Windows",
        )
        .compile()
        .expect("failed to embed Windows icon");
}

#[cfg(not(target_os = "windows"))]
fn main() {}
