// 单窗体一体化高奢灵动岛运行时核心状态容器

use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;

use super::messages::{HotkeyGuard, WM_APP_DATA_READY, WM_APP_NOTIFY, WM_APP_TRAY};
use super::power_guard::PowerAndShellGuard;
use crate::anim::spring::Spring1D;
use crate::anim::FrameScheduler;
use crate::audio::wasapi::AudioCaptureWorker;
use crate::audio::AudioSnapshot;
use crate::config::codec::load_or_create;
use crate::config::AppConfig;
use crate::notify::listener::NotificationListener;
use crate::notify::shell_hook::ShellHookGuard;
use crate::notify::IslandNotification;
use crate::render::baked::BakedShellCache;
use crate::render::device::GraphicsShared;
use crate::render::gpu_shadow::GpuShadowLayer;
use crate::render::layouts::{IslandHitZones, IslandTab};
use crate::render::pbr::PbrShellCache;
use crate::render::resources::SharedStrokes;
use crate::render::text::FontKit;
use crate::sensors::proc_net::ProcessNetMonitor;
use crate::sensors::snapshot::MetricsSnapshot;
use crate::sensors::worker::SensorWorker;
use crate::theme::metrics::{
    canvas_size_for_body, DEFAULT_TOP_MARGIN_DIP, SHADOW_PAD_BOTTOM, SHADOW_PAD_TOP, SHADOW_PAD_X,
};
use crate::theme::palette::Rgba;
use crate::window::dpi::{dip_to_phys, monitor_work_area_for_window, primary_work_area, window_dpi};
use crate::window::floating::{FloatingWindow, WndProcFn};
use crate::window::tray::TrayHost;

pub struct AppState {
    pub cfg: AppConfig,
    pub cfg_path: PathBuf,
    pub shared: GraphicsShared,
    pub fonts: FontKit,
    pub strokes: SharedStrokes,

    /// 唯一一体化高奢灵动岛窗体与 3D 物理光追缓存/GPU 硬件阴影管线
    pub island_win: FloatingWindow,
    pub baked_cache: BakedShellCache,
    pub pbr_cache: PbrShellCache,
    pub gpu_shadow: GpuShadowLayer,
    pub album_cover: Option<ID2D1Bitmap>,
    pub walnut_wood: Option<ID2D1Bitmap>,
    pub album_accent: Option<Rgba>,

    /// 托盘、全局热键、ShellHook 任务栏闪烁钩子与电源锁屏休眠守护
    pub tray: TrayHost,
    pub _hotkeys: HotkeyGuard,
    pub shell_hook: ShellHookGuard,
    pub power_guard: PowerAndShellGuard,

    /// 后台硬件遥测、桌面音频环回、通知监听与按需进程网速监控
    pub sensor_worker: SensorWorker,
    pub audio_worker: AudioCaptureWorker,
    pub notify_listener: NotificationListener,
    pub proc_net: ProcessNetMonitor,
    pub latest_metrics: MetricsSnapshot,
    pub latest_audio: AudioSnapshot,
    pub active_notification: Option<IslandNotification>,

    /// 灵动岛弹簧变形与展开控制台状态
    pub scheduler: FrameScheduler,
    pub expanded: bool,
    pub active_tab: IslandTab,
    pub body_w: Spring1D,
    pub body_h: Spring1D,
    /// 当前 Win32 窗口与 SwapChain 实际锁定的逻辑本体尺寸（展开/收缩动画全程不变，彻底消除每帧 ResizeBuffers！）
    pub window_bound_w: f32,
    pub window_bound_h: f32,
    /// 展开后延迟首刷进程网速，避免点击瞬间主线程枚举系统套接字阻塞首帧动画
    pub proc_net_pending_init: bool,
    pub session_suspended: bool,
    pub menu_open: bool,

    /// 最新一帧精确点击命中区
    pub hits: IslandHitZones,
}

