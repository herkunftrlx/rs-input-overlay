#![cfg_attr(not(test), windows_subsystem = "windows")]

pub mod config;
pub mod layout;
pub mod render;
pub mod settings_ui;
pub mod win32;

use config::OverlayConfig;
use layout::{MouseButton, OverlayState, OVERLAY_HEIGHT, OVERLAY_WIDTH};
use render::{render_overlay_hud, RenderSurface};
use settings_ui::{SettingsGui, UiAction, SETTINGS_H, SETTINGS_W};
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use win32::*;

const HOTKEY_ID: i32 = 9001;

const MENU_SETTINGS: usize = 1001;
const MENU_TOGGLE: usize = 1002;
const MENU_MOVE: usize = 1003;
const MENU_PRESET_SUNSET: usize = 1010;
const MENU_PRESET_AURORA: usize = 1011;
const MENU_PRESET_OCEAN: usize = 1012;
const MENU_PRESET_ROSE: usize = 1013;
const MENU_PRESET_SAKURA: usize = 1014;
const MENU_EXIT: usize = 1099;

pub struct AppRuntime {
    pub config: OverlayConfig,
    pub state: OverlayState,
    pub hud_surface: RenderSurface,
    pub settings_gui: SettingsGui,
    pub hwnd_overlay: HWND,
    pub hwnd_settings: HWND,
    pub h_icon: HICON,
    pub user_visible: bool,
    pub app_filter_visible: bool,
    pub move_mode: bool,
    pub dragging_overlay: bool,
    pub drag_offset: POINT,
    pub hud_dirty: bool,
    pub settings_dirty: bool,
    pub running: bool,
    pub hotkey_combo_held: bool,
}

thread_local! {
    static APP: RefCell<Option<AppRuntime>> = const { RefCell::new(None) };
}

impl AppRuntime {
    pub fn overlay_pixel_size(&self) -> (i32, i32) {
        let scale = self.config.scale.clamp(0.4, 2.5);
        let pad = (12.0 * scale).ceil() * 2.0;
        let w = (OVERLAY_WIDTH * scale + pad).ceil() as i32;
        let h = (OVERLAY_HEIGHT * scale + pad).ceil() as i32;
        (w, h)
    }

    pub fn compute_overlay_pos(&self) -> (i32, i32) {
        unsafe {
            let screen_w = GetSystemMetrics(SM_CXSCREEN) as f64;
            let screen_h = GetSystemMetrics(SM_CYSCREEN) as f64;
            let (w, h) = self.overlay_pixel_size();

            let x = if self.config.anchor_right {
                (screen_w - w as f64 - self.config.window_x).max(0.0)
            } else {
                self.config.window_x.max(0.0)
            };

            let y = if self.config.anchor_bottom {
                (screen_h - h as f64 - self.config.window_y).max(0.0)
            } else {
                self.config.window_y.max(0.0)
            };

            (x.round() as i32, y.round() as i32)
        }
    }

