use crate::config::{OverlayConfig, Rgb};
use crate::layout::{CornerRadii, MouseButton, OverlayState, OVERLAY_WIDTH};
use crate::win32::*;
use std::ptr::null_mut;

pub struct RenderSurface {
    pub width: i32,
    pub height: i32,
    pub hdc: HDC,
    pub hbm: HBITMAP,
    pub old_hbm: HGDIOBJ,
    pub pixels: *mut u32,
    // Alpha-doğru GDI metin çizimi için geçici yüzey
    pub text_hdc: HDC,
    pub text_hbm: HBITMAP,
    pub text_old_hbm: HGDIOBJ,
    pub text_pixels: *mut u32,
}

impl RenderSurface {
    pub fn new(width: i32, height: i32) -> Self {
        let width = width.max(64);
        let height = height.max(64);
        unsafe {
            let screen_dc = GetDC(null_mut());
            let hdc = CreateCompatibleDC(screen_dc);
            let text_hdc = CreateCompatibleDC(screen_dc);

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height, // Üstten aşağı DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut pixels: *mut core::ffi::c_void = null_mut();
            let hbm = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
            let old_hbm = SelectObject(hdc, hbm);

            let mut text_pixels: *mut core::ffi::c_void = null_mut();
            let text_hbm = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut text_pixels, null_mut(), 0);
            let text_old_hbm = SelectObject(text_hdc, text_hbm);

            SetBkMode(text_hdc, TRANSPARENT);
            SetTextColor(text_hdc, 0x00FFFFFF);

            ReleaseDC(null_mut(), screen_dc);

            Self {
                width,
                height,
                hdc,
                hbm,
                old_hbm,
                pixels: pixels as *mut u32,
                text_hdc,
                text_hbm,
                text_old_hbm,
                text_pixels: text_pixels as *mut u32,
            }
        }
    }

    pub fn resize_if_needed(&mut self, new_w: i32, new_h: i32) {
        let new_w = new_w.max(64);
        let new_h = new_h.max(64);
        if self.width == new_w && self.height == new_h {
            return;
        }
        *self = Self::new(new_w, new_h);
    }

    pub fn slice_mut(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.pixels, (self.width * self.height) as usize) }
    }

    pub fn clear(&mut self, bg_argb_premul: u32) {
        self.slice_mut().fill(bg_argb_premul);
    }

    #[inline(always)]
    pub fn blend_pixel(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8, alpha: f64) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height || alpha <= 0.002 {
            return;
        }
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
        if a == 0 {
            return;
        }
        let idx = (y * self.width + x) as usize;
        unsafe {
            let dst = *self.pixels.add(idx);
            let src_r = (r as u32 * a) / 255;
            let src_g = (g as u32 * a) / 255;
            let src_b = (b as u32 * a) / 255;

            if a == 255 || dst == 0 {
                *self.pixels.add(idx) = (a << 24) | (src_r << 16) | (src_g << 8) | src_b;
                return;
            }

            let inv_a = 255 - a;
            let dst_a = (dst >> 24) & 0xFF;
            let dst_r = (dst >> 16) & 0xFF;
            let dst_g = (dst >> 8) & 0xFF;
            let dst_b = dst & 0xFF;

            let out_a = (a + (dst_a * inv_a) / 255).min(255);
            let out_r = (src_r + (dst_r * inv_a) / 255).min(255);
            let out_g = (src_g + (dst_g * inv_a) / 255).min(255);
            let out_b = (src_b + (dst_b * inv_a) / 255).min(255);

            *self.pixels.add(idx) = (out_a << 24) | (out_r << 16) | (out_g << 8) | out_b;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_pre_mul(
        &mut self,
        text: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        font_height: i32,
        weight: i32,
        color: Rgb,
        alpha: f64,
        center: bool,
    ) {
        if text.is_empty() || w <= 0 || h <= 0 || alpha <= 0.01 {
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width);
        let y1 = (y + h).min(self.height);
        if x1 <= x0 || y1 <= y0 {
            return;
        }

        unsafe {
            // text_pixels üzerinde yalnızca sınırlayıcı kutuyu temizle
            for row in y0..y1 {
                let row_start = (row * self.width + x0) as usize;
                let row_len = (x1 - x0) as usize;
                std::slice::from_raw_parts_mut(self.text_pixels.add(row_start), row_len).fill(0);
            }

            let face = to_wide("Segoe UI");
            let hfont = CreateFontW(
                -font_height.abs(),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                ANTIALIASED_QUALITY,
                0,
                face.as_ptr(),
            );
            let old_font = SelectObject(self.text_hdc, hfont as HGDIOBJ);

            let wide_text = to_wide(text);
            let mut rc = RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            };
            let flags = if center {
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP
            } else {
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP
            };
            DrawTextW(
                self.text_hdc,
                wide_text.as_ptr(),
                (wide_text.len() - 1) as i32,
                &mut rc,
                flags,
            );

            SelectObject(self.text_hdc, old_font);
            DeleteObject(hfont as HGDIOBJ);

            // Çıkarılan parlaklığı ana premultiplied ARGB tamponu üzerine birleştir
            for row in y0..y1 {
                for col in x0..x1 {
                    let idx = (row * self.width + col) as usize;
                    let t_px = *self.text_pixels.add(idx);
                    let tr = (t_px >> 16) & 0xFF;
                    let tg = (t_px >> 8) & 0xFF;
                    let tb = t_px & 0xFF;
                    let lum = (tr + tg * 2 + tb) / 4;
                    if lum > 4 {
                        let cov = (lum as f64 / 255.0) * alpha;
                        self.blend_pixel(col, row, color.r, color.g, color.b, cov);
                    }
                }
            }
        }
    }
}