impl AppState {
    pub fn initialize(wndproc: WndProcFn) -> Result<Self> {
        let (cfg, cfg_path) = load_or_create();
        let shared = GraphicsShared::new()?;
        let fonts = FontKit::new(&shared.dwrite_factory)?;
        let strokes = SharedStrokes::new(&shared.d2d_factory)?;
        let dark = cfg.theme.prefers_dark_chrome();

        let (init_bw, init_bh) = cfg.theme.compact_body_size();
        let (init_cw, init_ch) = canvas_size_for_body(init_bw, init_bh);
        let work = primary_work_area();
        let rough_x = (work.left + work.right) / 2 - (init_cw as i32) / 2;

        let island_win = FloatingWindow::new(
            &shared,
            "DockPulseUnifiedIsland",
            wndproc,
            rough_x,
            work.top,
            init_cw,
            init_ch,
            cfg.backdrop,
            dark,
            cfg.click_through,
            true,
        )?;

        // 懒加载重型 GPU 资源：胡桃木贴图与阴影着色器均不在冷启动预创建，压低常驻私有工作集
        let walnut_wood = None;
        let gpu_shadow = GpuShadowLayer::new();
        let baked_cache = BakedShellCache::new();
        let pbr_cache = PbrShellCache::new();

        let tray = TrayHost::new(island_win.hwnd, WM_APP_TRAY);
        let hotkeys = HotkeyGuard::register(island_win.hwnd);
        let shell_hook = ShellHookGuard::install(island_win.hwnd);
        let power_guard = PowerAndShellGuard::install(island_win.hwnd);

        let metrics_arc = Arc::new(RwLock::new(MetricsSnapshot::default()));
        let sensor_worker =
            SensorWorker::start(island_win.hwnd, WM_APP_DATA_READY, cfg.interval_ms, metrics_arc);
        let audio_arc = Arc::new(RwLock::new(AudioSnapshot::default()));
        let audio_worker = AudioCaptureWorker::start(cfg.enable_audio_wave, audio_arc);
        let notify_listener = NotificationListener::start(island_win.hwnd, WM_APP_NOTIFY);

        let mut app = Self {
            cfg,
            cfg_path,
            shared,
            fonts,
            strokes,
            island_win,
            baked_cache,
            pbr_cache,
            gpu_shadow,
            album_cover: None,
            walnut_wood,
            album_accent: None,
            tray,
            _hotkeys: hotkeys,
            shell_hook,
            power_guard,
            sensor_worker,
            audio_worker,
            notify_listener,
            proc_net: ProcessNetMonitor::new(),
            latest_metrics: MetricsSnapshot::default(),
            latest_audio: AudioSnapshot::default(),
            active_notification: None,
            scheduler: FrameScheduler::new(),
            expanded: false,
            active_tab: IslandTab::Network,
            body_w: Spring1D::island(init_bw),
            body_h: Spring1D::island(init_bh),
            window_bound_w: init_bw,
            window_bound_h: init_bh,
            proc_net_pending_init: false,
            session_suspended: false,
            menu_open: false,
            hits: IslandHitZones::default(),
        };
        app.apply_anchor_bounds(init_bw, init_bh);
        Ok(app)
    }

    /// 依据当前锚点（自动顶边正居中或用户拖拽位置）对称计算包含透明投影边的窗体坐标并同步尺寸
    pub fn apply_anchor_bounds(&mut self, body_w: f32, body_h: f32) {
        self.window_bound_w = body_w;
        self.window_bound_h = body_h;
        let dpi = window_dpi(self.island_win.hwnd);
        let work = monitor_work_area_for_window(self.island_win.hwnd);
        let (cw, ch) = canvas_size_for_body(body_w, body_h);
        let pad_x = dip_to_phys(SHADOW_PAD_X, dpi);
        let pad_top = dip_to_phys(SHADOW_PAD_TOP, dpi);
        let pad_bot = dip_to_phys(SHADOW_PAD_BOTTOM, dpi);
        let phys_body_w = dip_to_phys(body_w, dpi);
        let phys_body_h = dip_to_phys(body_h, dpi);

        let center_x = if self.cfg.auto_center_top || self.cfg.center_x < 0 {
            (work.left + work.right) / 2
        } else {
            self.cfg.center_x
        };
        let top_y = if self.cfg.auto_center_top || self.cfg.top_y < 0 {
            work.top + dip_to_phys(DEFAULT_TOP_MARGIN_DIP, dpi)
        } else {
            self.cfg.top_y
        };

        // 钳制胶囊本体不越出当前屏幕工作区（保证展开高大面板时依然完整可见）
        let max_bx = (work.right - phys_body_w).max(work.left);
        let max_by = (work.bottom - phys_body_h).max(work.top);
        let bx = (center_x - phys_body_w / 2).clamp(work.left, max_bx);
        let by = top_y.clamp(work.top, max_by);

        let _ = pad_bot;
        let _ = self.island_win.set_dip_bounds(Some(bx - pad_x), Some(by - pad_top), cw, ch);
    }
}
