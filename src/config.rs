use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Clone, Debug)]
pub struct OverlayConfig {
    pub style: String,
    pub preset: String,
    pub start_color: String,
    pub end_color: String,
    pub fill_opacity: f64,
    pub scale: f64,
    pub overall_opacity: f64,
    pub window_x: f64,
    pub window_y: f64,
    pub anchor_bottom: bool,
    pub anchor_right: bool,
    pub show_mouse: bool,
    pub show_cps: bool,
    pub cps_placement: String,
    pub click_through: bool,
    pub hotkey_modifiers: u32,
    pub hotkey_vk: u32,
    pub start_minimized: bool,
    pub only_selected_apps: bool,
    pub layout_mode: String,
    pub applications: Vec<String>,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            style: "Gradient".to_string(),
            preset: "Sunset".to_string(),
            start_color: "#FFB25B".to_string(),
            end_color: "#C079F2".to_string(),
            fill_opacity: 0.45,
            scale: 1.20,
            overall_opacity: 1.0,
            window_x: 24.0,
            window_y: 102.0,
            anchor_bottom: true,
            anchor_right: false,
            show_mouse: true,
            show_cps: true,
            cps_placement: "Mouse".to_string(),
            click_through: true,
            hotkey_modifiers: 3, // MOD_CONTROL | MOD_ALT
            hotkey_vk: 121,      // VK_F10
            start_minimized: false,
            only_selected_apps: false,
            layout_mode: "ANSI".to_string(),
            applications: vec![
                r"C:\Program Files (x86)\Steam\steamapps\common\rocketleague\Binaries\Win64\RocketLeague.exe".to_string(),
                r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe".to_string(),
                "javaw.exe".to_string(),
            ],
        }
    }
}

impl OverlayConfig {
    pub fn config_path() -> PathBuf {
        if let Ok(exe) = env::current_exe()
            && let Some(dir) = exe.parent()
        {
            let candidate = dir.join("InputOverlayConfig.json");
            if candidate.exists() {
                return candidate;
            }
            // target/release veya cargo bin içinde çalışıyor olsak bile yerel dosya yoksa .exe yanına kaydet
            let local = PathBuf::from("InputOverlayConfig.json");
            if local.exists() {
                return local;
            }
            return candidate;
        }
        PathBuf::from("InputOverlayConfig.json")
    }

    pub fn find_ini_path() -> Option<PathBuf> {
        if let Ok(exe) = env::current_exe()
            && let Some(dir) = exe.parent()
        {
            let local = dir.join("Input Overlay.ini");
            if local.exists() {
                return Some(local);
            }
        }
        if let Ok(profile) = env::var("USERPROFILE") {
            let qol_ini = PathBuf::from(profile)
                .join(r"Desktop\folder\QoL\Input-Overlay-windows-x64\Input Overlay.ini");
            if qol_ini.exists() {
                return Some(qol_ini);
            }
        }
        None
    }

    pub fn load() -> Self {
        let json_path = Self::config_path();
        if json_path.exists()
            && let Ok(content) = fs::read_to_string(&json_path)
        {
            return Self::from_json(&content);
        }

        // Varsa mevcut QoL yapılandırmasını başlangıç tohumu olarak kullan
        if let Ok(profile) = env::var("USERPROFILE") {
            let qol_json = PathBuf::from(profile)
                .join(r"Desktop\folder\QoL\overlayinput\InputOverlayConfig.json");
            if qol_json.exists()
                && let Ok(content) = fs::read_to_string(&qol_json)
            {
                let mut cfg = Self::from_json(&content);
                // İlk açılışta kullanıcı özellikle kapatmadıysa ayarlar penceresinin görünmesini sağla
                cfg.start_minimized = false;
                cfg.only_selected_apps = false;
                cfg.save();
                return cfg;
            }
        }

        let mut cfg = Self::default();
        if let Some(ini_path) = Self::find_ini_path()
            && let Ok(ini_text) = fs::read_to_string(ini_path)
        {
            cfg.import_from_ini(&ini_text);
        }
        cfg.save();
        cfg
    }

