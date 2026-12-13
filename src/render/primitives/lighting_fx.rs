// 3D 物理级拟物光影、斜向倒角、物理内凹槽与拟物螺丝原语库
#![allow(dead_code)]

use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    ID2D1BitmapBrush, ID2D1DeviceContext, ID2D1Geometry, ID2D1RenderTarget, D2D1_ELLIPSE,
    D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT,
};

use crate::render::resources::{d2d_color, solid_brush};
use crate::theme::palette::Rgba;

/// 45° 对角受光金属/玻璃倒角描边（左上极亮受光 -> 中段自然过渡 -> 右下深沉背光，彻底根治卡通描边廉价感！）
pub fn stroke_bevel_rr(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    radius: f32,
    light_tl: Rgba,
    mid: Rgba,
    dark_br: Rgba,
    width: f32,
) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(light_tl) },
        D2D1_GRADIENT_STOP { position: 0.42, color: d2d_color(mid) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(dark_br) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.right, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b, width, None);
            }
        }
    }
}

/// 异形多边形 / 贝塞尔曲面的 45° 斜向受光 3D 倒角描边
pub fn stroke_bevel_geo(
    ctx: &ID2D1DeviceContext,
    geo: &ID2D1Geometry,
    bounds: D2D_RECT_F,
    light_tl: Rgba,
    mid: Rgba,
    dark_br: Rgba,
    width: f32,
) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(light_tl) },
        D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(mid) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(dark_br) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: bounds.left, y: bounds.top },
                endPoint: D2D_POINT_2F { x: bounds.right, y: bounds.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.DrawGeometry(geo, &b, width, None);
            }
        }
    }
}

/// 在圆角实体上铺设真实微距物理材质贴图（CNC 拉丝金属 / 哑光颗粒 / 珍珠母贝丝绸）
pub fn overlay_material_rr(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    radius: f32,
    brush: Option<&ID2D1BitmapBrush>,
    opacity: f32,
) {
    let Some(b) = brush else { return };
    unsafe {
        b.SetOpacity(opacity.clamp(0.0, 1.0));
        ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, b);
        b.SetOpacity(1.0);
    }
}

/// 在异形多边形 / 贝塞尔曲线上铺设真实微距物理材质贴图
pub fn overlay_material_geo(
    ctx: &ID2D1DeviceContext,
    geo: &ID2D1Geometry,
    brush: Option<&ID2D1BitmapBrush>,
    opacity: f32,
) {
    let Some(b) = brush else { return };
    unsafe {
        b.SetOpacity(opacity.clamp(0.0, 1.0));
        ctx.FillGeometry(geo, b, None);
        b.SetOpacity(1.0);
    }
}

/// 摄影棚顶面柔光箱斜向扫光 + 底部环境桌面反光（赋予圆角柱体/面板浑圆 3D 体积感）
pub fn draw_studio_volume_rr(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, radius: f32, dark_body: bool) {
    let top_a = if dark_body { 0.14 } else { 0.42 };
    let mid_a = if dark_body { 0.00 } else { 0.04 };
    let shade_a = if dark_body { 0.36 } else { 0.12 };
    let bounce_a = if dark_body { 0.10 } else { 0.24 };

    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(255, 255, 255, top_a)) },
        D2D1_GRADIENT_STOP { position: 0.24, color: d2d_color(Rgba::from_rgb(255, 255, 255, mid_a)) },
        D2D1_GRADIENT_STOP { position: 0.86, color: d2d_color(Rgba::from_rgb(0, 0, 0, shade_a)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(255, 252, 246, bounce_a)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b);
            }
        }
    }
}

/// 顶层蓝宝石/亚克力光学玻璃斜向扫光反光罩（在文字和微仪表绘制完毕后盖在最顶层，将文字"封进物理玻璃屏"！）
pub fn draw_glass_overlay_glare(ctx: &ID2D1DeviceContext, rect: D2D_RECT_F, radius: f32, intensity: f32) {
    let a = intensity.clamp(0.0, 0.28);
    if a <= 0.005 {
        return;
    }
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(255, 255, 255, a)) },
        D2D1_GRADIENT_STOP { position: 0.32, color: d2d_color(Rgba::from_rgb(255, 255, 255, a * 0.28)) },
        D2D1_GRADIENT_STOP { position: 0.44, color: d2d_color(Rgba::from_rgb(255, 255, 255, 0.0)) },
        D2D1_GRADIENT_STOP { position: 0.78, color: d2d_color(Rgba::from_rgb(255, 255, 255, 0.0)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(Rgba::from_rgb(255, 255, 255, a * 0.36)) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left + (rect.right - rect.left) * 0.12, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.left + (rect.right - rect.left) * 0.36, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b);
            }
        }
    }
}

