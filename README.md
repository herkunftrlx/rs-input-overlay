# 🦀 rust-input-overlay — 144 Hz Oyun Girdi Katmanı ve Canlı CPS Sayacı

[![Rust](https://img.shields.io/badge/Dil-%25100_Saf_Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows_10%2F11_x64-0078D6?logo=windows)](https://github.com/herkunftrlx/rs-input-overlay)
[![Latency](https://img.shields.io/badge/Giriş_Gecikmesi-0.00_ms_(Ham_Girdi)-brightgreen)](https://github.com/herkunftrlx/rs-input-overlay)
[![Dependencies](https://img.shields.io/badge/Harici_Paket-0_(Sıfır_Şişkinlik)-blueviolet)](https://github.com/herkunftrlx/rs-input-overlay)
[![License: MIT](https://img.shields.io/badge/Lisans-MIT-blue.svg)](LICENSE)

Windows için saf Rust ile sıfırdan yazılmış; **~285 KB**, **sıfır harici bağımlılığa** sahip, **%100 bellek güvenli** oyun klavye/fare katmanı ve gerçek zamanlı **Saniye Başına Tıklama (CPS)** göstergesi.

Ağır .NET/WPF katmanlarının yerini almak ve `WH_MOUSE_LL` genel kanca (hook) gecikmesini tamamen ortadan kaldırmak için tasarlandı. Doğrudan Win32 `WM_INPUT` (`RIDEV_INPUTSINK`) donanım paketlerini ve `UpdateLayeredWindow` destekli özel bir Signed Distance Field (SDF) yazılım çizim motorunu kullanır; oyunlara DLL enjekte etmediğinden anti-cheat dostudur.

---

## ✨ Öne Çıkan Mühendislik Özellikleri

- **⚡ Sıfır Giriş Gecikmesi (`0.00 ms` Ek Yük):** Fare tıklamalarını, tekerlek kaydırmalarını ve klavye basışlarını `RegisterRawInputDevices` (`RIDEV_INPUTSINK`) üzerinden eşzamansız yakalar ve kilitsiz `GetAsyncKeyState` donanım gözcüsüyle doğrular. Windows girdi zincirini asla kilitlemez.
- **🎯 Piksel Kusursuzluğunda 5 Satırlı Sol Klavye + Ergonomik Oyuncu Faresi:**
  - **5 Klavye Satırı (`260.0 px` hizalı):**
    - Satır 0: `ESC`, `1`, `2`, `3`, `4`, `5`
    - Satır 1: `TAB`, `Q`, `W`, `E`, `R`, `T`
    - Satır 2: `CAPS`, `A`, `S`, `D`, `F`, `G`
    - Satır 3 (ANSI): `SHIFT` (`86 px`), `Z`, `X`, `C`, `V`
    - Satır 3 (ISO): `SHIFT` (`55 px`), `\` (`37 px`), `Z`, `X`, `C`, `V`
    - Satır 4: `CTRL`, `WIN`, `ALT`, `SPACE` (`126 px`)
  - **Oyuncu Faresi Katmanı:** Ayrılmış Sol (`LMB`) / Sağ (`RMB`) tıklamalar, hareketli tırtıklı `Tekerlek`, orta `DPI` düğmesi, `Side1` (Geri) & `Side2` (İleri) başparmak tuşları ve Bezier avuç içi kontur çizgisi.
- **🔥 Gerçek Zamanlı Kayan Pencereli CPS Sayacı:**
  - Tam `1000 ms` kayan pencerede canlı **Sol CPS** ve **Sağ CPS** + oturum içi **En Yüksek CPS (Peak)** takibi yapar.
  - **Başparmak Tuşu CPS Eşlemesi:** `Side1` (`XBUTTON1`) basışı `LMB` + Sol CPS'i; `Side2` (`XBUTTON2`) basışı ise `RMB` + Sağ CPS'i tetikler.
- **🎨 6 Görsel Stil ve 6 Renk Ön Ayarı:**
  - **Stiller:** `Gradyan` (`Gradient`), `Neon`, `Çerçeve` (`Outline`), `Cam` (`Glass`), `Devre` (`Circuit`), `İnci` (`Pearl`)
  - **Renk Ön Ayarları:** `Gün Batımı` (`#FFB25B` → `#C079F2`), `Kuzey Işıkları`, `Okyanus`, `Gül`, `Sakura 🌸`, `Siber`
- **🖥️ Türkçe Koyu Mod Ayar Paneli ve Sistem Tepsisi:**
  - Canlı katman önizlemesi, kaydırıcılar ve oyun/uygulama beyaz listesi (`onlySelectedApps`) içeren 4 sekmeli etkileşimli kontrol paneli.
  - İstediğiniz zaman katmanı gizlemek/göstermek için genel kısayol: **`Ctrl + Alt + F10`**.
  - `InputOverlayConfig.json` ve eski `Input Overlay.ini` (`COLORREF` ondalık renkleri) ile tam geriye dönük uyumluluk.

---

## 🚀 Hızlı Başlangıç

### Seçenek 1: Taşınabilir İkili (Portable)
[**Releases**](https://github.com/herkunftrlx/rs-input-overlay/releases) sayfasından güncel `rust-input-overlay.exe` (veya `rust-input-overlay-windows-x64.zip`) dosyasını indirin ve çift tıklayarak çalıştırın.

### Seçenek 2: Kaynak Koddan Derleme veya Kurulum
```powershell
cargo test
cargo build --release
# İsteğe bağlı: ~/.cargo/bin içine genel olarak kurun
cargo install --path .
```

### Kontroller ve Kısayollar
- **`Ctrl + Alt + F10`** — Katman görünürlüğünü her yerden aç / kapat
- **Sistem Tepsisi Simgesi** — Sol tık ile Ayarları aç, Sağ tık ile hızlı Renk Ön Ayarları, Taşıma Modu veya Çıkış menüsünü aç
- **Taşıma Modu** — Ayarlardan veya tepsi menüsünden `"Katmanı Taşı"` seçeneğini açıp HUD'u ekranda sürükleyin (`Sağ Tık` veya ayardan kilitleme ile tıklama geçiren moda geri döner)

---

## 🔐 Doğrulama (SHA-256 ve Derleme Kanıtı)

Her resmi Windows sürüm ikilisi, doğrudan bu deponun kaynak kodundan GitHub Actions (`windows-latest`) üzerinde derlenir; `SHA256SUMS.txt` dosyası ve kriptografik **GitHub Build Provenance Attestation** ile yayımlanır:

```powershell
# SHA256SUMS.txt veya GitHub Release tablosundaki değerle karşılaştırın
Get-FileHash .\rust-input-overlay.exe -Algorithm SHA256

# İsteğe bağlı: İkili dosyanın bu GitHub deposundan derlendiğini kriptografik olarak doğrulayın
gh attestation verify .\rust-input-overlay.exe --repo herkunftrlx/rs-input-overlay
```

---

## 📜 Lisans

[MIT Lisansı](LICENSE) altında lisanslanmıştır. Deniz (**`@herkunftrlx`**) tarafından 🦀 Rust ile geliştirildi.
