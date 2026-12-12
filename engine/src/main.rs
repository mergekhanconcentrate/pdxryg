#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh

fn main() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // Mitigate WebKitGTK 4.1 DMA-BUF blank-screen / GBM crashes on Wayland + NVIDIA/Mesa
        // before GTK/WebKit initializes or any background threads spawn.
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    vexel_lib::run();
}
