# WFAC：小波分解融合優勢對比的水下影像增強

**Underwater image enhancement via wavelet decomposition fusion of advantage contrast — Rust core + C# WinForms**

[![verify](https://github.com/AkiraYuminaga/WFAC/actions/workflows/verify.yml/badge.svg)](https://github.com/AkiraYuminaga/WFAC/actions/workflows/verify.yml)
![Rust](https://img.shields.io/badge/core-Rust-B7410E?logo=rust)
![C#](https://img.shields.io/badge/UI-C%23%20.NET%2010-512BD4?logo=dotnet)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-0078D6?logo=windows)

數位影像處理課程的期末專題，完整實作以下論文，並做成圖形介面程式：

> W. Zhang, Q. Liu, H. Lu, J. Wang, J. Liang, "Underwater Image Enhancement via Wavelet Decomposition Fusion of Advantage Contrast," *IEEE TCSVT*, vol. 35, no. 8, pp. 7807–7820, 2025. [doi:10.1109/TCSVT.2025.3545595](https://doi.org/10.1109/TCSVT.2025.3545595)

![處理流程](docs/fig_pipeline.png)

---

## 目錄

- [簡介](#簡介)
- [功能](#功能)
- [架構](#架構)
- [安全與驗證](#安全與驗證)
- [實驗結果](#實驗結果)
- [建置與執行](#建置與執行)
- [專案結構](#專案結構)
- [文件](#文件)

---

## 簡介

水下照片因為紅光被水吸收得最快，普遍偏藍綠；懸浮粒子散射光線，又讓影像對比低、細節模糊。WFAC 的處理分三段：

1. **色彩轉移補償**：參考一張色彩自然的照片，在 lαβ 色彩空間把它的色彩統計搬過來，修正色偏。
2. **雙路對比增強**：全域對比用光照圖當權重調整明暗；局部對比用積分圖算局部統計、放大細節。
3. **小波分解融合**：把兩路結果分解成不同頻帶，每個頻帶取絕對值較大的係數，再重建成一張圖。

這篇論文不是深度學習方法，不需要訓練資料或 GPU，因此本專題**依照論文公式完整實作**。核對公式時找到的錯誤與未交代之處，以及本實作的處理方式，都整理在[規格書第 3 節](docs/規格書.md#3-論文的錯誤與未交代之處以及本實作的處理)。

## 功能

- **完整流程**：色彩轉移補償 → 全域對比 ∥ 局部對比 → 小波融合，所有中間結果都會顯示
- **消融實驗**：CTCC、GCIE、LCIE、WDIF 四個模組可以單獨開關，一鍵重現論文 Table IV
- **比較方法**：Gray World、直方圖等化、CLAHE
- **評估指標**：論文使用的 AG、EI、IE；合成資料另外計算 PSNR、SSIM
- **合成測試資料**：依水下成像模型產生，附清晰原圖與參考影像
- **命令列自我測試**：不開視窗，自動跑完整實驗並輸出圖片和報告
- **批次評估**：一次評估整個資料夾，已用於 UIEB 890 張與 C60

![使用者介面](docs/ui_screenshot.png)

## 架構

```
C# WinForms 介面 (src/WFAC)  ──DllImport──►  Rust 核心 wfac_core.dll (core/)
  開檔、顯示、參數、報表                         色彩轉移、光照圖求解、局部對比、小波融合、指標
```

- **Rust 核心**：記憶體安全由編譯器保證，沒有任何外部套件。
- **C# 介面**：沿用課程環境，可以用 Visual Studio 設計工具編輯。
- **建置整合**：在 Visual Studio 按 F5 會自動執行 `cargo build`，並把 DLL 複製到輸出資料夾。

## 安全與驗證

| 項目 | 結果 |
|---|---|
| unsafe 程式碼 | 只允許出現在 `ffi.rs`，每個區塊都有 `SAFETY` 註解 |
| FFI 邊界 | 所有緩衝區都附長度並檢查；拒絕空指標、未對齊指標、NaN 與 ∞；Rust 內部 panic 不會讓 C# 當掉 |
| 單元測試 | 61 個，全部通過 |
| rustfmt、clippy | 格式檢查通過；clippy 零警告（`-D warnings`） |
| Miri | FFI 測試沒有偵測到未定義行為 |
| Kani | 6 個形式化證明全部成功（索引不越界、大小計算不溢位等） |
| AI 交叉審查 | GitHub Copilot 與 Google Antigravity 審查程式碼共提出 11 項、核對文件與程式碼提出 10 項，全部驗證後修正 |

每次推送或開 Pull Request，都會由 [GitHub Actions](.github/workflows/verify.yml) 自動執行格式檢查、clippy、測試（含最低支援版本 Rust 1.75）、Miri 與 Kani。

## 實驗結果

512×384 合成水下影像。介面中完整執行一次約 0.6 秒。

> 使用的是自製合成資料，不是論文的資料集，數字不能和論文直接比較。

| 方法 | AG↑ | EI↑ | IE↑ | PSNR↑ | SSIM↑ |
|---|---:|---:|---:|---:|---:|
| 輸入（未處理） | 2.840 | 19.174 | 6.308 | 12.40 | 0.8122 |
| Gray World | 3.146 | 20.452 | 6.401 | 14.48 | **0.8624** |
| 直方圖等化 (HE) | 8.494 | 58.605 | 6.726 | 10.78 | 0.4695 |
| CLAHE | 5.916 | 41.773 | 6.849 | 12.43 | 0.7257 |
| **WFAC** | **14.408** | **91.609** | **7.415** | **20.60** | 0.4843 |

![方法比較](docs/fig_comparison.png)

- 論文使用的 AG、EI、IE 三個指標，WFAC 都最高；消融實驗中完整模型也最高，與論文結論一致。
- PSNR 最高，代表色偏修正後最接近清晰原圖。
- SSIM 偏低，因為論文的局部對比規則會放大平坦區域的雜訊。這是論文方法本身的特性，詳細分析見[規格書 9.4 節](docs/規格書.md#94-討論)。

### 真實水下照片

另外用 4 張 NOAA 公有領域的真實水下照片測試（[來源](docs/results/real/SOURCES.md)）：

![真實水下影像比較](docs/fig_real.jpg)

- 四張照片的 AG、EI 都是 WFAC 最高，也只有 WFAC 把藍綠色偏大致去掉。
- 也看得到方法的限制：水面強光在色彩校正後會變粉紅，部分照片整體偏黃綠。原因是色彩轉移用整張圖的統計值對齊參考影像，分析見[規格書 9.5 節](docs/規格書.md#95-真實水下影像)。

### UIEB 資料集與論文對照

在論文使用的 [UIEB](https://li-chongyi.github.io/proj_benchmark.html) 資料集上，評估全部 890 張與 Challenging 60 張。WFAC 不需要訓練，論文也沒有切分資料集，所以不分訓練集、測試集。色彩轉移固定使用同一張外部參考影像，不使用 UIEB 的參考圖。UIEB 禁止再散布，repo 不包含其影像。

| UIEB 890 張 | AG↑ | IE↑ | EI↑ | PSNR↑ | SSIM↑ |
|---|---:|---:|---:|---:|---:|
| 論文 WFAC（Table II） | 14.362 | 7.705 | 132.903 | — | — |
| **本實作 WFAC** | 20.114 | 7.281 | 144.879 | 14.95 | 0.5985 |
| 本實作 CLAHE | 10.242 | 7.155 | 78.528 | 17.53 | 0.8184 |
| 輸入（未處理） | 5.525 | 6.786 | 42.317 | 17.36 | 0.7728 |

**重現了：**
- AG、EI、IE 都是完整模型最高，和論文的消融實驗（Table IV）一致。
- 在 AG、EI 上，拿掉 CTCC、LCIE、WDIF 後剩下的比例和論文只差 2–5 個百分點。例如拿掉 CTCC 後，AG 論文剩 42%、本實作剩 45%。

**沒有重現：**
- 本實作的局部對比比論文強很多：拿掉全域對比後 AG 仍有 98%，論文只剩 64%。
- 因此 AG 比論文高 40%，畫面也常過度增強。
- PSNR、SSIM 低於未處理的輸入，主因是用固定參考影像做全域色彩轉移。

最可能的原因是論文沒有公開局部對比的參數。完整分析見[規格書 9.6–9.7 節](docs/規格書.md#97-與論文結果的比較)。

## 建置與執行

### 環境需求

- Windows 10/11 x64
- Visual Studio 2026，含「**使用 C++ 的桌面開發**」工作負載
- .NET 10 SDK
- Rust 1.75 以上（[rustup.rs](https://rustup.rs)）

### 課程函式庫

本專案用課程提供的 iImage 函式庫讀取灰階 BMP。這些檔案**不隨 repo 發佈**，編譯前請放到 `src/WFAC/`：

```
iImage_x64.dll   iImage_x64.cs   iType.cs   iVision_x64.cs   iVisionErr.cs
```

### 執行

用 Visual Studio 開啟 `WFAC.slnx`，按 F5。

**建議操作流程：** 按「產生合成測試圖」→「▶ 執行 WFAC 增強」→「消融 + 全部比較」。

### 自我測試模式

不開視窗，自動跑完整實驗，把結果圖和 `report.txt` 輸出到指定資料夾：

```powershell
WFAC.exe --selftest <輸出資料夾> [水下影像 參考影像]
```

`WFAC.exe` 在 `src/WFAC/bin/<Debug 或 Release>/net10.0-windows/` 底下。

### 批次評估（UIEB）

先從 [UIEB 官方頁面](https://li-chongyi.github.io/proj_benchmark.html)下載資料集，放在 repo 根目錄的 `raw-890/`、`reference-890/`、`challenging-60/`。這些資料夾已列在 `.gitignore`，不會被上傳。接著執行：

```powershell
WFAC.exe --batch data\uieb_results\raw890 raw-890 docs\results\real\reference.jpg reference-890
WFAC.exe --batch data\uieb_results\c60 challenging-60 docs\results\real\reference.jpg
```

結果是 `per_image.csv` 和 `summary.txt`，說明見[規格書 10.4 節](docs/規格書.md#104-自我測試模式)。

### 只驗證 Rust 核心

```powershell
cd core
cargo test --release
cargo clippy --all-targets -- -D warnings
cargo run --release --example bench
```

## 專案結構

```
WFAC/
├─ WFAC.slnx
├─ core/                        Rust 核心（wfac_core.dll）
│  └─ src/
│     ├─ color_transfer.rs      ★ 色彩轉移補償（式 1–6）
│     ├─ global_contrast.rs     ★ 全域對比與光照圖求解（式 7–10）
│     ├─ local_contrast.rs      ★ 局部對比（式 11–14）
│     ├─ wavelet.rs             ★ 小波分解融合（式 15–23）
│     ├─ pipeline.rs            完整流程與消融開關
│     ├─ metrics.rs、baselines.rs、synthetic.rs
│     ├─ ffi.rs                 C ABI（唯一允許 unsafe）
│     └─ verification.rs        Kani 形式化證明
├─ src/WFAC/                    C# WinForms 介面
├─ docs/                        規格書、圖、實驗輸出
└─ .github/workflows/verify.yml 自動驗證
```

## 文件

- [規格書](docs/規格書.md)：論文分析、論文錯誤與處理、演算法規格、安全設計與驗證、介面說明、參數表、完整實驗結果與討論
