// The tray's "Other system tray icons" list shows the exe's FileDescription.
fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set("FileDescription", "Glint Compact");
    res.set("ProductName", "Glint Compact");
    res.set("InternalName", "Glint Compact");
    res.set("OriginalFilename", "GlintCompact.exe");
    res.compile().unwrap();
}
