fn main() {
    println!("cargo:rerun-if-changed=assets/CrystalBall.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/CrystalBall.ico")
            .set("ProductName", "Memory Ball Video Maker")
            .set("FileDescription", "Memory Ball Video Maker")
            .set("CompanyName", "Memory Ball Video Maker");
        res.compile().expect("Windows resources");
    }
}