    pub fn apply_click_through(&self) {
        if self.hwnd_overlay.is_null() {
            return;
        }
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd_overlay, GWL_EXSTYLE) as u32;
            let new_ex = if self.config.click_through && !self.move_mode {
                ex | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE
            } else {
                (ex & !WS_EX_TRANSPARENT) | WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW
            };
            SetWindowLongPtrW(self.hwnd_overlay, GWL_EXSTYLE, new_ex as isize);
        }
    }

    pub fn update_overlay_window(&mut self) {
        if self.hwnd_overlay.is_null() {
            return;
        }
        let should_show = self.user_visible && self.app_filter_visible;
        unsafe {
            if !should_show {
                if IsWindowVisible(self.hwnd_overlay) != 0 {
                    ShowWindow(self.hwnd_overlay, SW_HIDE);
                }
                return;
            }
            if IsWindowVisible(self.hwnd_overlay) == 0 {
                ShowWindow(self.hwnd_overlay, SW_SHOWNOACTIVATE);
            }

            let (w, h) = self.overlay_pixel_size();
            self.hud_surface.resize_if_needed(w, h);
            render_overlay_hud(
                &mut self.hud_surface,
                &self.config,
                &self.state,
                false,
                self.move_mode,
            );

            let (pos_x, pos_y) = self.compute_overlay_pos();
            let pt_dst = POINT { x: pos_x, y: pos_y };
            let size = SIZE { cx: w, cy: h };
            let pt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA,
            };

            let screen_dc = GetDC(null_mut());
            UpdateLayeredWindow(
                self.hwnd_overlay,
                screen_dc,
                &pt_dst,
                &size,
                self.hud_surface.hdc,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );
            ReleaseDC(null_mut(), screen_dc);
        }
        self.hud_dirty = false;
    }

    pub fn repaint_settings(&mut self) {
        if self.hwnd_settings.is_null() {
            return;
        }
        unsafe {
            if IsWindowVisible(self.hwnd_settings) != 0 {
                self.settings_gui
                    .render(&self.config, self.move_mode, self.state.peak_cps);
                InvalidateRect(self.hwnd_settings, null(), 0);
            }
        }
        self.settings_dirty = false;
    }

    pub fn handle_ui_action(&mut self, action: UiAction) {
        match action {
            UiAction::SwitchTab(t) => {
                self.settings_gui.active_tab = t;
            }
            UiAction::SetStyle(st) => {
                self.config.style = st.to_string();
                self.config.save();
            }
            UiAction::SetPreset(name, c1, c2) => {
                self.config.preset = name.to_string();
                self.config.start_color = c1.to_string();
                self.config.end_color = c2.to_string();
                self.config.save();
            }
            UiAction::SwapColors => {
                std::mem::swap(&mut self.config.start_color, &mut self.config.end_color);
                self.config.save();
            }
            UiAction::TogglePreviewPressed => {
                self.settings_gui.preview_pressed = !self.settings_gui.preview_pressed;
            }
            UiAction::ToggleLayoutMode => {
                if self.config.layout_mode.eq_ignore_ascii_case("ISO") {
                    self.config.layout_mode = "ANSI".to_string();
                    self.state.rebuild_layout(false);
                } else {
                    self.config.layout_mode = "ISO".to_string();
                    self.state.rebuild_layout(true);
                }
                self.config.save();
            }
            UiAction::ToggleShowMouse => {
                self.config.show_mouse = !self.config.show_mouse;
                self.config.save();
            }
            UiAction::ToggleShowCps => {
                self.config.show_cps = !self.config.show_cps;
                self.config.save();
            }
            UiAction::ToggleOnlySelectedApps => {
                self.config.only_selected_apps = !self.config.only_selected_apps;
                self.config.save();
            }
            UiAction::ToggleClickThrough => {
                self.config.click_through = !self.config.click_through;
                self.apply_click_through();
                self.config.save();
            }
            UiAction::ToggleStartMinimized => {
                self.config.start_minimized = !self.config.start_minimized;
                self.config.save();
            }
            UiAction::ToggleAnchorBottom => {
                self.config.anchor_bottom = !self.config.anchor_bottom;
                self.config.save();
            }
            UiAction::ToggleMoveMode => {
                self.move_mode = !self.move_mode;
                self.apply_click_through();
            }
            UiAction::SliderFillOpacity(v) => {
                self.config.fill_opacity = v.clamp(0.04, 1.0);
                self.config.save();
            }
            UiAction::SliderScale(v) => {
                self.config.scale = v.clamp(0.40, 2.00);
                self.config.save();
            }
            UiAction::SliderOverallOpacity(v) => {
                self.config.overall_opacity = v.clamp(0.10, 1.00);
                self.config.save();
            }
            UiAction::ResetDefaults => {
                self.config = OverlayConfig::default();
                self.state.rebuild_layout(false);
                self.apply_click_through();
                self.config.save();
            }
            UiAction::ExitApp => {
                self.running = false;
                unsafe { PostQuitMessage(0) };
            }
        }
        self.hud_dirty = true;
        self.settings_dirty = true;
    }
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_INPUT => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        process_raw_input(app, lparam as HRAWINPUT);
                    }
                }
            });
            0
        }
        WM_HOTKEY => {
            if wparam as i32 == HOTKEY_ID {
                APP.with(|cell| {
                    if let Ok(mut opt) = cell.try_borrow_mut() {
                        if let Some(app) = opt.as_mut() {
                            app.user_visible = !app.user_visible;
                            app.hud_dirty = true;
                        }
                    }
                });
            }
            0
        }
        WM_LBUTTONDOWN => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        if app.move_mode {
                            let mut pt = POINT::default();
                            unsafe {
                                GetCursorPos(&mut pt);
                                SetCapture(hwnd);
                            }
                            let (ox, oy) = app.compute_overlay_pos();
                            app.dragging_overlay = true;
                            app.drag_offset = POINT {
                                x: pt.x - ox,
                                y: pt.y - oy,
                            };
                        }
                    }
                }
            });
            0
        }
        WM_MOUSEMOVE => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        if app.dragging_overlay && app.move_mode {
                            let mut pt = POINT::default();
                            unsafe { GetCursorPos(&mut pt) };
                            let new_x = (pt.x - app.drag_offset.x).max(0) as f64;
                            let new_y = (pt.y - app.drag_offset.y).max(0) as f64;
                            let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) } as f64;
                            let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) } as f64;
                            let (w, h) = app.overlay_pixel_size();

                            app.config.window_x = if app.config.anchor_right {
                                (screen_w - new_x - w as f64).max(0.0)
                            } else {
                                new_x
                            };
                            app.config.window_y = if app.config.anchor_bottom {
                                (screen_h - new_y - h as f64).max(0.0)
                            } else {
                                new_y
                            };
                            app.hud_dirty = true;
                        }
                    }
                }
            });
            0
        }
        WM_LBUTTONUP => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        if app.dragging_overlay {
                            app.dragging_overlay = false;
                            unsafe { ReleaseCapture() };
                            app.config.save();
                        }
                    }
                }
            });
            0
        }
        WM_RBUTTONUP => {
            // Right click in move mode locks the overlay back to click-through!
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        if app.move_mode {
                            app.move_mode = false;
                            app.dragging_overlay = false;
                            app.apply_click_through();
                            app.config.save();
                            app.hud_dirty = true;
                            app.settings_dirty = true;
                        }
                    }
                }
            });
            0
        }
        WM_TRAYICON => {
            let event = (lparam as u32) & 0xFFFF;
            if event == WM_LBUTTONDBLCLK || event == WM_LBUTTONUP {
                APP.with(|cell| {
                    if let Ok(mut opt) = cell.try_borrow_mut() {
                        if let Some(app) = opt.as_mut() {
                            unsafe {
                                ShowWindow(app.hwnd_settings, SW_SHOW);
                                ShowWindow(app.hwnd_settings, SW_RESTORE);
                                SetForegroundWindow(app.hwnd_settings);
                            }
                            app.settings_dirty = true;
                        }
                    }
                });
            } else if event == WM_RBUTTONUP {
                show_tray_context_menu(hwnd);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CLOSE => {
            // Hide instead of closing so overlay stays alive in system tray
            unsafe { ShowWindow(hwnd, SW_HIDE) };
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            unsafe {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                APP.with(|cell| {
                    if let Ok(mut opt) = cell.try_borrow_mut() {
                        if let Some(app) = opt.as_mut() {
                            BitBlt(
                                hdc,
                                0,
                                0,
                                SETTINGS_W,
                                SETTINGS_H,
                                app.settings_gui.surface.hdc,
                                0,
                                0,
                                SRCCOPY,
                            );
                        }
                    }
                });
                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let mx = (lparam & 0xFFFF) as i16 as i32;
            let my = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        let mut matched_idx = None;
                        for (idx, r) in app.settings_gui.hit_regions.iter().enumerate() {
                            if mx >= r.x && mx <= r.x + r.w && my >= r.y && my <= r.y + r.h {
                                matched_idx = Some(idx);
                                break;
                            }
                        }
                        if let Some(idx) = matched_idx {
                            let region = app.settings_gui.hit_regions[idx].clone();
                            if region.is_slider {
                                app.settings_gui.dragging_slider = Some(idx);
                                unsafe { SetCapture(hwnd) };
                                update_slider_from_mouse(app, &region, mx);
                            } else {
                                app.handle_ui_action(region.action);
                            }
                        }
                    }
                }
            });
            0
        }
        WM_MOUSEMOVE => {
            let mx = (lparam & 0xFFFF) as i16 as i32;
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        if let Some(idx) = app.settings_gui.dragging_slider {
                            if let Some(region) = app.settings_gui.hit_regions.get(idx).cloned() {
                                update_slider_from_mouse(app, &region, mx);
                            }
                        }
                    }
                }
            });
            0
        }
        WM_LBUTTONUP => {
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        if app.settings_gui.dragging_slider.is_some() {
                            app.settings_gui.dragging_slider = None;
                            unsafe { ReleaseCapture() };
                        }
                    }
                }
            });
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn update_slider_from_mouse(app: &mut AppRuntime, region: &settings_ui::HitRegion, mx: i32) {
    let norm = ((mx - region.x) as f64 / region.w as f64).clamp(0.0, 1.0);
    match region.action {
        UiAction::SliderFillOpacity(_) => {
            app.handle_ui_action(UiAction::SliderFillOpacity(0.04 + norm * 0.96));
        }
        UiAction::SliderScale(_) => {
            app.handle_ui_action(UiAction::SliderScale(0.40 + norm * 1.60));
        }
        UiAction::SliderOverallOpacity(_) => {
            app.handle_ui_action(UiAction::SliderOverallOpacity(0.10 + norm * 0.90));
        }
        _ => {}
    }
}