impl Drop for RenderSurface {
    fn drop(&mut self) {
        unsafe {
            if !self.hdc.is_null() {
                SelectObject(self.hdc, self.old_hbm);
                DeleteObject(self.hbm);
                DeleteDC(self.hdc);
            }
            if !self.text_hdc.is_null() {
                SelectObject(self.text_hdc, self.text_old_hbm);
                DeleteObject(self.text_hbm);
                DeleteDC(self.text_hdc);
            }
        }
    }
}

#[inline(always)]
pub fn sd_rounded_box(px: f64, py: f64, cx: f64, cy: f64, hw: f64, hh: f64, corners: CornerRadii) -> f64 {
    let dx = px - cx;
    let dy = py - cy;
    let r = if dx > 0.0 {
        if dy > 0.0 { corners.br } else { corners.tr }
    } else if dy > 0.0 {
        corners.bl
    } else {
        corners.tl
    };
    let r = r.min(hw).min(hh);
    let qx = dx.abs() - hw + r;
    let qy = dy.abs() - hh + r;
    let out_dist = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let in_dist = qx.max(qy).min(0.0);
    out_dist + in_dist - r
}

#[allow(clippy::too_many_arguments)]
pub fn draw_styled_box(
    surf: &mut RenderSurface,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    corners: CornerRadii,
    border_thickness: f64,
    color: Rgb,
    style_name: &str,
    fill_opacity: f64,
    overall_opacity: f64,
    glow: f64,
) {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let hw = w * 0.5;
    let hh = h * 0.5;

    let glow = glow.clamp(0.0, 1.0);
    let is_neon = style_name.eq_ignore_ascii_case("Neon");
    let glow_radius = if glow > 0.02 || is_neon {
        (8.0 * glow + if is_neon { 4.5 } else { 0.0 }).max(1.0)
    } else {
        0.0
    };

    let pad = (glow_radius * 2.2 + 2.0).ceil() as i32;
    let min_x = (x.floor() as i32 - pad).max(0);
    let max_x = ((x + w).ceil() as i32 + pad).min(surf.width - 1);
    let min_y = (y.floor() as i32 - pad).max(0);
    let max_y = ((y + h).ceil() as i32 + pad).min(surf.height - 1);

    let base_alpha = fill_opacity.clamp(0.04, 1.0);

    for py in min_y..=max_y {
        let fy = py as f64 + 0.5;
        for px in min_x..=max_x {
            let fx = px as f64 + 0.5;
            let d = sd_rounded_box(fx, fy, cx, cy, hw, hh, corners);

            // 1. Dış Işıma (basıldığında veya Neon stilinde)
            if d > 0.0 {
                if glow_radius > 0.1 && d < glow_radius * 2.2 {
                    let g_strength = if glow > 0.01 {
                        0.55 * glow + if is_neon { 0.22 } else { 0.0 }
                    } else {
                        0.28
                    };
                    let glow_alpha = (-d / (glow_radius * 0.65)).exp() * g_strength * overall_opacity;
                    if glow_alpha > 0.004 {
                        surf.blend_pixel(px, py, color.r, color.g, color.b, glow_alpha);
                    }
                }
                continue;
            }

            // 2. İç / Sınır AA kapsama alanı
            let shape_cov = (0.5 - d).clamp(0.0, 1.0);
            if shape_cov <= 0.001 {
                continue;
            }

            // Kenarlığın iç kenarına olan uzaklık
            let inner_d = d + border_thickness;
            let border_cov = (0.5 + inner_d).clamp(0.0, 1.0); // Kenarlıkta 1.0, dolgu içinde 0.0

            // Stile göre boşta dolgu ve kenarlık renklerini hesapla
            let (idle_fill_r, idle_fill_g, idle_fill_b, idle_fill_a, idle_brd_r, idle_brd_g, idle_brd_b, idle_brd_a) =
                if style_name.eq_ignore_ascii_case("Outline") {
                    (color.r, color.g, color.b, 0.02, color.r, color.g, color.b, 0.85)
                } else if is_neon {
                    (
                        color.r,
                        color.g,
                        color.b,
                        base_alpha * 0.48,
                        color.r,
                        color.g,
                        color.b,
                        0.98,
                    )
                } else if style_name.eq_ignore_ascii_case("Glass") {
                    // Yukarıdan aşağıya hafif cam yansıma gradyanı
                    let v_t = ((fy - y) / h).clamp(0.0, 1.0);
                    let spec = (1.0 - v_t) * 0.35;
                    let gr = (color.r as f64 * 0.45 + 255.0 * 0.55) as u8;
                    let gg = (color.g as f64 * 0.45 + 255.0 * 0.55) as u8;
                    let gb = (color.b as f64 * 0.45 + 255.0 * 0.55) as u8;
                    (gr, gg, gb, (base_alpha * 0.55 + spec * 0.2).clamp(0.05, 0.9), 255, 255, 255, 0.72)
                } else if style_name.eq_ignore_ascii_case("Pearl") {
                    let pr = ((color.r as u16 + 255) / 2) as u8;
                    let pg = ((color.g as u16 + 255) / 2) as u8;
                    let pb = ((color.b as u16 + 255) / 2) as u8;
                    (pr, pg, pb, base_alpha * 0.80, 235, 242, 255, 0.82)
                } else if style_name.eq_ignore_ascii_case("Circuit") {
                    (
                        (color.r as f64 * 0.25) as u8,
                        (color.g as f64 * 0.25) as u8,
                        (color.b as f64 * 0.25) as u8,
                        base_alpha * 0.78,
                        color.r,
                        color.g,
                        color.b,
                        0.92,
                    )
                } else {
                    // Gradyan (varsayılan)
                    (color.r, color.g, color.b, base_alpha, color.r, color.g, color.b, 0.86)
                };

            // Yumuşak `glow` değeriyle boşta ve basılı durumlar arasında ara değerle (enterpolasyon)
            let fill_r = (idle_fill_r as f64 + (color.r as f64 - idle_fill_r as f64) * glow) as u8;
            let fill_g = (idle_fill_g as f64 + (color.g as f64 - idle_fill_g as f64) * glow) as u8;
            let fill_b = (idle_fill_b as f64 + (color.b as f64 - idle_fill_b as f64) * glow) as u8;
            let fill_a = idle_fill_a + (0.93 - idle_fill_a) * glow;

            let brd_r = (idle_brd_r as f64 + (255.0 - idle_brd_r as f64) * glow) as u8;
            let brd_g = (idle_brd_g as f64 + (255.0 - idle_brd_g as f64) * glow) as u8;
            let brd_b = (idle_brd_b as f64 + (255.0 - idle_brd_b as f64) * glow) as u8;
            let brd_a = idle_brd_a + (1.0 - idle_brd_a) * glow;

            let final_r = (fill_r as f64 * (1.0 - border_cov) + brd_r as f64 * border_cov) as u8;
            let final_g = (fill_g as f64 * (1.0 - border_cov) + brd_g as f64 * border_cov) as u8;
            let final_b = (fill_b as f64 * (1.0 - border_cov) + brd_b as f64 * border_cov) as u8;
            let final_a = (fill_a * (1.0 - border_cov) + brd_a * border_cov) * shape_cov * overall_opacity;

            surf.blend_pixel(px, py, final_r, final_g, final_b, final_a);
        }
    }
}

