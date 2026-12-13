// 共享 GPU 图形工厂（进程级唯一 D3D11/D2D/DWrite/DComp）与按窗口独立的 DirectComposition 渲染表面
// 全进程共享单一 D3D11Device 与 D2D1Device，使多浮窗常驻内存压缩至理论下限。

use windows::core::{Interface, Result};
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, HWND};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Factory1,
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, IDXGIDevice, IDXGIDevice3, IDXGIFactory2, IDXGISurface, IDXGISwapChain1,
    DXGI_CREATE_FACTORY_FLAGS, DXGI_PRESENT, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::System::Memory::{SetProcessWorkingSetSizeEx, SETPROCESSWORKINGSETSIZEEX_FLAGS};
use windows::Win32::System::Threading::GetCurrentProcess;

/// 进程级共享图形核心（设备无关工厂 + 共享 D3D11/D2D/DComp 设备）
pub struct GraphicsShared {
    pub d2d_factory: ID2D1Factory1,
    pub dwrite_factory: IDWriteFactory,
    pub d3d_device: ID3D11Device,
    pub d3d_context: ID3D11DeviceContext,
    pub dxgi_factory: IDXGIFactory2,
    pub d2d_device: ID2D1Device,
    pub dcomp_device: IDCompositionDevice,
}

impl GraphicsShared {
    /// 创建共享图形核心（优先硬件加速，无 GPU/远程桌面环境下自动回退 WARP 软件光栅化）
    pub fn new() -> Result<Self> {
        unsafe {
            let d2d_factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

            let (d3d_device, d3d_context) = create_d3d11_device()?;
            let dxgi_device: IDXGIDevice = d3d_device.cast()?;
            let dxgi_factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let d2d_device = d2d_factory.CreateDevice(&dxgi_device)?;
            let dcomp_device: IDCompositionDevice = DCompositionCreateDevice(&dxgi_device)?;

            Ok(Self {
                d2d_factory,
                dwrite_factory,
                d3d_device,
                d3d_context,
                dxgi_factory,
                d2d_device,
                dcomp_device,
            })
        }
    }

    /// 显卡驱动重置后就地重建设备相关资源
    pub fn recreate_device(&mut self) -> Result<()> {
        unsafe {
            let (d3d_device, d3d_context) = create_d3d11_device()?;
            let dxgi_device: IDXGIDevice = d3d_device.cast()?;
            let dxgi_factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let d2d_device = self.d2d_factory.CreateDevice(&dxgi_device)?;
            let dcomp_device: IDCompositionDevice = DCompositionCreateDevice(&dxgi_device)?;
            self.d3d_device = d3d_device;
            self.d3d_context = d3d_context;
            self.dxgi_factory = dxgi_factory;
            self.d2d_device = d2d_device;
            self.dcomp_device = dcomp_device;
            Ok(())
        }
    }

    /// 主动通知 DXGI 显卡驱动回收初始化临时显存/着色器缓存，并温和修剪冷内存页
    pub fn trim_memory(&self) {
        unsafe {
            if let Ok(dxgi3) = self.d3d_device.cast::<IDXGIDevice3>() {
                dxgi3.Trim();
            }
            let _ = SetProcessWorkingSetSizeEx(
                GetCurrentProcess(),
                usize::MAX,
                usize::MAX,
                SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
            );
        }
    }
}

unsafe fn create_d3d11_device() -> Result<(ID3D11Device, ID3D11DeviceContext)> {
    let levels = [D3D_FEATURE_LEVEL_11_0];
    let mut dev = None;
    let mut ctx = None;
    let hw = D3D11CreateDevice(
        None,
        D3D_DRIVER_TYPE_HARDWARE,
        None,
        D3D11_CREATE_DEVICE_BGRA_SUPPORT,
        Some(&levels),
        D3D11_SDK_VERSION,
        Some(&mut dev),
        None,
        Some(&mut ctx),
    );
    if hw.is_ok() {
        return Ok((dev.unwrap(), ctx.unwrap()));
    }
    D3D11CreateDevice(
        None,
        D3D_DRIVER_TYPE_WARP,
        None,
        D3D11_CREATE_DEVICE_BGRA_SUPPORT,
        Some(&levels),
        D3D11_SDK_VERSION,
        Some(&mut dev),
        None,
        Some(&mut ctx),
    )?;
    Ok((dev.unwrap(), ctx.unwrap()))
}

