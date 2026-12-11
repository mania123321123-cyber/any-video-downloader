// Runs before compiling. On Windows it stamps the AVD icon onto the .exe file itself
// (what you see in File Explorer, the taskbar and the Start menu).
fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Any Video Downloader");
        res.set("FileDescription", "Any Video Downloader");
        // If this fails the app still builds, it just won't have the .exe icon.
        if let Err(e) = res.compile() {
            println!("cargo:warning=Could not embed icon: {e}");
        }
    }
}
