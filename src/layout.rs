use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub const OVERLAY_WIDTH: f64 = 360.0;
pub const OVERLAY_HEIGHT: f64 = 175.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left = 256,
    Right = 257,
    Middle = 258,
    Side1 = 259,
    Side2 = 260,
    WheelUp = 261,
    WheelDown = 262,
}

#[derive(Clone, Copy, Debug)]
pub struct CornerRadii {
    pub tl: f64,
    pub tr: f64,
    pub br: f64,
    pub bl: f64,
}

impl CornerRadii {
    pub const fn uniform(r: f64) -> Self {
        Self { tl: r, tr: r, br: r, bl: r }
    }

    pub const fn new(tl: f64, tr: f64, br: f64, bl: f64) -> Self {
        Self { tl, tr, br, bl }
    }
}

#[derive(Clone, Debug)]
pub struct KeyCap {
    pub id: String,
    pub label: String,
    pub vk_codes: Vec<u16>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub is_pressed: bool,
    pub glow: f64,
}

#[derive(Clone, Debug)]
pub struct MousePart {
    pub button: MouseButton,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub corners: CornerRadii,
    pub is_pressed: bool,
    pub glow: f64,
}

pub struct OverlayState {
    pub keys: Vec<KeyCap>,
    pub mouse_parts: Vec<MousePart>,
    pub left_clicks: VecDeque<Instant>,
    pub right_clicks: VecDeque<Instant>,
    pub current_left_cps: usize,
    pub current_right_cps: usize,
    pub peak_cps: usize,
    pub wheel_pulse_until: Option<Instant>,
    pub wheel_offset: f64,
    pub lmb_phys_down: bool,
    pub rmb_phys_down: bool,
    pub side1_phys_down: bool,
    pub side2_phys_down: bool,
}

impl OverlayState {
    pub fn new(is_iso: bool) -> Self {
        let mut s = Self {
            keys: Vec::new(),
            mouse_parts: Vec::new(),
            left_clicks: VecDeque::with_capacity(64),
            right_clicks: VecDeque::with_capacity(64),
            current_left_cps: 0,
            current_right_cps: 0,
            peak_cps: 0,
            wheel_pulse_until: None,
            wheel_offset: 0.0,
            lmb_phys_down: false,
            rmb_phys_down: false,
            side1_phys_down: false,
            side2_phys_down: false,
        };
        s.rebuild_layout(is_iso);
        s
    }