fn process_raw_input(app: &mut AppRuntime, h_raw: HRAWINPUT) {
    unsafe {
        let mut size: UINT = 0;
        let header_sz = std::mem::size_of::<RAWINPUTHEADER>() as UINT;
        GetRawInputData(h_raw, RID_INPUT, null_mut(), &mut size, header_sz);
        if size == 0 || size > 256 {
            return;
        }
        let mut buf = [0u8; 256];
        if GetRawInputData(
            h_raw,
            RID_INPUT,
            buf.as_mut_ptr() as *mut core::ffi::c_void,
            &mut size,
            header_sz,
        ) == u32::MAX
        {
            return;
        }

        let raw = &*(buf.as_ptr() as *const RAWINPUT);
        let now = Instant::now();

        if raw.header.dwType == RIM_TYPEMOUSE {
            let m = raw.data.mouse;
            let flags = m.usButtonFlags;

            if (flags & RI_MOUSE_LEFT_BUTTON_DOWN) != 0 {
                app.state.record_left_click(now);
                app.state.set_mouse_state(MouseButton::Left, true);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_LEFT_BUTTON_UP) != 0 {
                app.state.set_mouse_state(MouseButton::Left, false);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_RIGHT_BUTTON_DOWN) != 0 {
                app.state.record_right_click(now);
                app.state.set_mouse_state(MouseButton::Right, true);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_RIGHT_BUTTON_UP) != 0 {
                app.state.set_mouse_state(MouseButton::Right, false);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_MIDDLE_BUTTON_DOWN) != 0 {
                app.state.set_mouse_state(MouseButton::Middle, true);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_MIDDLE_BUTTON_UP) != 0 {
                app.state.set_mouse_state(MouseButton::Middle, false);
                app.hud_dirty = true;
            }
            // Side 1 (Back / Button 4) -> Left Click & CPS
            if (flags & RI_MOUSE_BUTTON_4_DOWN) != 0 {
                app.state.record_left_click(now);
                app.state.set_mouse_state(MouseButton::Side1, true);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_BUTTON_4_UP) != 0 {
                app.state.set_mouse_state(MouseButton::Side1, false);
                app.hud_dirty = true;
            }
            // Side 2 (Forward / Button 5) -> Right Click & CPS
            if (flags & RI_MOUSE_BUTTON_5_DOWN) != 0 {
                app.state.record_right_click(now);
                app.state.set_mouse_state(MouseButton::Side2, true);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_BUTTON_5_UP) != 0 {
                app.state.set_mouse_state(MouseButton::Side2, false);
                app.hud_dirty = true;
            }
            if (flags & RI_MOUSE_WHEEL) != 0 {
                let delta = m.usButtonData as i16;
                let wheel_btn = if delta > 0 {
                    MouseButton::WheelUp
                } else {
                    MouseButton::WheelDown
                };
                app.state.set_mouse_state(wheel_btn, true);
                app.state.wheel_pulse_until = Some(now + Duration::from_millis(90));
                app.hud_dirty = true;
            }
        } else if raw.header.dwType == RIM_TYPEKEYBOARD {
            let k = raw.data.keyboard;
            let is_down = (k.Flags & RI_KEY_BREAK) == 0;
            if app.state.set_key_state(k.VKey, is_down) {
                app.hud_dirty = true;
            }
        }
    }
}