pub fn draw_palm_arc(
    surf: &mut RenderSurface,
    mx: f64,
    my: f64,
    scale: f64,
    overall_opacity: f64,
) {
    // İkinci dereceden Bezier eğrisi: Fare yerel koordinatlarında M 14,136 Q 42,122 70,136
    let x0 = mx + 14.0 * scale;
    let y0 = my + 136.0 * scale;
    let x1 = mx + 42.0 * scale;
    let y1 = my + 122.0 * scale;
    let x2 = mx + 70.0 * scale;
    let y2 = my + 136.0 * scale;

    let steps = (80.0 * scale).ceil() as usize;
    let thickness = (1.1 * scale).max(1.0);

    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let inv = 1.0 - t;
        let bx = inv * inv * x0 + 2.0 * inv * t * x1 + t * t * x2;
        let by = inv * inv * y0 + 2.0 * inv * t * y1 + t * t * y2;

        let ix0 = (bx - thickness - 1.0).floor() as i32;
        let ix1 = (bx + thickness + 1.0).ceil() as i32;
        let iy0 = (by - thickness - 1.0).floor() as i32;
        let iy1 = (by + thickness + 1.0).ceil() as i32;

        for py in iy0..=iy1 {
            for px in ix0..=ix1 {
                let dist = ((px as f64 + 0.5 - bx).powi(2) + (py as f64 + 0.5 - by).powi(2)).sqrt();
                let cov = (thickness * 0.65 - dist).clamp(0.0, 1.0);
                if cov > 0.01 {
                    surf.blend_pixel(px, py, 255, 255, 255, cov * 0.22 * overall_opacity);
                }
            }
        }
    }
}