    pub fn rebuild_layout(&mut self, is_iso: bool) {
        self.keys.clear();
        self.mouse_parts.clear();

        let kh = 31.0;
        let gap = 4.0;

        // Row 0: ESC, 1, 2, 3, 4, 5 (6*40 + 5*4 = 260.0)
        let y0 = 0.0;
        let r0_w = 40.0;
        self.add_key("ESC", "ESC", &[27], 0.0, y0, r0_w, kh);
        self.add_key("1", "1", &[49], (r0_w + gap) * 1.0, y0, r0_w, kh);
        self.add_key("2", "2", &[50], (r0_w + gap) * 2.0, y0, r0_w, kh);
        self.add_key("3", "3", &[51], (r0_w + gap) * 3.0, y0, r0_w, kh);
        self.add_key("4", "4", &[52], (r0_w + gap) * 4.0, y0, r0_w, kh);
        self.add_key("5", "5", &[53], (r0_w + gap) * 5.0, y0, r0_w, kh);

        // Row 1: TAB, Q, W, E, R, T (50 + 5*38 + 5*4 = 260.0)
        let y1 = y0 + kh + gap;
        let tab_w = 50.0;
        let r1_w = 38.0;
        self.add_key("TAB", "TAB", &[9], 0.0, y1, tab_w, kh);
        self.add_key("Q", "Q", &[81], tab_w + gap, y1, r1_w, kh);
        self.add_key("W", "W", &[87], tab_w + gap + (r1_w + gap) * 1.0, y1, r1_w, kh);
        self.add_key("E", "E", &[69], tab_w + gap + (r1_w + gap) * 2.0, y1, r1_w, kh);
        self.add_key("R", "R", &[82], tab_w + gap + (r1_w + gap) * 3.0, y1, r1_w, kh);
        self.add_key("T", "T", &[84], tab_w + gap + (r1_w + gap) * 4.0, y1, r1_w, kh);

        // Row 2: CAPS, A, S, D, F, G (55 + 5*37 + 5*4 = 260.0)
        let y2 = y1 + kh + gap;
        let caps_w = 55.0;
        let r2_w = 37.0;
        self.add_key("CAPS", "CAPS", &[20], 0.0, y2, caps_w, kh);
        self.add_key("A", "A", &[65], caps_w + gap, y2, r2_w, kh);
        self.add_key("S", "S", &[83], caps_w + gap + (r2_w + gap) * 1.0, y2, r2_w, kh);
        self.add_key("D", "D", &[68], caps_w + gap + (r2_w + gap) * 2.0, y2, r2_w, kh);
        self.add_key("F", "F", &[70], caps_w + gap + (r2_w + gap) * 3.0, y2, r2_w, kh);
        self.add_key("G", "G", &[71], caps_w + gap + (r2_w + gap) * 4.0, y2, r2_w, kh);

        // Row 3: SHIFT, (\ in ISO), Z, X, C, V (Total = 260.0)
        let y3 = y2 + kh + gap;
        let r3_w = 37.0;
        if is_iso {
            let iso_shift_w = 55.0;
            self.add_key("SHIFT", "SHIFT", &[16, 160, 161], 0.0, y3, iso_shift_w, kh);
            self.add_key("\\", "\\", &[226, 220], iso_shift_w + gap, y3, r3_w, kh);
            self.add_key("Z", "Z", &[90], iso_shift_w + gap + (r3_w + gap) * 1.0, y3, r3_w, kh);
            self.add_key("X", "X", &[88], iso_shift_w + gap + (r3_w + gap) * 2.0, y3, r3_w, kh);
            self.add_key("C", "C", &[67], iso_shift_w + gap + (r3_w + gap) * 3.0, y3, r3_w, kh);
            self.add_key("V", "V", &[86], iso_shift_w + gap + (r3_w + gap) * 4.0, y3, r3_w, kh);
        } else {
            let ansi_shift_w = 96.0;
            self.add_key("SHIFT", "SHIFT", &[16, 160, 161], 0.0, y3, ansi_shift_w, kh);
            self.add_key("Z", "Z", &[90], ansi_shift_w + gap, y3, r3_w, kh);
            self.add_key("X", "X", &[88], ansi_shift_w + gap + (r3_w + gap) * 1.0, y3, r3_w, kh);
            self.add_key("C", "C", &[67], ansi_shift_w + gap + (r3_w + gap) * 2.0, y3, r3_w, kh);
            self.add_key("V", "V", &[86], ansi_shift_w + gap + (r3_w + gap) * 3.0, y3, r3_w, kh);
        }

        // Row 4: CTRL, WIN, ALT, SPACE (44 + 38 + 40 + 126 + 3*4 = 260.0)
        let y4 = y3 + kh + gap;
        let ctrl_w = 44.0;
        let win_w = 38.0;
        let alt_w = 40.0;
        let spc_w = 126.0;
        self.add_key("CTRL", "CTRL", &[17, 162, 163], 0.0, y4, ctrl_w, kh);
        self.add_key("WIN", "WIN", &[91, 92], ctrl_w + gap, y4, win_w, kh);
        self.add_key("ALT", "ALT", &[18, 164, 165], ctrl_w + gap + win_w + gap, y4, alt_w, kh);
        self.add_key(
            "SPACE",
            "SPACE",
            &[32],
            ctrl_w + gap + win_w + gap + alt_w + gap,
            y4,
            spc_w,
            kh,
        );

        // Mouse Parts
        let mx = 274.0;
        let my = 0.0;
        let mw = 84.0;
        let btn_w = 37.0;
        let btn_h = 70.0;

        // LMB
        self.mouse_parts.push(MousePart {
            button: MouseButton::Left,
            label: String::new(),
            x: mx + 3.0,
            y: my + 3.0,
            width: btn_w,
            height: btn_h,
            corners: CornerRadii::new(20.0, 4.0, 4.0, 8.0),
            is_pressed: false,
            glow: 0.0,
        });

        // RMB
        self.mouse_parts.push(MousePart {
            button: MouseButton::Right,
            label: String::new(),
            x: mx + mw - btn_w - 3.0,
            y: my + 3.0,
            width: btn_w,
            height: btn_h,
            corners: CornerRadii::new(4.0, 20.0, 8.0, 4.0),
            is_pressed: false,
            glow: 0.0,
        });

        // Scroll Wheel (Middle)
        let ww = 16.0;
        let wh = 36.0;
        self.mouse_parts.push(MousePart {
            button: MouseButton::Middle,
            label: "Wheel".to_string(),
            x: mx + (mw - ww) / 2.0,
            y: my + 14.0,
            width: ww,
            height: wh,
            corners: CornerRadii::uniform(7.0),
            is_pressed: false,
            glow: 0.0,
        });

        // Side 2 (Forward / Sol ilerdeki tuş)
        let sw = 8.0;
        let sh = 22.0;
        self.mouse_parts.push(MousePart {
            button: MouseButton::Side2,
            label: String::new(),
            x: mx - 4.0,
            y: my + 78.0,
            width: sw,
            height: sh,
            corners: CornerRadii::new(4.0, 2.0, 2.0, 4.0),
            is_pressed: false,
            glow: 0.0,
        });

        // Side 1 (Back / Sol gerideki tuş)
        self.mouse_parts.push(MousePart {
            button: MouseButton::Side1,
            label: String::new(),
            x: mx - 4.0,
            y: my + 104.0,
            width: sw,
            height: sh,
            corners: CornerRadii::new(4.0, 2.0, 2.0, 4.0),
            is_pressed: false,
            glow: 0.0,
        });
    }