fn show_tray_context_menu(hwnd: HWND) {
    unsafe {
        let hmenu = CreatePopupMenu();
        if hmenu.is_null() {
            return;
        }

        AppendMenuW(hmenu, MF_STRING, MENU_SETTINGS, to_wide("Settings...").as_ptr());
        AppendMenuW(
            hmenu,
            MF_STRING,
            MENU_TOGGLE,
            to_wide("Toggle Overlay (Ctrl+Alt+F10)").as_ptr(),
        );
        AppendMenuW(
            hmenu,
            MF_STRING,
            MENU_MOVE,
            to_wide("Move Overlay (Drag Mode)").as_ptr(),
        );
        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
        AppendMenuW(hmenu, MF_STRING, MENU_PRESET_SUNSET, to_wide("Preset: Sunset").as_ptr());
        AppendMenuW(hmenu, MF_STRING, MENU_PRESET_AURORA, to_wide("Preset: Aurora").as_ptr());
        AppendMenuW(hmenu, MF_STRING, MENU_PRESET_OCEAN, to_wide("Preset: Ocean").as_ptr());
        AppendMenuW(hmenu, MF_STRING, MENU_PRESET_ROSE, to_wide("Preset: Rose").as_ptr());
        AppendMenuW(hmenu, MF_STRING, MENU_PRESET_SAKURA, to_wide("Preset: Sakura 🌸").as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
        AppendMenuW(hmenu, MF_STRING, MENU_EXIT, to_wide("Exit Input Overlay").as_ptr());

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            hmenu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_BOTTOMALIGN | TPM_LEFTALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        ) as usize;
        DestroyMenu(hmenu);

        if cmd == 0 {
            return;
        }

        APP.with(|cell| {
            if let Ok(mut opt) = cell.try_borrow_mut() {
                if let Some(app) = opt.as_mut() {
                    match cmd {
                        MENU_SETTINGS => {
                            ShowWindow(app.hwnd_settings, SW_SHOW);
                            ShowWindow(app.hwnd_settings, SW_RESTORE);
                            SetForegroundWindow(app.hwnd_settings);
                            app.settings_dirty = true;
                        }
                        MENU_TOGGLE => {
                            app.user_visible = !app.user_visible;
                            app.hud_dirty = true;
                        }
                        MENU_MOVE => {
                            app.handle_ui_action(UiAction::ToggleMoveMode);
                        }
                        MENU_PRESET_SUNSET => {
                            app.handle_ui_action(UiAction::SetPreset("Sunset", "#FFB25B", "#C079F2"));
                        }
                        MENU_PRESET_AURORA => {
                            app.handle_ui_action(UiAction::SetPreset("Aurora", "#4EED9A", "#9B51E0"));
                        }
                        MENU_PRESET_OCEAN => {
                            app.handle_ui_action(UiAction::SetPreset("Ocean", "#40C9FF", "#4B72FA"));
                        }
                        MENU_PRESET_ROSE => {
                            app.handle_ui_action(UiAction::SetPreset("Rose", "#FFB88C", "#EA5455"));
                        }
                        MENU_PRESET_SAKURA => {
                            app.handle_ui_action(UiAction::SetPreset("Sakura 🌸", "#FF9A9E", "#FECFEF"));
                        }
                        MENU_EXIT => {
                            app.handle_ui_action(UiAction::ExitApp);
                        }
                        _ => {}
                    }
                }
            }
        });
    }
}