    pub fn from_json(json: &str) -> Self {
        let mut cfg = Self::default();
        cfg.style = Self::get_json_string(json, "Style", &cfg.style);
        cfg.preset = Self::get_json_string(json, "Preset", &cfg.preset);
        cfg.start_color = Self::get_json_string(json, "StartColor", &cfg.start_color);
        cfg.end_color = Self::get_json_string(json, "EndColor", &cfg.end_color);
        cfg.fill_opacity = Self::get_json_f64(json, "FillOpacity", cfg.fill_opacity).clamp(0.04, 1.0);
        cfg.scale = Self::get_json_f64(json, "Scale", cfg.scale).clamp(0.40, 2.50);
        cfg.overall_opacity = Self::get_json_f64(json, "OverallOpacity", cfg.overall_opacity).clamp(0.10, 1.0);
        cfg.window_x = Self::get_json_f64(json, "WindowX", cfg.window_x);
        cfg.window_y = Self::get_json_f64(json, "WindowY", cfg.window_y);
        cfg.anchor_bottom = Self::get_json_bool(json, "AnchorBottom", cfg.anchor_bottom);
        cfg.anchor_right = Self::get_json_bool(json, "AnchorRight", cfg.anchor_right);
        cfg.show_mouse = Self::get_json_bool(json, "ShowMouse", cfg.show_mouse);
        cfg.show_cps = Self::get_json_bool(json, "ShowCPS", cfg.show_cps);
        cfg.cps_placement = Self::get_json_string(json, "CPSPlacement", &cfg.cps_placement);
        cfg.click_through = Self::get_json_bool(json, "ClickThrough", cfg.click_through);
        cfg.hotkey_modifiers = Self::get_json_u32(json, "HotkeyModifiers", cfg.hotkey_modifiers);
        cfg.hotkey_vk = Self::get_json_u32(json, "HotkeyVk", cfg.hotkey_vk);
        cfg.start_minimized = Self::get_json_bool(json, "StartMinimized", cfg.start_minimized);
        cfg.only_selected_apps = Self::get_json_bool(json, "OnlySelectedApps", cfg.only_selected_apps);
        cfg.layout_mode = Self::get_json_string(json, "LayoutMode", &cfg.layout_mode);

        let apps = Self::get_json_string_array(json, "Applications");
        if !apps.is_empty() {
            cfg.applications = apps;
        }
        cfg
    }

    pub fn to_json(&self) -> String {
        let mut s = String::with_capacity(1024);
        s.push_str("{\n");
        s.push_str(&format!("  \"Style\": \"{}\",\n", self.style));
        s.push_str(&format!("  \"Preset\": \"{}\",\n", self.preset));
        s.push_str(&format!("  \"StartColor\": \"{}\",\n", self.start_color));
        s.push_str(&format!("  \"EndColor\": \"{}\",\n", self.end_color));
        s.push_str(&format!("  \"FillOpacity\": {:.2},\n", self.fill_opacity));
        s.push_str(&format!("  \"Scale\": {:.2},\n", self.scale));
        s.push_str(&format!("  \"OverallOpacity\": {:.2},\n", self.overall_opacity));
        s.push_str(&format!("  \"WindowX\": {:.1},\n", self.window_x));
        s.push_str(&format!("  \"WindowY\": {:.1},\n", self.window_y));
        s.push_str(&format!("  \"AnchorBottom\": {},\n", self.anchor_bottom));
        s.push_str(&format!("  \"AnchorRight\": {},\n", self.anchor_right));
        s.push_str(&format!("  \"ShowMouse\": {},\n", self.show_mouse));
        s.push_str(&format!("  \"ShowCPS\": {},\n", self.show_cps));
        s.push_str(&format!("  \"CPSPlacement\": \"{}\",\n", self.cps_placement));
        s.push_str(&format!("  \"ClickThrough\": {},\n", self.click_through));
        s.push_str(&format!("  \"HotkeyModifiers\": {},\n", self.hotkey_modifiers));
        s.push_str(&format!("  \"HotkeyVk\": {},\n", self.hotkey_vk));
        s.push_str(&format!("  \"StartMinimized\": {},\n", self.start_minimized));
        s.push_str(&format!("  \"OnlySelectedApps\": {},\n", self.only_selected_apps));
        s.push_str(&format!("  \"LayoutMode\": \"{}\",\n", self.layout_mode));

        if self.applications.is_empty() {
            s.push_str("  \"Applications\": []\n");
        } else {
            s.push_str("  \"Applications\": [\n");
            for (i, app) in self.applications.iter().enumerate() {
                let escaped = app.replace('\\', "\\\\").replace('"', "\\\"");
                let comma = if i + 1 < self.applications.len() { "," } else { "" };
                s.push_str(&format!("    \"{}\"{}\n", escaped, comma));
            }
            s.push_str("  ]\n");
        }
        s.push_str("}\n");
        s
    }