    fn add_key(&mut self, id: &str, label: &str, vks: &[u16], x: f64, y: f64, width: f64, height: f64) {
        self.keys.push(KeyCap {
            id: id.to_string(),
            label: label.to_string(),
            vk_codes: vks.to_vec(),
            x,
            y,
            width,
            height,
            is_pressed: false,
            glow: 0.0,
        });
    }

    pub fn set_key_state(&mut self, vk_code: u16, pressed: bool) -> bool {
        let mut changed = false;
        for k in &mut self.keys {
            if k.vk_codes.contains(&vk_code) && k.is_pressed != pressed {
                k.is_pressed = pressed;
                if pressed {
                    k.glow = 1.0;
                }
                changed = true;
            }
        }
        changed
    }

    pub fn set_mouse_state(&mut self, btn: MouseButton, pressed: bool) -> bool {
        match btn {
            MouseButton::Left => self.lmb_phys_down = pressed,
            MouseButton::Right => self.rmb_phys_down = pressed,
            // Side1 (Back) maps to Left Click (LMB) while Side1 itself remains unpressed per Test 9
            MouseButton::Side1 => self.side1_phys_down = pressed,
            // Side2 (Forward) maps to Right Click (RMB) while Side2 itself remains unpressed per Test 9
            MouseButton::Side2 => self.side2_phys_down = pressed,
            MouseButton::WheelUp => {
                if pressed {
                    self.wheel_offset = (self.wheel_offset - 2.5).rem_euclid(6.5);
                }
            }
            MouseButton::WheelDown => {
                if pressed {
                    self.wheel_offset = (self.wheel_offset + 2.5).rem_euclid(6.5);
                }
            }
            _ => {}
        }

        let target_btn = match btn {
            MouseButton::Side1 => MouseButton::Left,
            MouseButton::Side2 => MouseButton::Right,
            MouseButton::WheelUp | MouseButton::WheelDown => MouseButton::Middle,
            other => other,
        };

        let effective_pressed = match target_btn {
            MouseButton::Left => self.lmb_phys_down || self.side1_phys_down || (btn == MouseButton::Left && pressed),
            MouseButton::Right => self.rmb_phys_down || self.side2_phys_down || (btn == MouseButton::Right && pressed),
            _ => pressed,
        };

        let mut changed = false;
        for m in &mut self.mouse_parts {
            if m.button == target_btn && m.is_pressed != effective_pressed {
                m.is_pressed = effective_pressed;
                if effective_pressed {
                    m.glow = 1.0;
                }
                changed = true;
            }
        }
        changed
    }

    pub fn is_mouse_pressed(&self, btn: MouseButton) -> bool {
        self.mouse_parts
            .iter()
            .find(|m| m.button == btn)
            .map(|m| m.is_pressed)
            .unwrap_or(false)
    }

    pub fn record_left_click(&mut self, now: Instant) {
        self.left_clicks.push_back(now);
        self.update_cps_at(now);
    }

    pub fn record_right_click(&mut self, now: Instant) {
        self.right_clicks.push_back(now);
        self.update_cps_at(now);
    }

    pub fn update_cps_at(&mut self, now: Instant) -> bool {
        let window = Duration::from_millis(1000);
        self.left_clicks
            .retain(|&t| now.saturating_duration_since(t) <= window);
        self.right_clicks
            .retain(|&t| now.saturating_duration_since(t) <= window);

        let new_l = self.left_clicks.len();
        let new_r = self.right_clicks.len();
        let changed = new_l != self.current_left_cps || new_r != self.current_right_cps;
        self.current_left_cps = new_l;
        self.current_right_cps = new_r;
        let total = new_l + new_r;
        if total > self.peak_cps {
            self.peak_cps = total;
        }
        changed
    }

    pub fn step_animations(&mut self, dt: f64, now: Instant) -> bool {
        let mut animating = false;
        let decay = (dt * 12.0).clamp(0.01, 1.0);

        if let Some(until) = self.wheel_pulse_until {
            if now >= until {
                self.wheel_pulse_until = None;
                self.set_mouse_state(MouseButton::Middle, false);
                animating = true;
            } else {
                animating = true;
            }
        }

        for k in &mut self.keys {
            let target = if k.is_pressed { 1.0 } else { 0.0 };
            if (k.glow - target).abs() > 0.005 {
                k.glow += (target - k.glow) * decay;
                animating = true;
            } else {
                k.glow = target;
            }
        }

        for m in &mut self.mouse_parts {
            let target = if m.is_pressed { 1.0 } else { 0.0 };
            if (m.glow - target).abs() > 0.005 {
                m.glow += (target - m.glow) * decay;
                animating = true;
            } else {
                m.glow = target;
            }
        }

        animating
    }
}
