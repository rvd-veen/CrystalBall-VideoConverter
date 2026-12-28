fn main() {
    println!("cargo:rerun-if-changed=assets/CrystalBall.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/CrystalBall.ico")
            .set("ProductName", "Crystal Ball Video Converter")
            .set("FileDescription", "Crystal Ball Video Converter")
            .set("CompanyName", "Crystal Ball Video Converter");
        res.compile().expect("Windows resources");
    }
}
