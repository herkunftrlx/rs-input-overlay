<img width="883" height="677" alt="Ekran görüntüsü 2026-12-04 014222" src="https://github.com/user-attachments/assets/8cec812a-7849-4850-92b8-dc81fbf7a99f" />
<img width="1919" height="1079" alt="Ekran görüntüsü 2026-12-04 014228" src="https://github.com/user-attachments/assets/45e396c4-8ac8-416b-870c-010aeceacb38" />
<img width="1919" height="1079" alt="Ekran görüntüsü 2026-12-04 014237" src="https://github.com/user-attachments/assets/7b1c750b-d654-4fdf-a046-34c529df07a5" />
<img width="1919" height="1079" alt="Ekran görüntüsü 2026-12-04 014257" src="https://github.com/user-attachments/assets/0d4644cb-6f93-4207-8a75-360f8dabd6f7" />
<img width="885" height="685" alt="Ekran görüntüsü 2026-12-04 014316" src="https://github.com/user-attachments/assets/f8273e7b-acb0-45a5-88e5-dcc939f9fdc8" />
<img width="332" height="169" alt="Ekran görüntüsü 2026-12-04 014343" src="https://github.com/user-attachments/assets/280c6e43-2beb-4efc-a123-6dc2c7f730da" />
<img width="1919" height="1079" alt="Ekran görüntüsü 2026-12-04 014402" src="https://github.com/user-attachments/assets/4f6b84e3-7bfd-4a8f-9aae-ea29e4e89649" />
<img width="1919" height="1079" alt="Ekran görüntüsü 2026-12-04 014445" src="https://github.com/user-attachments/assets/8fc113db-83bb-4cde-8bd8-8ca779217721" />

# rust-input-overlay — 144 Hz Oyun Girdi Katmanı ve Canlı CPS Sayacı

