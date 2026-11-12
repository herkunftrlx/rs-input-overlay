# 🦀 rust-input-overlay — 144Hz Gaming Input & Real-Time CPS HUD

[![Rust](https://img.shields.io/badge/Language-100%25_Pure_Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows_10%2F11_x64-0078D6?logo=windows)](https://github.com/herkunftrlx)
[![Latency](https://img.shields.io/badge/Input_Lag-0.00ms_(Raw_Input)-brightgreen)]()
[![Dependencies](https://img.shields.io/badge/External_Crates-0_(Zero_Bloat)-blueviolet)]()

An ultra-lightweight (~285 KB), **zero-dependency**, **100% memory-safe Rust** gaming input overlay and real-time **Clicks-Per-Second (CPS)** HUD for Windows.

Engineered from scratch to replace heavy .NET/WPF overlays and eliminate `WH_MOUSE_LL` global hook lag. Uses direct Win32 `WM_INPUT` (`RIDEV_INPUTSINK`) hardware packets and a custom Signed Distance Field (SDF) software rasterizer backed by `UpdateLayeredWindow`.

---

## ✨ Key Engineering Highlights

- **⚡ Zero Input Lag (`0.00ms` Overhead):** Captures mouse clicks, wheel scrolling, and keystrokes asynchronously via `RegisterRawInputDevices` (`RIDEV_INPUTSINK`) paired with a lock-free `GetAsyncKeyState` hardware state watchdog. Never stalls the Windows input hook chain.
- **🎯 Pixel-Perfect 5-Row Left Keyboard + Contoured Gaming Mouse:**
  - **5 Keyboard Rows (Flush at `260.0 px`):**
    - Row 0: `ESC`, `1`, `2`, `3`, `4`, `5`
    - Row 1: `TAB`, `Q`, `W`, `E`, `R`, `T`
    - Row 2: `CAPS`, `A`, `S`, `D`, `F`, `G`
    - Row 3 (ANSI): `SHIFT` (`86 px`), `Z`, `X`, `C`, `V`
    - Row 3 (ISO): `SHIFT` (`48 px`), `<` (`34 px`), `Z`, `X`, `C`, `V`
    - Row 4: `CTRL`, `WIN`, `ALT`, `SPACE` (`116 px`)
  - **Contoured Gaming Mouse HUD (`132 × 182 px`):** Split `LMB` / `RMB` triggers, animated `Wheel` with scrolling tread notches, `DPI` center button, `Side1` (`Back`) & `Side2` (`Forward`) thumb buttons, and a Bezier palm contour arc.
- **🔥 Real-Time Sliding-Window CPS Counter:**
  - Tracks **Left CPS** and **Right CPS** in an exact `1000ms` rolling window + session **Peak CPS**.
  - **Thumb Button CPS Mapping:** Pressing `Side1` (`XBUTTON1`) also triggers `LMB` + Left CPS; pressing `Side2` (`XBUTTON2`) also triggers `RMB` + Right CPS.
- **🎨 6 Visual Styles & 6 Color Presets:**
  - **Styles:** `Gradient`, `Neon`, `Outline`, `Glass`, `Circuit`, `Pearl`
  - **Presets:** `Sunset` (`#FFB25B` → `#C079F2`), `Aurora`, `Ocean`, `Rose`, `Sakura 🌸`, `Cyber`
- **🖥️ Native Dark-Mode Settings UI & System Tray:**
  - Interactive 4-tab Settings dashboard with live HUD preview, sliders, and game/process whitelisting (`onlySelectedApps`).
  - Global hotkey **`Ctrl + Alt + F10`** to toggle HUD visibility at any time.
  - Full backward compatibility with `InputOverlayConfig.json` and legacy `Input Overlay.ini` (`COLORREF` decimal colors).

---

## 🚀 Quick Start

### Run or Install from Source
```powershell
cargo test
cargo build --release
# Optional: install globally into ~/.cargo/bin
cargo install --path .
```

### Controls & Shortcuts
- **`Ctrl + Alt + F10`** — Toggle Overlay HUD visibility anywhere
- **System Tray Icon** — Left-click to open Settings, Right-click for quick Presets, Drag Mode, or Exit
- **Drag Mode** — Toggle `"Move Overlay"` in Settings or Tray Menu to drag the HUD anywhere on screen (`ESC` or Right-Click locks it back into click-through mode)

---

*Crafted with 🦀 by **Deniz (`@herkunftrlx`)***