fn poll_hardware_watchdog(app: &mut AppRuntime) {
    unsafe {
        // Reconcile physical key states so no key can ever get stuck
        let mut any_changed = false;
        for k in &mut app.state.keys {
            let mut down = false;
            for &vk in &k.vk_codes {
                if (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 {
                    down = true;
                    break;
                }
            }
            if k.is_pressed != down {
                k.is_pressed = down;
                if down {
                    k.glow = 1.0;
                }
                any_changed = true;
            }
        }

        // Reconcile LMB / RMB / Side1 / Side2 watchdog
        let lmb = (GetAsyncKeyState(VK_LBUTTON) as u16 & 0x8000) != 0;
        let rmb = (GetAsyncKeyState(VK_RBUTTON) as u16 & 0x8000) != 0;
        let s1 = (GetAsyncKeyState(VK_XBUTTON1) as u16 & 0x8000) != 0;
        let s2 = (GetAsyncKeyState(VK_XBUTTON2) as u16 & 0x8000) != 0;
        let mbtn = (GetAsyncKeyState(VK_MBUTTON) as u16 & 0x8000) != 0;

        app.state.lmb_phys_down = lmb;
        app.state.rmb_phys_down = rmb;
        app.state.side1_phys_down = s1;
        app.state.side2_phys_down = s2;

        let eff_left = lmb || s1;
        let eff_right = rmb || s2;
        let eff_mid = mbtn || app.state.wheel_pulse_until.is_some();

        for m in &mut app.state.mouse_parts {
            let target = match m.button {
                MouseButton::Left => eff_left,
                MouseButton::Right => eff_right,
                MouseButton::Middle => eff_mid,
                _ => false,
            };
            if m.is_pressed != target {
                m.is_pressed = target;
                if target {
                    m.glow = 1.0;
                }
                any_changed = true;
            }
        }

        // Fallback hotkey detection: Ctrl + Alt + F10
        let ctrl_down = (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_LCONTROL) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RCONTROL) as u16 & 0x8000) != 0;
        let alt_down = (GetAsyncKeyState(VK_MENU) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_LMENU) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_RMENU) as u16 & 0x8000) != 0;
        let f10_down = (GetAsyncKeyState(VK_F10) as u16 & 0x8000) != 0;

        let combo_now = ctrl_down && alt_down && f10_down;
        if combo_now && !app.hotkey_combo_held {
            app.user_visible = !app.user_visible;
            any_changed = true;
        }
        app.hotkey_combo_held = combo_now;

        if any_changed {
            app.hud_dirty = true;
        }
    }
}

