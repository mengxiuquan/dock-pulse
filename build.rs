// 编译期脚本：将 res/app.manifest 嵌入 Windows 可执行文件资源段
// 仅在 Windows 目标平台执行，确保多屏高 DPI (PerMonitorV2) 原生生效。

fn main() {
    println!("cargo:rerun-if-changed=res/app.manifest");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest::embed_manifest_file("res/app.manifest")
            .expect("嵌入 Windows PerMonitorV2 清单失败");
    }
}