    pub fn save(&self) {
        let path = Self::config_path();
        let _ = fs::write(path, self.to_json());
    }

    pub fn import_from_ini(&mut self, ini_text: &str) {
        let mut section = String::new();
        let mut apps = Vec::new();

        for raw_line in ini_text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_string();
                continue;
            }
            let Some(eq_idx) = line.find('=') else { continue };
            let key = line[..eq_idx].trim();
            let val = line[eq_idx + 1..].trim();

            if section.eq_ignore_ascii_case("General") {
                if key.eq_ignore_ascii_case("scale") {
                    if let Ok(s) = val.parse::<f64>() {
                        self.scale = (s / 100.0).clamp(0.4, 2.5);
                    }
                } else if key.eq_ignore_ascii_case("opacity") {
                    if let Ok(o) = val.parse::<f64>() {
                        self.overall_opacity = (o / 100.0).clamp(0.1, 1.0);
                    }
                } else if key.eq_ignore_ascii_case("x") {
                    if let Ok(x) = val.parse::<f64>() {
                        self.window_x = x;
                    }
                } else if key.eq_ignore_ascii_case("y") {
                    if let Ok(y) = val.parse::<f64>() {
                        self.window_y = y;
                    }
                } else if key.eq_ignore_ascii_case("anchorBottom") {
                    self.anchor_bottom = val == "1" || val.eq_ignore_ascii_case("true");
                } else if key.eq_ignore_ascii_case("anchorRight") {
                    self.anchor_right = val == "1" || val.eq_ignore_ascii_case("true");
                } else if key.eq_ignore_ascii_case("showMouse") {
                    self.show_mouse = val == "1" || val.eq_ignore_ascii_case("true");
                } else if key.eq_ignore_ascii_case("gradientFillOpacity") {
                    if let Ok(gfo) = val.parse::<f64>() {
                        self.fill_opacity = (gfo / 100.0).clamp(0.04, 1.0);
                    }
                } else if key.eq_ignore_ascii_case("style") {
                    if let Ok(st) = val.parse::<i32>() {
                        self.style = Self::style_index_to_string(st).to_string();
                    }
                } else if key.eq_ignore_ascii_case("backgroundStart") {
                    if let Ok(col) = val.parse::<u32>() {
                        self.start_color = Self::color_ref_to_hex(col);
                    }
                } else if key.eq_ignore_ascii_case("backgroundEnd") {
                    if let Ok(col) = val.parse::<u32>() {
                        self.end_color = Self::color_ref_to_hex(col);
                    }
                } else if key.eq_ignore_ascii_case("onlySelectedApps") {
                    self.only_selected_apps = val == "1" || val.eq_ignore_ascii_case("true");
                } else if key.eq_ignore_ascii_case("startMinimized") {
                    self.start_minimized = val == "1" || val.eq_ignore_ascii_case("true");
                } else if key.eq_ignore_ascii_case("hotkeyModifiers") {
                    if let Ok(m) = val.parse::<u32>() {
                        self.hotkey_modifiers = m;
                    }
                } else if key.eq_ignore_ascii_case("hotkeyVk") {
                    if let Ok(vk) = val.parse::<u32>() {
                        self.hotkey_vk = vk;
                    }
                } else if key.eq_ignore_ascii_case("isoLayout") {
                    self.layout_mode = if val == "1" { "ISO".to_string() } else { "ANSI".to_string() };
                }
            } else if section.eq_ignore_ascii_case("Applications")
                && key.to_ascii_lowercase().starts_with("path")
                && !val.is_empty()
            {
                apps.push(val.to_string());
            }
        }

        if !apps.is_empty() {
            self.applications = apps;
        }
    }

    pub fn color_ref_to_hex(color_ref: u32) -> String {
        let r = (color_ref & 0xFF) as u8;
        let g = ((color_ref >> 8) & 0xFF) as u8;
        let b = ((color_ref >> 16) & 0xFF) as u8;
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    }

    pub fn hex_to_color_ref(hex: &str) -> u32 {
        let c = Self::parse_hex_color(hex, Rgb::new(0, 0, 0));
        (c.r as u32) | ((c.g as u32) << 8) | ((c.b as u32) << 16)
    }

    pub fn style_index_to_string(style: i32) -> &'static str {
        match style {
            0 => "Outline",
            1 => "Neon",
            2 => "Glass",
            3 => "Circuit",
            4 => "Pearl",
            5 => "Gradient",
            _ => "Gradient",
        }
    }

    pub fn parse_hex_color(hex: &str, fallback: Rgb) -> Rgb {
        let trimmed = hex.trim().trim_start_matches('#');
        if trimmed.len() == 6
            && let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&trimmed[0..2], 16),
                u8::from_str_radix(&trimmed[2..4], 16),
                u8::from_str_radix(&trimmed[4..6], 16),
            )
        {
            return Rgb::new(r, g, b);
        }
        fallback
    }

    pub fn interpolate_color(c1: Rgb, c2: Rgb, t: f64) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let r = (c1.r as f64 + (c2.r as f64 - c1.r as f64) * t) as u8;
        let g = (c1.g as f64 + (c2.g as f64 - c1.g as f64) * t) as u8;
        let b = (c1.b as f64 + (c2.b as f64 - c1.b as f64) * t) as u8;
        Rgb::new(r, g, b)
    }

    pub fn matches_application(&self, fg_path: &str) -> bool {
        if fg_path.is_empty() {
            return false;
        }
        let fg_file = Path::new(fg_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(fg_path);

        for target in &self.applications {
            if target.is_empty() {
                continue;
            }
            let target_file = Path::new(target)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(target);

            if fg_path.eq_ignore_ascii_case(target) || fg_file.eq_ignore_ascii_case(target_file) {
                return true;
            }
        }
        false
    }

    fn find_json_key<'a>(json: &'a str, key: &str) -> Option<&'a str> {
        let pattern = format!("\"{}\":", key);
        let lower_json = json.to_ascii_lowercase();
        let lower_pat = pattern.to_ascii_lowercase();
        let idx = lower_json.find(&lower_pat)?;
        Some(json[idx + pattern.len()..].trim_start())
    }

    fn get_json_string(json: &str, key: &str, default_val: &str) -> String {
        let Some(rest) = Self::find_json_key(json, key) else {
            return default_val.to_string();
        };
        if !rest.starts_with('"') {
            return default_val.to_string();
        }
        let after_quote = &rest[1..];
        if let Some(end_idx) = after_quote.find('"') {
            after_quote[..end_idx].to_string()
        } else {
            default_val.to_string()
        }
    }

    fn get_json_f64(json: &str, key: &str, default_val: f64) -> f64 {
        let Some(rest) = Self::find_json_key(json, key) else {
            return default_val;
        };
        let end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
            .unwrap_or(rest.len());
        rest[..end].parse::<f64>().unwrap_or(default_val)
    }

    fn get_json_u32(json: &str, key: &str, default_val: u32) -> u32 {
        let Some(rest) = Self::find_json_key(json, key) else {
            return default_val;
        };
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..end].parse::<u32>().unwrap_or(default_val)
    }

    fn get_json_bool(json: &str, key: &str, default_val: bool) -> bool {
        let Some(rest) = Self::find_json_key(json, key) else {
            return default_val;
        };
        if rest.len() >= 4 && rest[..4].eq_ignore_ascii_case("true") {
            return true;
        }
        if rest.len() >= 5 && rest[..5].eq_ignore_ascii_case("false") {
            return false;
        }
        default_val
    }

    fn get_json_string_array(json: &str, key: &str) -> Vec<String> {
        let mut result = Vec::new();
        let Some(rest) = Self::find_json_key(json, key) else {
            return result;
        };
        let Some(open_b) = rest.find('[') else {
            return result;
        };
        let Some(close_b) = rest[open_b..].find(']') else {
            return result;
        };
        let content = &rest[open_b + 1..open_b + close_b];
        let mut cur = content;
        while let Some(q1) = cur.find('"') {
            let after_q1 = &cur[q1 + 1..];
            let Some(q2) = after_q1.find('"') else { break };
            let raw_item = &after_q1[..q2];
            result.push(raw_item.replace("\\\\", "\\"));
            cur = &after_q1[q2 + 1..];
        }
        result
    }
}
