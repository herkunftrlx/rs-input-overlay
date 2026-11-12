use crate::config::{OverlayConfig, Rgb};
use crate::layout::{CornerRadii, OverlayState};
use crate::render::{draw_styled_box, render_overlay_hud, RenderSurface};
use crate::win32::*;

pub const SETTINGS_W: i32 = 880;
pub const SETTINGS_H: i32 = 650;

#[derive(Clone, Debug)]
pub enum UiAction {
    SwitchTab(usize),
    SetStyle(&'static str),
    SetPreset(&'static str, &'static str, &'static str),
    SwapColors,
    TogglePreviewPressed,
    ToggleLayoutMode,
    ToggleShowMouse,
    ToggleShowCps,
    ToggleOnlySelectedApps,
    ToggleClickThrough,
    ToggleStartMinimized,
    ToggleAnchorBottom,
    ToggleMoveMode,
    SliderFillOpacity(f64),
    SliderScale(f64),
    SliderOverallOpacity(f64),
    ResetDefaults,
    ExitApp,
}

#[derive(Clone, Debug)]
pub struct HitRegion {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub is_slider: bool,
    pub action: UiAction,
}

pub struct SettingsGui {
    pub active_tab: usize,
    pub preview_pressed: bool,
    pub surface: RenderSurface,
    pub preview_surface: RenderSurface,
    pub preview_state: OverlayState,
    pub hit_regions: Vec<HitRegion>,
    pub dragging_slider: Option<usize>,
}

impl SettingsGui {
    pub fn new(is_iso: bool) -> Self {
        Self {
            active_tab: 0,
            preview_pressed: false,
            surface: RenderSurface::new(SETTINGS_W, SETTINGS_H),
            preview_surface: RenderSurface::new(400, 200),
            preview_state: OverlayState::new(is_iso),
            hit_regions: Vec::with_capacity(32),
            dragging_slider: None,
        }
    }

    pub fn render(&mut self, config: &OverlayConfig, move_mode: bool, peak_cps: usize) {
        self.hit_regions.clear();

        // Dark background (#121822)
        let bg_main = (255u32 << 24) | (18u32 << 16) | (24u32 << 8) | 34u32;
        self.surface.clear(bg_main);

        // Left Sidebar (#0E131B, width = 200)
        for y in 0..SETTINGS_H {
            for x in 0..200 {
                let idx = (y * SETTINGS_W + x) as usize;
                unsafe {
                    *self.surface.pixels.add(idx) = (255u32 << 24) | (14u32 << 16) | (19u32 << 8) | 27u32;
                }
            }
            // Divider line at x = 200
            let div_idx = (y * SETTINGS_W + 200) as usize;
            unsafe {
                *self.surface.pixels.add(div_idx) = (255u32 << 24) | (30u32 << 16) | (41u32 << 8) | 59u32;
            }
        }

        // Logo Box
        draw_styled_box(
            &mut self.surface,
            20.0,
            22.0,
            32.0,
            32.0,
            CornerRadii::uniform(7.0),
            1.5,
            Rgb::new(56, 189, 248),
            "Neon",
            0.65,
            1.0,
            0.3,
        );
        self.surface.draw_text_pre_mul(
            "IO",
            20,
            22,
            32,
            32,
            14,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            true,
        );
        self.surface.draw_text_pre_mul(
            "Input Overlay",
            62,
            20,
            130,
            22,
            17,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            false,
        );
        self.surface.draw_text_pre_mul(
            "Pure Rust 144Hz 🦀",
            62,
            40,
            130,
            16,
            11,
            FW_SEMIBOLD,
            Rgb::new(56, 189, 248),
            0.9,
            false,
        );

        // Sidebar Navigation Items
        self.surface.draw_text_pre_mul(
            "PREFERENCES",
            22,
            78,
            140,
            16,
            11,
            FW_BOLD,
            Rgb::new(100, 116, 139),
            0.9,
            false,
        );

        let tabs = ["Overlay & Theme", "Layout & CPS", "Games & Filter", "General & Hotkeys"];
        for (i, label) in tabs.iter().enumerate() {
            let ny = 102 + (i as i32) * 42;
            let active = self.active_tab == i;
            if active {
                draw_styled_box(
                    &mut self.surface,
                    14.0,
                    ny as f64,
                    172.0,
                    36.0,
                    CornerRadii::uniform(7.0),
                    1.2,
                    Rgb::new(56, 189, 248),
                    "Gradient",
                    0.25,
                    1.0,
                    0.0,
                );
            }
            self.surface.draw_text_pre_mul(
                label,
                28,
                ny,
                150,
                36,
                14,
                if active { FW_BOLD } else { FW_MEDIUM },
                if active {
                    Rgb::new(255, 255, 255)
                } else {
                    Rgb::new(148, 163, 184)
                },
                1.0,
                false,
            );
            self.hit_regions.push(HitRegion {
                x: 14,
                y: ny,
                w: 172,
                h: 36,
                is_slider: false,
                action: UiAction::SwitchTab(i),
            });
        }

        // Move Overlay Quick Button in Sidebar
        let move_y = SETTINGS_H - 108;
        let move_col = if move_mode {
            Rgb::new(78, 237, 154)
        } else {
            Rgb::new(56, 189, 248)
        };
        draw_styled_box(
            &mut self.surface,
            16.0,
            move_y as f64,
            168.0,
            36.0,
            CornerRadii::uniform(7.0),
            1.4,
            move_col,
            if move_mode { "Neon" } else { "Outline" },
            0.35,
            1.0,
            if move_mode { 0.7 } else { 0.0 },
        );
        self.surface.draw_text_pre_mul(
            if move_mode {
                "Lock Overlay Position"
            } else {
                "Move Overlay (Drag)"
            },
            16,
            move_y,
            168,
            36,
            13,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            true,
        );
        self.hit_regions.push(HitRegion {
            x: 16,
            y: move_y,
            w: 168,
            h: 36,
            is_slider: false,
            action: UiAction::ToggleMoveMode,
        });

        // Exit Button in Sidebar
        let exit_y = SETTINGS_H - 60;
        draw_styled_box(
            &mut self.surface,
            16.0,
            exit_y as f64,
            168.0,
            36.0,
            CornerRadii::uniform(7.0),
            1.2,
            Rgb::new(244, 114, 182),
            "Outline",
            0.15,
            1.0,
            0.0,
        );
        self.surface.draw_text_pre_mul(
            "Exit Input Overlay",
            16,
            exit_y,
            168,
            36,
            13,
            FW_SEMIBOLD,
            Rgb::new(244, 114, 182),
            1.0,
            true,
        );
        self.hit_regions.push(HitRegion {
            x: 16,
            y: exit_y,
            w: 168,
            h: 36,
            is_slider: false,
            action: UiAction::ExitApp,
        });

        // Main Content Area (Right of x=200)
        match self.active_tab {
            0 => self.render_tab_overlay(config),
            1 => self.render_tab_layout(config, move_mode),
            2 => self.render_tab_apps(config),
            _ => self.render_tab_general(config, peak_cps),
        }
    }

    fn render_tab_overlay(&mut self, config: &OverlayConfig) {
        let cx = 232;
        self.surface.draw_text_pre_mul(
            "Overlay Appearance",
            cx,
            22,
            400,
            32,
            24,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            false,
        );
        self.surface.draw_text_pre_mul(
            "Sub-pixel SDF anti-aliased rendering with zero input latency.",
            cx,
            54,
            520,
            20,
            13,
            FW_NORMAL,
            Rgb::new(148, 163, 184),
            1.0,
            false,
        );

        // Style Pills Row
        let styles: [&'static str; 6] = ["Gradient", "Neon", "Outline", "Glass", "Circuit", "Pearl"];
        for (i, &st) in styles.iter().enumerate() {
            let px = cx + (i as i32) * 102;
            let py = 86;
            let active = config.style.eq_ignore_ascii_case(st);
            let pill_col = if active {
                Rgb::new(244, 114, 182)
            } else {
                Rgb::new(71, 85, 105)
            };
            draw_styled_box(
                &mut self.surface,
                px as f64,
                py as f64,
                94.0,
                32.0,
                CornerRadii::uniform(6.0),
                if active { 1.6 } else { 1.0 },
                pill_col,
                if active { "Neon" } else { "Outline" },
                if active { 0.35 } else { 0.1 },
                1.0,
                if active { 0.3 } else { 0.0 },
            );
            self.surface.draw_text_pre_mul(
                st,
                px,
                py,
                94,
                32,
                13,
                if active { FW_BOLD } else { FW_MEDIUM },
                Rgb::new(255, 255, 255),
                1.0,
                true,
            );
            self.hit_regions.push(HitRegion {
                x: px,
                y: py,
                w: 94,
                h: 32,
                is_slider: false,
                action: UiAction::SetStyle(st),
            });
        }

        // Live Preview Card Box
        let prev_x = cx;
        let prev_y = 130;
        let prev_w = 616;
        let prev_h = 215;
        draw_styled_box(
            &mut self.surface,
            prev_x as f64,
            prev_y as f64,
            prev_w as f64,
            prev_h as f64,
            CornerRadii::uniform(10.0),
            1.2,
            Rgb::new(30, 41, 59),
            "Gradient",
            0.85,
            1.0,
            0.0,
        );

        // Render mini preview of the overlay inside the box
        let mut preview_cfg = config.clone();
        preview_cfg.scale = 1.0;
        preview_cfg.overall_opacity = 1.0;
        let is_iso = preview_cfg.layout_mode.eq_ignore_ascii_case("ISO");
        self.preview_state.rebuild_layout(is_iso);
        self.preview_surface.resize_if_needed(390, 198);
        render_overlay_hud(
            &mut self.preview_surface,
            &preview_cfg,
            &self.preview_state,
            self.preview_pressed,
            false,
        );

        // Blit preview_surface centered into self.surface
        let dst_x0 = prev_x + (prev_w - self.preview_surface.width) / 2;
        let dst_y0 = prev_y + (prev_h - self.preview_surface.height) / 2;
        for ry in 0..self.preview_surface.height {
            for rx in 0..self.preview_surface.width {
                let px = unsafe { *self.preview_surface.pixels.add((ry * self.preview_surface.width + rx) as usize) };
                let a = (px >> 24) & 0xFF;
                if a > 0 {
                    let r = ((px >> 16) & 0xFF) as u8;
                    let g = ((px >> 8) & 0xFF) as u8;
                    let b = (px & 0xFF) as u8;
                    // Since px is already premultiplied, un-premultiply for blend_pixel or blend directly
                    let ur = ((r as u32 * 255) / a.max(1)).min(255) as u8;
                    let ug = ((g as u32 * 255) / a.max(1)).min(255) as u8;
                    let ub = ((b as u32 * 255) / a.max(1)).min(255) as u8;
                    self.surface
                        .blend_pixel(dst_x0 + rx, dst_y0 + ry, ur, ug, ub, a as f64 / 255.0);
                }
            }
        }

        // Preview Toolbar Buttons (Idle/Pressed toggle, ANSI/ISO toggle, Mouse toggle)
        let bar_y = 354;
        self.draw_button(
            cx,
            bar_y,
            135,
            30,
            if self.preview_pressed {
                "State: Pressed 🔥"
            } else {
                "State: Idle"
            },
            self.preview_pressed,
            UiAction::TogglePreviewPressed,
        );
        self.draw_button(
            cx + 145,
            bar_y,
            125,
            30,
            &format!("Layout: {}", config.layout_mode),
            is_iso,
            UiAction::ToggleLayoutMode,
        );
        self.draw_button(
            cx + 280,
            bar_y,
            165,
            30,
            if config.show_mouse {
                "Mode: Keyboard + Mouse"
            } else {
                "Mode: Keyboard Only"
            },
            config.show_mouse,
            UiAction::ToggleShowMouse,
        );
        self.draw_button(
            cx + 455,
            bar_y,
            161,
            30,
            "Swap Colors ⇄",
            false,
            UiAction::SwapColors,
        );

        // Color Presets Section
        self.surface.draw_text_pre_mul(
            "Color Presets",
            cx,
            398,
            250,
            24,
            16,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            false,
        );

        let presets: [(&'static str, &'static str, &'static str); 6] = [
            ("Sunset", "#FFB25B", "#C079F2"),
            ("Aurora", "#4EED9A", "#9B51E0"),
            ("Ocean", "#40C9FF", "#4B72FA"),
            ("Rose", "#FFB88C", "#EA5455"),
            ("Sakura 🌸", "#FF9A9E", "#FECFEF"),
            ("Cyber", "#00F2FE", "#4FACFE"),
        ];

        for (i, &(name, c1_hex, c2_hex)) in presets.iter().enumerate() {
            let col_idx = (i % 3) as i32;
            let row_idx = (i / 3) as i32;
            let px = cx + col_idx * 208;
            let py = 428 + row_idx * 52;
            let active = config.start_color.eq_ignore_ascii_case(c1_hex)
                && config.end_color.eq_ignore_ascii_case(c2_hex);

            let c1 = OverlayConfig::parse_hex_color(c1_hex, Rgb::new(255, 178, 91));
            let c2 = OverlayConfig::parse_hex_color(c2_hex, Rgb::new(192, 121, 242));
            let mid = OverlayConfig::interpolate_color(c1, c2, 0.5);

            draw_styled_box(
                &mut self.surface,
                px as f64,
                py as f64,
                198.0,
                42.0,
                CornerRadii::uniform(7.0),
                if active { 1.8 } else { 1.0 },
                mid,
                if active { "Neon" } else { "Gradient" },
                if active { 0.45 } else { 0.22 },
                1.0,
                if active { 0.35 } else { 0.0 },
            );
            self.surface.draw_text_pre_mul(
                name,
                px + 12,
                py + 4,
                174,
                22,
                13,
                FW_BOLD,
                Rgb::new(255, 255, 255),
                1.0,
                false,
            );
            self.surface.draw_text_pre_mul(
                &format!("{} → {}", c1_hex, c2_hex),
                px + 12,
                py + 22,
                174,
                16,
                10,
                FW_NORMAL,
                Rgb::new(220, 230, 242),
                0.85,
                false,
            );

            self.hit_regions.push(HitRegion {
                x: px,
                y: py,
                w: 198,
                h: 42,
                is_slider: false,
                action: UiAction::SetPreset(name, c1_hex, c2_hex),
            });
        }

        // Fill Opacity Slider
        self.draw_slider(
            cx,
            546,
            616,
            "Fill Opacity",
            &format!("{:.0}%", config.fill_opacity * 100.0),
            (config.fill_opacity - 0.04) / 0.96,
            UiAction::SliderFillOpacity(config.fill_opacity),
        );
    }

    fn render_tab_layout(&mut self, config: &OverlayConfig, move_mode: bool) {
        let cx = 232;
        self.surface.draw_text_pre_mul(
            "Layout, Scale & CPS Counter",
            cx,
            22,
            480,
            32,
            24,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            false,
        );

        self.draw_checkbox(
            cx,
            78,
            "Show Live CPS Counter on Mouse Buttons (LMB & RMB)",
            config.show_cps,
            UiAction::ToggleShowCps,
        );
        self.draw_checkbox(
            cx,
            122,
            "Show Ergonomic Gaming Mouse Silhouette Beside Keyboard",
            config.show_mouse,
            UiAction::ToggleShowMouse,
        );
        self.draw_checkbox(
            cx,
            166,
            "Keyboard Layout: ISO (Includes '\\' key next to Left Shift)",
            config.layout_mode.eq_ignore_ascii_case("ISO"),
            UiAction::ToggleLayoutMode,
        );
        self.draw_checkbox(
            cx,
            210,
            "Anchor Overlay Relative to Bottom of Screen",
            config.anchor_bottom,
            UiAction::ToggleAnchorBottom,
        );

        // Scale Slider (40% to 200%)
        let scale_norm = ((config.scale - 0.40) / 1.60).clamp(0.0, 1.0);
        self.draw_slider(
            cx,
            275,
            616,
            "Overlay Scale (40% - 200%)",
            &format!("{:.0}%", config.scale * 100.0),
            scale_norm,
            UiAction::SliderScale(config.scale),
        );

        // Overall Opacity Slider (10% to 100%)
        let op_norm = ((config.overall_opacity - 0.10) / 0.90).clamp(0.0, 1.0);
        self.draw_slider(
            cx,
            355,
            616,
            "Master HUD Opacity (10% - 100%)",
            &format!("{:.0}%", config.overall_opacity * 100.0),
            op_norm,
            UiAction::SliderOverallOpacity(config.overall_opacity),
        );

        // Move Mode Card
        self.draw_button(
            cx,
            445,
            300,
            42,
            if move_mode {
                "✓ Drag Mode Active — Click to Lock"
            } else {
                "Unlock & Drag Overlay Position"
            },
            move_mode,
            UiAction::ToggleMoveMode,
        );
    }

    fn render_tab_apps(&mut self, config: &OverlayConfig) {
        let cx = 232;
        self.surface.draw_text_pre_mul(
            "Games & Application Filter",
            cx,
            22,
            480,
            32,
            24,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            false,
        );

        self.draw_checkbox(
            cx,
            78,
            "Only display HUD when a listed game/application is in the foreground",
            config.only_selected_apps,
            UiAction::ToggleOnlySelectedApps,
        );

        self.surface.draw_text_pre_mul(
            "Configured Executables (Matched by filename or full path):",
            cx,
            132,
            520,
            22,
            14,
            FW_SEMIBOLD,
            Rgb::new(56, 189, 248),
            1.0,
            false,
        );

        draw_styled_box(
            &mut self.surface,
            cx as f64,
            162.0,
            616.0,
            240.0,
            CornerRadii::uniform(8.0),
            1.2,
            Rgb::new(45, 58, 77),
            "Outline",
            0.2,
            1.0,
            0.0,
        );

        for (i, app) in config.applications.iter().take(7).enumerate() {
            let ay = 174 + (i as i32) * 30;
            self.surface.draw_text_pre_mul(
                &format!("•  {}", app),
                cx + 14,
                ay,
                590,
                24,
                12,
                FW_NORMAL,
                Rgb::new(226, 232, 240),
                0.95,
                false,
            );
        }
    }

    fn render_tab_general(&mut self, config: &OverlayConfig, peak_cps: usize) {
        let cx = 232;
        self.surface.draw_text_pre_mul(
            "General & Engine Telemetry",
            cx,
            22,
            480,
            32,
            24,
            FW_BOLD,
            Rgb::new(255, 255, 255),
            1.0,
            false,
        );

        self.surface.draw_text_pre_mul(
            "Global Toggle Hotkey:  Ctrl + Alt + F10  (Instant Hide / Show HUD)",
            cx,
            74,
            550,
            24,
            14,
            FW_BOLD,
            Rgb::new(78, 237, 154),
            1.0,
            false,
        );

        self.draw_checkbox(
            cx,
            118,
            "Click-Through HUD (Passes all mouse clicks directly into games)",
            config.click_through,
            UiAction::ToggleClickThrough,
        );
        self.draw_checkbox(
            cx,
            162,
            "Start Minimized in Windows System Tray",
            config.start_minimized,
            UiAction::ToggleStartMinimized,
        );

        self.surface.draw_text_pre_mul(
            &format!("Session Peak Click Speed:  {} CPS  |  Engine: Win32 RawInput + SDF 144Hz", peak_cps),
            cx,
            225,
            600,
            24,
            13,
            FW_SEMIBOLD,
            Rgb::new(192, 121, 242),
            1.0,
            false,
        );

        self.draw_button(
            cx,
            280,
            220,
            38,
            "Reset All Settings to Default",
            false,
            UiAction::ResetDefaults,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_button(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str, active: bool, action: UiAction) {
        let col = if active {
            Rgb::new(56, 189, 248)
        } else {
            Rgb::new(71, 85, 105)
        };
        draw_styled_box(
            &mut self.surface,
            x as f64,
            y as f64,
            w as f64,
            h as f64,
            CornerRadii::uniform(6.0),
            1.2,
            col,
            if active { "Neon" } else { "Outline" },
            if active { 0.3 } else { 0.12 },
            1.0,
            0.0,
        );
        self.surface.draw_text_pre_mul(
            label,
            x,
            y,
            w,
            h,
            12,
            FW_SEMIBOLD,
            Rgb::new(255, 255, 255),
            1.0,
            true,
        );
        self.hit_regions.push(HitRegion {
            x,
            y,
            w,
            h,
            is_slider: false,
            action,
        });
    }

    fn draw_checkbox(&mut self, x: i32, y: i32, label: &str, checked: bool, action: UiAction) {
        let col = if checked {
            Rgb::new(78, 237, 154)
        } else {
            Rgb::new(100, 116, 139)
        };
        draw_styled_box(
            &mut self.surface,
            x as f64,
            y as f64,
            24.0,
            24.0,
            CornerRadii::uniform(5.0),
            1.4,
            col,
            if checked { "Gradient" } else { "Outline" },
            if checked { 0.75 } else { 0.1 },
            1.0,
            0.0,
        );
        if checked {
            self.surface.draw_text_pre_mul(
                "✓",
                x,
                y,
                24,
                24,
                14,
                FW_BOLD,
                Rgb::new(255, 255, 255),
                1.0,
                true,
            );
        }
        self.surface.draw_text_pre_mul(
            label,
            x + 34,
            y,
            560,
            24,
            13,
            FW_MEDIUM,
            Rgb::new(241, 245, 249),
            1.0,
            false,
        );
        self.hit_regions.push(HitRegion {
            x,
            y,
            w: 580,
            h: 26,
            is_slider: false,
            action,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_slider(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        label: &str,
        val_str: &str,
        norm: f64,
        action: UiAction,
    ) {
        let norm = norm.clamp(0.0, 1.0);
        self.surface.draw_text_pre_mul(
            label,
            x,
            y,
            300,
            20,
            13,
            FW_SEMIBOLD,
            Rgb::new(255, 255, 255),
            1.0,
            false,
        );
        self.surface.draw_text_pre_mul(
            val_str,
            x + w - 70,
            y,
            70,
            20,
            13,
            FW_BOLD,
            Rgb::new(56, 189, 248),
            1.0,
            false,
        );

        let track_y = y + 28;
        draw_styled_box(
            &mut self.surface,
            x as f64,
            track_y as f64,
            w as f64,
            10.0,
            CornerRadii::uniform(5.0),
            1.0,
            Rgb::new(51, 65, 85),
            "Gradient",
            0.6,
            1.0,
            0.0,
        );

        let fill_w = (w as f64 * norm).max(10.0);
        draw_styled_box(
            &mut self.surface,
            x as f64,
            track_y as f64,
            fill_w,
            10.0,
            CornerRadii::uniform(5.0),
            1.0,
            Rgb::new(56, 189, 248),
            "Neon",
            0.85,
            1.0,
            0.3,
        );

        self.hit_regions.push(HitRegion {
            x,
            y: track_y - 8,
            w,
            h: 26,
            is_slider: true,
            action,
        });
    }
}