/// 单个无边框浮窗专用的 DirectComposition + Direct2D 透明渲染表面
pub struct WindowSurface {
    _hwnd: HWND,
    swap_chain: IDXGISwapChain1,
    d2d_ctx: ID2D1DeviceContext,
    _dcomp_target: IDCompositionTarget,
    _dcomp_visual: IDCompositionVisual,
    phys_w: u32,
    phys_h: u32,
    dpi: f32,
}

impl WindowSurface {
    pub fn new(shared: &GraphicsShared, hwnd: HWND, phys_w: u32, phys_h: u32, dpi: f32) -> Result<Self> {
        let w = phys_w.max(1);
        let h = phys_h.max(1);
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: w,
            Height: h,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo: false.into(),
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            Flags: 0,
        };
        unsafe {
            let swap_chain = shared
                .dxgi_factory
                .CreateSwapChainForComposition(&shared.d3d_device, &desc, None)?;
            let d2d_ctx = shared
                .d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            // 透明合成表面必须使用灰度抗锯齿，防止 ClearType 边缘产生彩色杂边
            d2d_ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);

            let dcomp_target = shared.dcomp_device.CreateTargetForHwnd(hwnd, true)?;
            let dcomp_visual = shared.dcomp_device.CreateVisual()?;
            dcomp_visual.SetContent(&swap_chain)?;
            dcomp_target.SetRoot(&dcomp_visual)?;
            shared.dcomp_device.Commit()?;

            let mut s = Self {
                _hwnd: hwnd,
                swap_chain,
                d2d_ctx,
                _dcomp_target: dcomp_target,
                _dcomp_visual: dcomp_visual,
                phys_w: w,
                phys_h: h,
                dpi,
            };
            s.bind_backbuffer()?;
            Ok(s)
        }
    }

    /// 尺寸或 DPI 变更时精确按物理像素重建 SwapChain 后缓冲（严控显存开销）
    pub fn resize(&mut self, phys_w: u32, phys_h: u32, dpi: f32) -> Result<()> {
        let w = phys_w.max(1);
        let h = phys_h.max(1);
        if w == self.phys_w && h == self.phys_h && (dpi - self.dpi).abs() < 0.1 {
            return Ok(());
        }
        self.dpi = dpi;
        self.phys_w = w;
        self.phys_h = h;
        unsafe {
            self.d2d_ctx.SetTarget(None);
            self.swap_chain.ResizeBuffers(
                2,
                w,
                h,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                DXGI_SWAP_CHAIN_FLAG(0),
            )?;
            self.bind_backbuffer()?;
        }
        Ok(())
    }

    unsafe fn bind_backbuffer(&mut self) -> Result<()> {
        let surface: IDXGISurface = self.swap_chain.GetBuffer(0)?;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: self.dpi,
            dpiY: self.dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        let bmp: ID2D1Bitmap1 = self.d2d_ctx.CreateBitmapFromDxgiSurface(&surface, Some(&props))?;
        self.d2d_ctx.SetTarget(&bmp);
        self.d2d_ctx.SetDpi(self.dpi, self.dpi);
        Ok(())
    }

    /// 执行单帧透明渲染与提交；若返回 Ok(true) 表示触发 D2DERR_RECREATE_TARGET 需要外部重建
    pub fn draw_frame<F>(&self, shared: &GraphicsShared, draw_fn: F) -> Result<bool>
    where
        F: FnOnce(&ID2D1DeviceContext, f32, f32),
    {
        let dip_w = self.phys_w as f32 * 96.0 / self.dpi;
        let dip_h = self.phys_h as f32 * 96.0 / self.dpi;
        unsafe {
            self.d2d_ctx.BeginDraw();
            // 清屏为完全透明，交由 DWM Acrylic 或 Premultiplied Alpha 玻璃底板合成
            self.d2d_ctx.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            draw_fn(&self.d2d_ctx, dip_w, dip_h);
            match self.d2d_ctx.EndDraw(None, None) {
                Ok(()) => {
                    let _ = self.swap_chain.Present(0, DXGI_PRESENT(0));
                    shared.dcomp_device.Commit()?;
                    Ok(false)
                }
                Err(e) if e.code() == D2DERR_RECREATE_TARGET => Ok(true),
                Err(e) => Err(e),
            }
        }
    }

    #[allow(dead_code)]
    pub fn d2d_context(&self) -> &ID2D1DeviceContext {
        &self.d2d_ctx
    }
}
