fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("iconGEN01.ico");
        res.compile().unwrap();
    }
}