fn main() {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);

        let mutex_name = to_wide("Global\\RustInputOverlay_SingleInstance_Deniz");
        let h_mutex = CreateMutexW(null(), 1, mutex_name.as_ptr());
        if !h_mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }

        timeBeginPeriod(1);

        let config = OverlayConfig::load();
        let is_iso = config.layout_mode.eq_ignore_ascii_case("ISO");
        let state = OverlayState::new(is_iso);
        let scale = config.scale.clamp(0.4, 2.5);
        let init_w = (OVERLAY_WIDTH * scale + 24.0 * scale).ceil() as i32;
        let init_h = (OVERLAY_HEIGHT * scale + 24.0 * scale).ceil() as i32;

        let h_instance = GetModuleHandleW(null());
        let h_icon = create_app_icon();

        let overlay_class = to_wide("DenizRustInputOverlayHUD");
        let wc_overlay = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(overlay_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: h_instance,
            hIcon: h_icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: overlay_class.as_ptr(),
            hIconSm: h_icon,
        };
        RegisterClassExW(&wc_overlay);

        let settings_class = to_wide("DenizRustInputOverlaySettings");
        let wc_settings = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0x0008, // CS_DBLCLKS
            lpfnWndProc: Some(settings_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: h_instance,
            hIcon: h_icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: settings_class.as_ptr(),
            hIconSm: h_icon,
        };
        RegisterClassExW(&wc_settings);

        let ex_style = WS_EX_TOPMOST
            | WS_EX_LAYERED
            | WS_EX_TRANSPARENT
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE;

        let hwnd_overlay = CreateWindowExW(
            ex_style,
            overlay_class.as_ptr(),
            to_wide("Input Overlay HUD (Rust)").as_ptr(),
            WS_POPUP | WS_VISIBLE,
            24,
            100,
            init_w,
            init_h,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let win_w = SETTINGS_W + 16;
        let win_h = SETTINGS_H + 39;
        let sx = (screen_w - win_w) / 2;
        let sy = (screen_h - win_h) / 2;

        let hwnd_settings = CreateWindowExW(
            0,
            settings_class.as_ptr(),
            to_wide("Input Overlay — Settings (100% Pure Rust 🦀)").as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            sx,
            sy,
            win_w,
            win_h,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        // Register Raw Input Devices (Mouse & Keyboard with RIDEV_INPUTSINK for 0.00ms game latency)
        let rids = [
            RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x02, // Mouse
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd_overlay,
            },
            RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x06, // Keyboard
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd_overlay,
            },
        ];
        RegisterRawInputDevices(
            rids.as_ptr(),
            rids.len() as u32,
            std::mem::size_of::<RAWINPUTDEVICE>() as u32,
        );

        RegisterHotKey(
            hwnd_overlay,
            HOTKEY_ID,
            config.hotkey_modifiers,
            config.hotkey_vk,
        );

        // System Tray Icon
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd_overlay;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = h_icon;
        let tip = to_wide("Input Overlay (Pure Rust 144Hz + CPS)");
        for (i, &ch) in tip.iter().take(127).enumerate() {
            nid.szTip[i] = ch;
        }
        Shell_NotifyIconW(NIM_ADD, &nid);

        let show_settings_on_start = !config.start_minimized;

        let mut runtime = AppRuntime {
            config,
            state,
            hud_surface: RenderSurface::new(init_w, init_h),
            settings_gui: SettingsGui::new(is_iso),
            hwnd_overlay,
            hwnd_settings,
            h_icon,
            user_visible: true,
            app_filter_visible: true,
            move_mode: false,
            dragging_overlay: false,
            drag_offset: POINT::default(),
            hud_dirty: true,
            settings_dirty: true,
            running: true,
            hotkey_combo_held: false,
        };

        runtime.apply_click_through();
        runtime.update_overlay_window();
        if show_settings_on_start {
            runtime.settings_gui.render(&runtime.config, false, 0);
        }

        APP.with(|cell| {
            *cell.borrow_mut() = Some(runtime);
        });

        if show_settings_on_start {
            ShowWindow(hwnd_settings, SW_SHOW);
            InvalidateRect(hwnd_settings, null(), 0);
        }

        let target_dt = Duration::from_nanos(6_944_444); // 144 Hz
        let mut last_frame = Instant::now();
        let mut last_app_check = Instant::now();

        loop {
            let now = Instant::now();
            let dt = now.saturating_duration_since(last_frame).as_secs_f64().min(0.05);
            last_frame = now;

            let mut msg: MSG = std::mem::zeroed();
            let mut quit = false;
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    quit = true;
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if quit {
                break;
            }

            let mut keep_running = true;
            APP.with(|cell| {
                if let Ok(mut opt) = cell.try_borrow_mut() {
                    if let Some(app) = opt.as_mut() {
                        if !app.running {
                            keep_running = false;
                            return;
                        }

                        poll_hardware_watchdog(app);

                        if app.state.update_cps_at(now) {
                            app.hud_dirty = true;
                        }

                        if app.state.step_animations(dt, now) {
                            app.hud_dirty = true;
                        }

                        // Check foreground app filter every 250ms
                        if now.saturating_duration_since(last_app_check) >= Duration::from_millis(250) {
                            last_app_check = now;
                            let new_vis = if !app.config.only_selected_apps || app.config.applications.is_empty() {
                                true
                            } else {
                                let fg = get_foreground_process_path();
                                app.config.matches_application(&fg)
                            };
                            if new_vis != app.app_filter_visible {
                                app.app_filter_visible = new_vis;
                                app.hud_dirty = true;
                            }
                        }

                        if app.hud_dirty {
                            app.update_overlay_window();
                        }
                        if app.settings_dirty {
                            app.repaint_settings();
                        }
                    }
                }
            });

            if !keep_running {
                break;
            }

            let elapsed = now.elapsed();
            if elapsed < target_dt {
                std::thread::sleep(target_dt - elapsed);
            }
        }

        // Cleanup
        Shell_NotifyIconW(NIM_DELETE, &nid);
        UnregisterHotKey(hwnd_overlay, HOTKEY_ID);
        DestroyWindow(hwnd_settings);
        DestroyWindow(hwnd_overlay);
        if !h_icon.is_null() {
            DestroyIcon(h_icon);
        }
        if !h_mutex.is_null() {
            CloseHandle(h_mutex);
        }
        timeEndPeriod(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Rgb;
    use std::collections::HashMap;

    #[test]
    fn test_1_config_defaults_ini_colorref_and_json() {
        let cfg = OverlayConfig::default();
        assert_eq!(cfg.style, "Gradient");
        assert_eq!(cfg.start_color, "#FFB25B");
        assert_eq!(cfg.end_color, "#C079F2");
        assert!((cfg.fill_opacity - 0.45).abs() < 0.001);
        assert!(cfg.show_cps);

        // COLORREF conversions (#FFB25B <-> 6009599, #C079F2 <-> 15890880)
        assert_eq!(OverlayConfig::color_ref_to_hex(6009599), "#FFB25B");
        assert_eq!(OverlayConfig::color_ref_to_hex(15890880), "#C079F2");
        assert_eq!(OverlayConfig::hex_to_color_ref("#FFB25B"), 6009599);
        assert_eq!(OverlayConfig::hex_to_color_ref("#C079F2"), 15890880);

        // INI Import
        let sample_ini = "\
[General]
scale=125
opacity=90
style=5
gradientFillOpacity=40
backgroundStart=6009599
backgroundEnd=15890880
onlySelectedApps=1
[Applications]
path0=C:\\Games\\Minecraft.exe
path1=C:\\Games\\RocketLeague.exe
";
        let mut ini_cfg = OverlayConfig::default();
        ini_cfg.import_from_ini(sample_ini);
        assert!((ini_cfg.scale - 1.25).abs() < 0.01);
        assert!((ini_cfg.overall_opacity - 0.90).abs() < 0.01);
        assert_eq!(ini_cfg.style, "Gradient");
        assert_eq!(ini_cfg.start_color, "#FFB25B");
        assert_eq!(ini_cfg.end_color, "#C079F2");
        assert!(ini_cfg.only_selected_apps);
        assert_eq!(ini_cfg.applications.len(), 2);

        // JSON Roundtrip
        let json = ini_cfg.to_json();
        let parsed = OverlayConfig::from_json(&json);
        assert_eq!(parsed.style, "Gradient");
        assert!((parsed.scale - 1.25).abs() < 0.01);
        assert_eq!(parsed.applications.len(), 2);
    }

    #[test]
    fn test_2_color_parsing_and_interpolation() {
        let start = OverlayConfig::parse_hex_color("#FFB25B", Rgb::new(0, 0, 0));
        let end = OverlayConfig::parse_hex_color("#C079F2", Rgb::new(0, 0, 0));
        assert_eq!(start, Rgb::new(255, 178, 91));
        assert_eq!(end, Rgb::new(192, 121, 242));

        let fallback = OverlayConfig::parse_hex_color("invalid", Rgb::new(255, 0, 0));
        assert_eq!(fallback, Rgb::new(255, 0, 0));

        let mid = OverlayConfig::interpolate_color(start, end, 0.5);
        assert_eq!(mid, Rgb::new(((255u16 + 192) / 2) as u8, ((178u16 + 121) / 2) as u8, ((91u16 + 242) / 2) as u8));
        assert_eq!(OverlayConfig::interpolate_color(start, end, -0.5), start);
        assert_eq!(OverlayConfig::interpolate_color(start, end, 1.5), end);
    }

    #[test]
    fn test_3_sliding_window_cps_tracking_and_expiration() {
        let mut state = OverlayState::new(false);
        let now = Instant::now();
        state.update_cps_at(now);
        assert_eq!(state.current_left_cps, 0);
        assert_eq!(state.current_right_cps, 0);

        for i in (0..15).rev() {
            state.left_clicks.push_back(now - Duration::from_millis(i * 50));
        }
        for i in (0..9).rev() {
            state.right_clicks.push_back(now - Duration::from_millis(i * 70));
        }

        state.update_cps_at(now);
        assert_eq!(state.current_left_cps, 15);
        assert_eq!(state.current_right_cps, 9);
        assert_eq!(state.peak_cps, 24);

        // Expire clicks older than 1000ms
        let future = now + Duration::from_millis(800);
        state.update_cps_at(future);
        assert!(state.current_left_cps < 15);
    }

    #[test]
    fn test_4_physical_modifier_vk_mapping_and_mouse_buttons() {
        let state = OverlayState::new(false);
        let required_vks: [u16; 11] = [16, 160, 161, 17, 162, 163, 18, 164, 165, 91, 92];
        for vk in required_vks {
            let found = state.keys.iter().any(|k| k.vk_codes.contains(&vk));
            assert!(found, "Missing modifier mapping for VK={}", vk);
        }

        for btn in [
            MouseButton::Left,
            MouseButton::Right,
            MouseButton::Middle,
            MouseButton::Side1,
            MouseButton::Side2,
        ] {
            assert!(
                state.mouse_parts.iter().any(|m| m.button == btn),
                "Missing mouse button {:?}",
                btn
            );
        }
    }

    #[test]
    fn test_5_keyboard_row_width_alignment_ansi_and_iso() {
        for is_iso in [false, true] {
            let state = OverlayState::new(is_iso);
            let mut row_max: HashMap<i32, f64> = HashMap::new();
            for k in &state.keys {
                let y_key = k.y.round() as i32;
                let right = k.x + k.width;
                let entry = row_max.entry(y_key).or_insert(0.0);
                if right > *entry {
                    *entry = right;
                }
            }
            assert_eq!(row_max.len(), 5, "Expected 5 keyboard rows");
            for (y, max_x) in row_max {
                assert!(
                    (max_x - 260.0).abs() < 0.1,
                    "Row at Y={} does not flush to 260.0px (got {})",
                    y,
                    max_x
                );
            }
        }
    }

    #[test]
    fn test_6_visual_styles_and_sdf_rendering() {
        let mut cfg = OverlayConfig::default();
        let state = OverlayState::new(false);
        let mut surf = RenderSurface::new(400, 210);

        for style in ["Gradient", "Outline", "Neon", "Glass", "Circuit", "Pearl"] {
            cfg.style = style.to_string();
            render_overlay_hud(&mut surf, &cfg, &state, false, false);
        }
    }

    #[test]
    fn test_7_rapid_input_stress_test() {
        let mut state = OverlayState::new(false);
        for i in 0..400u16 {
            let vk = 49 + (i % 40);
            state.set_key_state(vk, i % 2 == 0);
            let btn = match i % 3 {
                0 => MouseButton::Left,
                1 => MouseButton::Right,
                _ => MouseButton::Middle,
            };
            state.set_mouse_state(btn, i % 2 == 0);
        }
    }

    #[test]
    fn test_8_application_filter_matching() {
        let cfg = OverlayConfig::default();
        assert!(cfg.matches_application(r"C:\custom\path\javaw.exe"));
        assert!(cfg.matches_application(r"D:\Steam\RocketLeague.exe"));
        assert!(!cfg.matches_application(r"C:\Users\denizrl_\Discord.exe"));
    }

    #[test]
    fn test_9_side_thumb_button_mapping() {
        let mut state = OverlayState::new(false);

        // Side1 (Back) -> Activates Left mouse button, Side1 itself stays unpressed
        state.set_mouse_state(MouseButton::Side1, true);
        assert!(state.is_mouse_pressed(MouseButton::Left));
        assert!(!state.is_mouse_pressed(MouseButton::Side1));

        state.set_mouse_state(MouseButton::Side1, false);
        assert!(!state.is_mouse_pressed(MouseButton::Left));

        // Side2 (Forward) -> Activates Right mouse button, Side2 itself stays unpressed
        state.set_mouse_state(MouseButton::Side2, true);
        assert!(state.is_mouse_pressed(MouseButton::Right));
        assert!(!state.is_mouse_pressed(MouseButton::Side2));

        state.set_mouse_state(MouseButton::Side2, false);
        assert!(!state.is_mouse_pressed(MouseButton::Right));
    }
}