/// 部件叠层局部柔和接触影（仅用于壳体内部叠层部件，如亚克力盖压在铝座上；外轮廓统一由 GPU Shadow Shader 渲染！）
pub fn draw_inner_part_shadow_geo(ctx: &ID2D1DeviceContext, geo: &ID2D1Geometry, rgb: Rgba, strength: f32) {
    const PASS: [(f32, f32, f32); 3] = [(2.6, 3.8, 0.14), (1.4, 2.2, 0.22), (0.6, 1.0, 0.30)];
    let mut prev = Matrix3x2::default();
    unsafe {
        ctx.GetTransform(&mut prev);
        for (ox, oy, w) in PASS {
            let mut m = prev;
            m.M31 += ox;
            m.M32 += oy;
            ctx.SetTransform(&m);
            if let Some(b) = solid_brush(ctx, rgb.with_alpha((strength * w).clamp(0.0, 0.38))) {
                ctx.FillGeometry(geo, &b, None);
            }
        }
        ctx.SetTransform(&prev);
    }
}

/// 保留接口兼容（外轮廓阴影已统一升级为 GPU 真实高斯阴影管线，此处为空操作杜绝重复脏影）
#[inline]
pub fn draw_directional_shadow_rr(_ctx: &ID2D1DeviceContext, _rect: D2D_RECT_F, _radius: f32, _rgb: Rgba, _strength: f32) {}

#[inline]
pub fn draw_directional_shadow_geo(_ctx: &ID2D1DeviceContext, _geo: &ID2D1Geometry, _rgb: Rgba, _strength: f32) {}

/// 拟物玻璃底部聚焦折射微光斑
pub fn draw_caustic_spot(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, rx: f32, ry: f32, tint: Rgba) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(tint) },
        D2D1_GRADIENT_STOP { position: 0.50, color: d2d_color(tint.with_alpha(tint.a * 0.40)) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(tint.with_alpha(0.0)) },
    ];
    unsafe {
        let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: D2D_POINT_2F { x: cx, y: cy },
            gradientOriginOffset: D2D_POINT_2F::default(),
            radiusX: rx.max(4.0),
            radiusY: ry.max(3.0),
        };
        if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: rx, radiusY: ry }, &b);
        }
    }
}

/// 物理内凹槽（Inset Cavity：顶部深内顶棚渐变阴影 + 左上暗壁 + 右下亮倒角反光，营造一眼可触的机械下陷窗口）
pub fn draw_recessed_cavity(
    ctx: &ID2D1DeviceContext,
    rect: D2D_RECT_F,
    radius: f32,
    top_fill: Rgba,
    bot_fill: Rgba,
    dark_rim: Rgba,
    light_rim: Rgba,
) {
    let stops = [
        D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(top_fill) },
        D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(bot_fill) },
    ];
    unsafe {
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b);
            }
        }
        // 顶部柔和递减内阴影（不是生硬一根线，是真实向下衰减的顶棚遮蔽影！）
        let top_ao = [
            D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(Rgba::from_rgb(0, 0, 0, 0.34)) },
            D2D1_GRADIENT_STOP { position: 0.28, color: d2d_color(Rgba::from_rgb(0, 0, 0, 0.08)) },
            D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(Rgba::from_rgb(0, 0, 0, 0.0)) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &top_ao, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: rect.left, y: rect.top },
                endPoint: D2D_POINT_2F { x: rect.left, y: rect.bottom },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius }, &b);
            }
        }
        // 反转 45° 内凹倒角描边（左上暗壁 -> 右下接光亮壁！）
        stroke_bevel_rr(ctx, rect, radius, dark_rim, dark_rim.lerp(light_rim, 0.5), light_rim, 1.25);
    }
}

/// 拟物金属精密一字槽螺丝（凹孔暗影 + 下沿亮高光 + 斜光金属帽 + 深凹一字槽）
pub fn draw_beveled_screw(ctx: &ID2D1DeviceContext, cx: f32, cy: f32, r: f32) {
    unsafe {
        if let Some(hl) = solid_brush(ctx, Rgba::from_rgb(255, 255, 255, 0.82)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + 0.35, y: cy + 0.5 }, radiusX: r + 0.9, radiusY: r + 0.9 }, &hl);
        }
        if let Some(well) = solid_brush(ctx, Rgba::from_rgb(56, 60, 66, 0.78)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx - 0.25, y: cy - 0.3 }, radiusX: r + 0.7, radiusY: r + 0.7 }, &well);
        }
        let stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: d2d_color(Rgba::from_rgb(248, 250, 252, 1.0)) },
            D2D1_GRADIENT_STOP { position: 0.55, color: d2d_color(Rgba::from_rgb(186, 190, 196, 1.0)) },
            D2D1_GRADIENT_STOP { position: 1.0, color: d2d_color(Rgba::from_rgb(112, 116, 122, 1.0)) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: cx - r, y: cy - r },
                endPoint: D2D_POINT_2F { x: cx + r, y: cy + r },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &b);
            }
        }
        if let Some(slot) = solid_brush(ctx, Rgba::from_rgb(44, 48, 54, 0.88)) {
            ctx.DrawLine(
                D2D_POINT_2F { x: cx - r * 0.65, y: cy - r * 0.42 },
                D2D_POINT_2F { x: cx + r * 0.65, y: cy + r * 0.42 },
                &slot,
                0.8,
                None,
            );
        }
    }
}