[![Rust](https://img.shields.io/badge/Dil-%25100_Saf_Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows_10%2F11_x64-0078D6?logo=windows)](https://github.com/herkunftrlx/rs-input-overlay)
[![Latency](https://img.shields.io/badge/Giriş_Gecikmesi-0.00_ms_(Ham_Girdi)-brightgreen)](https://github.com/herkunftrlx/rs-input-overlay)
[![Dependencies](https://img.shields.io/badge/Harici_Paket-0_(Sıfır_Şişkinlik)-blueviolet)](https://github.com/herkunftrlx/rs-input-overlay)
[![License: MIT](https://img.shields.io/badge/Lisans-MIT-blue.svg)](LICENSE)

Windows için saf Rust ile sıfırdan yazılmış; **~285 KB**, **sıfır harici bağımlılığa** sahip, **%100 bellek güvenli** oyun klavye/fare katmanı ve gerçek zamanlı **Saniye Başına Tıklama (CPS)** göstergesi.
> RAM kullanımına baktım benim bilgisayarımda sadece 0,5MB olarak görünüyordu gerçekten o kadar az sadece birkaç MB ile birden fazla renk birden fazla seçenek ve istediğin boyutta yapabiliyorsun baya iyi. Bu projeye başladığımda İngilizce yapıp herkese sunmak vardı aklımda o yüzden her şey İngilizce görünüyor fakat vazgeçtim yakın zamanda her şeyi Türkçe yapmaya karar verdim bu yüzden daha sonraki güncellemelerde Türkçeye çekerim diye düşünüyorum. Şimdilik birazcık üstünden zaman geçsin.

Ağır .NET/WPF katmanlarının yerini almak ve `WH_MOUSE_LL` genel kanca (hook) gecikmesini tamamen ortadan kaldırmak için tasarlandı. Doğrudan Win32 `WM_INPUT` (`RIDEV_INPUTSINK`) donanım paketlerini ve `UpdateLayeredWindow` destekli özel bir Signed Distance Field (SDF) yazılım çizim motorunu kullanır; oyunlara DLL enjekte etmediğinden anti-cheat dostudur.

---

## Öne Çıkan Mühendislik Özellikleri

- ** Sıfır Giriş Gecikmesi (`0.00 ms` Ek Yük):** Fare tıklamalarını, tekerlek kaydırmalarını ve klavye basışlarını `RegisterRawInputDevices` (`RIDEV_INPUTSINK`) üzerinden eşzamansız yakalar ve kilitsiz `GetAsyncKeyState` donanım gözcüsüyle doğrular. Windows girdi zincirini asla kilitlemez.
- ** Piksel Kusursuzluğunda 5 Satırlı Sol Klavye + Ergonomik Oyuncu Faresi:**
  - **5 Klavye Satırı (`260.0 px` hizalı):**
    - Satır 0: `ESC`, `1`, `2`, `3`, `4`, `5`
    - Satır 1: `TAB`, `Q`, `W`, `E`, `R`, `T`
    - Satır 2: `CAPS`, `A`, `S`, `D`, `F`, `G`
    - Satır 3 (ANSI): `SHIFT` (`86 px`), `Z`, `X`, `C`, `V`
    - Satır 3 (ISO): `SHIFT` (`55 px`), `\` (`37 px`), `Z`, `X`, `C`, `V`
    - Satır 4: `CTRL`, `WIN`, `ALT`, `SPACE` (`126 px`)
  - **Oyuncu Faresi Katmanı:** Ayrılmış Sol (`LMB`) / Sağ (`RMB`) tıklamalar, hareketli tırtıklı `Tekerlek`, orta `DPI` düğmesi, `Side1` (Geri) & `Side2` (İleri) başparmak tuşları ve Bezier avuç içi kontur çizgisi.
- ** Gerçek Zamanlı Kayan Pencereli CPS Sayacı:**
  - Tam `1000 ms` kayan pencerede canlı **Sol CPS** ve **Sağ CPS** + oturum içi **En Yüksek CPS (Peak)** takibi yapar.
  - **Başparmak Tuşu CPS Eşlemesi:** `Side1` (`XBUTTON1`) basışı `LMB` + Sol CPS'i; `Side2` (`XBUTTON2`) basışı ise `RMB` + Sağ CPS'i tetikler.
- ** 6 Görsel Stil ve 6 Renk Ön Ayarı:**
  - **Stiller:** `Gradyan` (`Gradient`), `Neon`, `Çerçeve` (`Outline`), `Cam` (`Glass`), `Devre` (`Circuit`), `İnci` (`Pearl`)
  - **Renk Ön Ayarları:** `Gün Batımı` (`#FFB25B` → `#C079F2`), `Kuzey Işıkları`, `Okyanus`, `Gül`, `Sakura 🌸`, `Siber`
- ** Türkçe Koyu Mod Ayar Paneli ve Sistem Tepsisi:**
  - Canlı katman önizlemesi, kaydırıcılar ve oyun/uygulama beyaz listesi (`onlySelectedApps`) içeren 4 sekmeli etkileşimli kontrol paneli.
  - İstediğiniz zaman katmanı gizlemek/göstermek için genel kısayol: **`Ctrl + Alt + F10`**.
  - `InputOverlayConfig.json` ve eski `Input Overlay.ini` (`COLORREF` ondalık renkleri) ile tam geriye dönük uyumluluk.

---

## Hızlı Başlangıç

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

## Doğrulama (SHA-256 ve Derleme Kanıtı)

Her resmi Windows sürüm ikilisi, doğrudan bu deponun kaynak kodundan GitHub Actions (`windows-latest`) üzerinde derlenir; `SHA256SUMS.txt` dosyası ve kriptografik **GitHub Build Provenance Attestation** ile yayımlanır:

```powershell
# SHA256SUMS.txt veya GitHub Release tablosundaki değerle karşılaştırın
Get-FileHash .\rust-input-overlay.exe -Algorithm SHA256

# İsteğe bağlı: İkili dosyanın bu GitHub deposundan derlendiğini kriptografik olarak doğrulayın
gh attestation verify .\rust-input-overlay.exe --repo herkunftrlx/rs-input-overlay
```

---

## Lisans

[MIT Lisansı](LICENSE) altında lisanslanmıştır. Deniz (**`@herkunftrlx`**) tarafından 🦀 Rust ile geliştirildi.