pub fn render_overlay_hud(
    surf: &mut RenderSurface,
    config: &OverlayConfig,
    state: &OverlayState,
    preview_pressed: bool,
    move_mode: bool,
) {
    let scale = config.scale.clamp(0.4, 2.5);
    let pad = (12.0 * scale).ceil();
    let overall_op = config.overall_opacity.clamp(0.1, 1.0);

    surf.clear(0);

    // Taşıma Modu Sınır Çerçevesi
    if move_mode {
        let bw = surf.width as f64 - 4.0;
        let bh = surf.height as f64 - 4.0;
        draw_styled_box(
            surf,
            2.0,
            2.0,
            bw,
            bh,
            CornerRadii::uniform(10.0),
            1.8,
            Rgb::new(56, 189, 248),
            "Neon",
            0.18,
            1.0,
            0.35,
        );
    }

    let start_col = OverlayConfig::parse_hex_color(&config.start_color, Rgb::new(255, 178, 91));
    let end_col = OverlayConfig::parse_hex_color(&config.end_color, Rgb::new(192, 121, 242));
    let border_w = (1.35 * scale).max(1.0);

    // 1. Klavye Tuşlarını Çiz
    for k in &state.keys {
        let kx = pad + k.x * scale;
        let ky = pad + k.y * scale;
        let kw = k.width * scale;
        let kh = k.height * scale;

        let t = (k.x + k.width * 0.5) / OVERLAY_WIDTH;
        let col = OverlayConfig::interpolate_color(start_col, end_col, t);
        let glow = if preview_pressed { 1.0 } else { k.glow };

        draw_styled_box(
            surf,
            kx,
            ky,
            kw,
            kh,
            CornerRadii::uniform(6.0 * scale),
            border_w,
            col,
            &config.style,
            config.fill_opacity,
            overall_op,
            glow,
        );

        let font_sz = ((if k.label.len() > 3 { 11.0 } else { 12.5 }) * scale).round() as i32;
        let weight = if glow > 0.5 { FW_BOLD } else { FW_SEMIBOLD };
        surf.draw_text_pre_mul(
            &k.label,
            kx.round() as i32,
            ky.round() as i32,
            kw.round() as i32,
            kh.round() as i32,
            font_sz,
            weight,
            Rgb::new(255, 255, 255),
            0.96 * overall_op,
            true,
        );
    }

    // 2. Fare Bölümünü Çiz (etkinse)
    if config.show_mouse {
        let mx = pad + 274.0 * scale;
        let my = pad + 0.0 * scale;
        let mw = 84.0 * scale;
        let mh = 171.0 * scale;

        let body_t = (274.0 + 42.0) / OVERLAY_WIDTH;
        let body_col = OverlayConfig::interpolate_color(start_col, end_col, body_t);

        // Fare Dış Gövdesi
        draw_styled_box(
            surf,
            mx,
            my,
            mw,
            mh,
            CornerRadii::new(26.0 * scale, 26.0 * scale, 30.0 * scale, 30.0 * scale),
            (1.4 * scale).max(1.0),
            body_col,
            &config.style,
            (config.fill_opacity * 0.65).clamp(0.04, 1.0),
            overall_op,
            0.0,
        );

        // İç Avuç İçi Kontur Yay Çizgisi
        draw_palm_arc(surf, mx, my, scale, overall_op);

        // Fare Tuşları (Sol Tık, Sağ Tık, Tekerlek, Side2, Side1)
        for m in &state.mouse_parts {
            let bx = pad + m.x * scale;
            let by = pad + m.y * scale;
            let bw = m.width * scale;
            let bh = m.height * scale;

            let t = (m.x + m.width * 0.5) / OVERLAY_WIDTH;
            let col = OverlayConfig::interpolate_color(start_col, end_col, t);
            let glow = if preview_pressed && (m.button == MouseButton::Left || m.button == MouseButton::Right) {
                1.0
            } else {
                m.glow
            };

            let scaled_corners = CornerRadii::new(
                m.corners.tl * scale,
                m.corners.tr * scale,
                m.corners.br * scale,
                m.corners.bl * scale,
            );

            draw_styled_box(
                surf,
                bx,
                by,
                bw,
                bh,
                scaled_corners,
                border_w,
                col,
                &config.style,
                config.fill_opacity,
                overall_op,
                glow,
            );

            // Kaydırma tekerleği yatay tırtık çizgileri
            if m.button == MouseButton::Middle {
                for i in 0..4 {
                    let base_notch_y = 6.0 + (i as f64 * 6.5 + state.wheel_offset).rem_euclid(26.0);
                    let ny = (by + base_notch_y * scale).round() as i32;
                    let nx0 = (bx + 3.5 * scale).round() as i32;
                    let nx1 = (bx + bw - 3.5 * scale).round() as i32;
                    for px in nx0..=nx1 {
                        surf.blend_pixel(px, ny, 255, 255, 255, 0.58 * overall_op);
                    }
                }
            }

            // Sol ve Sağ Tık üzerinde CPS Etiketleri
            if config.show_cps && (m.button == MouseButton::Left || m.button == MouseButton::Right) {
                let cps_val = if m.button == MouseButton::Left {
                    state.current_left_cps
                } else {
                    state.current_right_cps
                };
                let cps_text = format!("{} CPS", cps_val);
                let font_sz = (10.5 * scale).round() as i32;
                surf.draw_text_pre_mul(
                    &cps_text,
                    bx.round() as i32,
                    by.round() as i32,
                    bw.round() as i32,
                    bh.round() as i32,
                    font_sz,
                    FW_BOLD,
                    Rgb::new(255, 255, 255),
                    0.95 * overall_op,
                    true,
                );
            }
        }

        // Orta DPI / Profil Düğmesi
        let dpi_w = 10.0 * scale;
        let dpi_h = 14.0 * scale;
        let dpi_x = mx + (mw - dpi_w) * 0.5;
        let dpi_y = my + 56.0 * scale;
        draw_styled_box(
            surf,
            dpi_x,
            dpi_y,
            dpi_w,
            dpi_h,
            CornerRadii::uniform(4.0 * scale),
            (1.1 * scale).max(1.0),
            body_col,
            &config.style,
            (config.fill_opacity * 0.9).clamp(0.05, 1.0),
            overall_op,
            0.0,
        );
    }
}