/// 精雕 3D 光学宝石镜片（多层同心镜筒暗井 + 偏心深宝石球 + 底部透明红折射月牙 + 左上冷白镜头镀膜弧光）
pub fn draw_sculpted_gem_lens(
    ctx: &ID2D1DeviceContext,
    cx: f32,
    cy: f32,
    outer_r: f32,
    bezel_light: Rgba,
    bezel_dark: Rgba,
    gem_hi: Rgba,
    gem_mid: Rgba,
    gem_deep: Rgba,
) {
    unsafe {
        // 1. 底座金属外圈右下微影 + 45° 斜光抛光金属外环
        if let Some(ao) = solid_brush(ctx, Rgba::from_rgb(0, 0, 0, 0.34)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + 1.0, y: cy + 1.6 }, radiusX: outer_r + 0.8, radiusY: outer_r + 0.8 }, &ao);
        }
        let ring_stops = [
            D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(bezel_light) },
            D2D1_GRADIENT_STOP { position: 0.48, color: d2d_color(bezel_light.lerp(bezel_dark, 0.45)) },
            D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(bezel_dark) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &ring_stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: cx - outer_r, y: cy - outer_r },
                endPoint: D2D_POINT_2F { x: cx + outer_r, y: cy + outer_r },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: outer_r, radiusY: outer_r }, &b);
            }
        }
        // 2. 反向内倒角凹斜面（左暗右亮，做出机械车削内斜坡！）
        let slope_r = outer_r * 0.80;
        let slope_stops = [
            D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(bezel_dark) },
            D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(bezel_light) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &slope_stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: cx - slope_r, y: cy - slope_r },
                endPoint: D2D_POINT_2F { x: cx + slope_r, y: cy + slope_r },
            };
            if let Ok(b) = ctx.CreateLinearGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: slope_r, radiusY: slope_r }, &b);
            }
        }
        // 3. 深黑镜头暗筒 + 偏心深宝石光学球体
        let well_r = outer_r * 0.70;
        if let Some(w) = solid_brush(ctx, Rgba::from_rgb(16, 6, 8, 0.96)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: well_r, radiusY: well_r }, &w);
        }
        let gem_r = outer_r * 0.62;
        let gem_stops = [
            D2D1_GRADIENT_STOP { position: 0.00, color: d2d_color(gem_hi) },
            D2D1_GRADIENT_STOP { position: 0.45, color: d2d_color(gem_mid) },
            D2D1_GRADIENT_STOP { position: 1.00, color: d2d_color(gem_deep) },
        ];
        if let Ok(col) = ID2D1RenderTarget::CreateGradientStopCollection(ctx, &gem_stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: -gem_r * 0.28, y: -gem_r * 0.30 },
                radiusX: gem_r,
                radiusY: gem_r,
            };
            if let Ok(b) = ctx.CreateRadialGradientBrush(&props, None, &col) {
                ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: gem_r, radiusY: gem_r }, &b);
            }
        }
        // 4. 宝石底缘内部透射亮弧 + 左上冷白镜面镀膜反光弧
        if let Some(caustic) = solid_brush(ctx, gem_hi.with_alpha(0.42)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + gem_r * 0.16, y: cy + gem_r * 0.46 }, radiusX: gem_r * 0.44, radiusY: gem_r * 0.18 }, &caustic);
        }
        if let Some(spec) = solid_brush(ctx, Rgba::from_rgb(255, 250, 250, 0.92)) {
            ctx.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx - gem_r * 0.30, y: cy - gem_r * 0.34 }, radiusX: gem_r * 0.32, radiusY: gem_r * 0.20 }, &spec);
        }
    }
}

#[allow(dead_code)]
pub fn draw_brushed_metal_sheen(_ctx: &ID2D1DeviceContext, _rect: D2D_RECT_F, _alpha: f32) {}
