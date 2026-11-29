using System.Diagnostics;
using System.Text;
using WFAC.Core;
using WFAC.Native;

namespace WFAC
{
    public partial class Form1 : Form
    {
        private ImageF? _input;       // 要增強的水下影像
        private ImageF? _reference;   // 色彩轉移用的參考影像
        private ImageF? _gt;          // 合成資料才有的清晰原圖（可算 PSNR / SSIM）
        private WfacOutput? _last;    // 最近一次的 WFAC 結果
        private string _inputName = "input";
        private bool _busy;
        private bool _coreReady;

        public Form1()
        {
            InitializeComponent();
            cboBaseline.Items.AddRange(WfacEngine.BaselineNames);
            cboBaseline.SelectedIndex = 0;
            cboLowRule.SelectedIndex = 0;
        }

        // ============================================================ 啟動

        private void Form1_Load(object? sender, EventArgs e)
        {
            Log("WFAC — Underwater Image Enhancement via Wavelet Decomposition Fusion of Advantage Contrast");
            Log("W. Zhang, Q. Liu, H. Lu, J. Wang, J. Liang, IEEE TCSVT 35(8):7807–7820, 2025");
            Log(new string('-', 90));
            try
            {
                uint abi = WfacEngine.EnsureLoaded();
                ApplySettings(WfacSettings.Defaults());
                _coreReady = true;
                Log($"Rust 核心 wfac_core.dll 已載入（ABI v{abi}）。");
                Log("建議操作：『產生合成測試圖』→『▶ 執行 WFAC 增強』→『消融 + 全部比較』。");
            }
            catch (Exception ex)
            {
                Log("⚠ " + ex.Message);
                SetStatus("找不到 Rust 核心，無法執行演算法");
            }
            UpdateButtons();
        }

        // ============================================================ 檔案

        private void btnOpen_Click(object? sender, EventArgs e)
        {
            openFileDialog1.Title = "開啟水下影像";
            if (openFileDialog1.ShowDialog(this) != DialogResult.OK) return;
            try
            {
                _input = LoadImage(openFileDialog1.FileName, out string info);
                _inputName = Path.GetFileNameWithoutExtension(openFileDialog1.FileName);
                _gt = null;
                ClearResults();
                Show(picInput, _input.ToBitmap());
                Log($"輸入：{Path.GetFileName(openFileDialog1.FileName)}  {info}");
                if (_reference == null) Log("提醒：色彩轉移補償 (CTCC) 需要參考影像，請按『開啟參考影像』，或關閉 CTCC。");
            }
            catch (Exception ex) { Error(ex); }
            UpdateButtons();
        }

        private void btnOpenRef_Click(object? sender, EventArgs e)
        {
            openFileDialog1.Title = "開啟參考影像（色彩自然的照片）";
            if (openFileDialog1.ShowDialog(this) != DialogResult.OK) return;
            try
            {
                _reference = LoadImage(openFileDialog1.FileName, out string info);
                Show(picReference, _reference.ToBitmap());
                Log($"參考影像：{Path.GetFileName(openFileDialog1.FileName)}  {info}");
            }
            catch (Exception ex) { Error(ex); }
            UpdateButtons();
        }

        private ImageF LoadImage(string path, out string info)
        {
            var img = ImageF.Load(path, false, out string loader);
            int maxSide = (int)numMaxSide.Value;
            string resized = "";
            if (maxSide > 0 && Math.Max(img.W, img.H) > maxSide)
            {
                int ow = img.W, oh = img.H;
                img = img.Downscale(maxSide);
                resized = $"（由 {ow}×{oh} 縮小）";
            }
            img = WfacEngine.ToRgb(img);
            info = $"{img.W}×{img.H}{resized}，讀取方式：{loader}";
            return img;
        }

        private async void btnSynth_Click(object? sender, EventArgs e)
        {
            var set = await RunBusy("產生合成測試圖...", () => WfacEngine.Synthetic(512, 384, 7));
            if (set == default) return;
            (_gt, _input, _reference) = set;
            _inputName = "synthetic";
            ClearResults();
            Show(picInput, _input.ToBitmap());
            Show(picReference, _reference.ToBitmap());
            Log("合成測試圖 512×384：清晰場景經水下成像模型退化（紅光衰減最快、背景偏藍綠），另附一張獨立的參考影像。");
            Log($"退化輸入 vs 清晰原圖：{QualityText(_input)}");
            UpdateButtons();
        }

        // ============================================================ 執行

        private async void btnRun_Click(object? sender, EventArgs e)
        {
            if (_input == null) return;
            var s = ReadSettings();
            if (s.UseColorCorrection && _reference == null)
            {
                MessageBox.Show(this, "色彩轉移補償 (CTCC) 需要參考影像。\n請先開啟參考影像，或取消勾選 CTCC。", "缺少參考影像",
                                MessageBoxButtons.OK, MessageBoxIcon.Information);
                return;
            }
            var input = _input; var reference = _reference;
            var r = await RunBusy("執行 WFAC...", () => WfacEngine.Enhance(input, reference, s));
            if (r == null) return;
            _last = r;
            UpdateButtons();   // RunBusy 已在 _last 設定前更新過按鈕，這裡再更新一次讓「儲存」可按
            ShowResult(r);

            var t = r.TimingsMs;
            Log(new string('-', 90));
            Log($"模組：CTCC={On(s.UseColorCorrection)}  GCIE={On(s.UseGlobalContrast)}  LCIE={On(s.UseLocalContrast)}  WDIF={On(s.UseWaveletFusion)}");
            Log($"參數：τ={s.Tau:0.##}  σ_D={s.DetailSigma:0.#}  γ={s.Gamma:0.##}  μ={s.Mu:0.##}  k={s.Lambda:0.###}  r={s.LocalRadius}  " +
                $"α上限={s.AlphaLimit:0.#}/替代={s.AlphaFallback:0.#}  小波 {s.WaveletLevels} 層  低頻={(s.LowFrequencyRule == 0 ? "絕對值最大" : "平均")}");
            Log($"耗時 (ms)：色彩 {t[0]:F0}  全域 {t[1]:F0}  局部 {t[2]:F0}  融合 {t[3]:F0}  總計 {t[4]:F0}");
            Log($"輸入  {MetricsText(input)}");
            Log($"輸出  {MetricsText(r.Output)}");
            if (_gt != null) Log($"輸出 vs 清晰原圖：{QualityText(r.Output)}");
            SetStatus($"完成，耗時 {t[4]:F0} ms");
        }

        private void ShowResult(WfacOutput r)
        {
            int w = r.Output.W, h = r.Output.H;
            Show(picCorrected, r.Corrected.ToBitmap());
            Show(picIllumination, ImageF.Heatmap(w, h, r.Illumination));
            Show(picGlobal, r.Global.ToBitmap());
            Show(picLocal, r.Local.ToBitmap());
            Show(picWavelet, ImageF.GrayMap(w, h, r.WaveletView));
            Show(picOutput, r.Output.ToBitmap());
        }

        private async void btnBaseline_Click(object? sender, EventArgs e)
        {
            if (_input == null) return;
            var kind = (BaselineKind)cboBaseline.SelectedIndex;
            string name = WfacEngine.BaselineNames[(int)kind];
            var input = _input;
            var sw = Stopwatch.StartNew();
            var o = await RunBusy($"執行 {name}...", () => WfacEngine.Baseline(kind, input));
            if (o == null) return;
            Log($"{name,-16}{MetricsText(o)}{(_gt != null ? "  " + QualityText(o) : "")}  ({sw.ElapsedMilliseconds} ms)");
            ShowViewer(o.ToBitmap(), name);
        }

        private async void btnCompareAll_Click(object? sender, EventArgs e)
        {
            if (_input == null) return;
            var s = ReadSettings();
            if (_reference == null)
            {
                MessageBox.Show(this, "消融實驗包含色彩轉移補償，需要參考影像。", "缺少參考影像", MessageBoxButtons.OK, MessageBoxIcon.Information);
                return;
            }
            var input = _input; var reference = _reference; var gt = _gt;
            var report = await RunBusy("消融實驗與方法比較...", () => BuildReport(input, reference, gt, s));
            if (report == null) return;
            Log(report);
            SetStatus("消融與比較完成");
        }

        /// <summary>論文 Table IV（消融）與 Table I–III（方法比較）格式的報告。SelfTest 也共用這段。</summary>
        internal static string BuildReport(ImageF input, ImageF reference, ImageF? gt, WfacSettings s)
        {
            var sb = new StringBuilder();
            string header = $"{"",-20}{"AG↑",9}{"EI↑",10}{"IE↑",8}" + (gt != null ? $"{"PSNR↑",9}{"SSIM↑",9}" : "") + $"{"ms",8}";
            string Row(string name, ImageF img, double ms)
            {
                var m = WfacEngine.Metrics(img);
                string line = $"{name,-20}{m.Ag,9:F3}{m.Ei,10:F3}{m.Ie,8:F3}";
                if (gt != null) { var q = WfacEngine.Quality(img, gt); line += $"{q.Psnr,9:F2}{q.Ssim,9:F4}"; }
                return line + (ms >= 0 ? $"{ms,8:F0}" : $"{"—",8}");
            }

            sb.AppendLine(new string('=', 90));
            sb.AppendLine("消融實驗（對應論文 Table IV）");
            sb.AppendLine(header);
            var variants = new (string Name, Action<WfacSettings> Set)[]
            {
                ("-w/o CTCC", x => x.UseColorCorrection = false),
                ("-w/o GCIE", x => x.UseGlobalContrast = false),
                ("-w/o LCIE", x => x.UseLocalContrast = false),
                ("-w/o WDIF", x => x.UseWaveletFusion = false),
                ("WFAC (full model)", _ => { }),
            };
            WfacOutput? full = null;
            foreach (var (name, set) in variants)
            {
                var v = s.Clone();
                v.UseColorCorrection = v.UseGlobalContrast = v.UseLocalContrast = v.UseWaveletFusion = true;
                set(v);
                var r = WfacEngine.Enhance(input, reference, v);
                if (name.StartsWith("WFAC")) full = r;
                sb.AppendLine(Row(name, r.Output, r.TimingsMs[4]));
            }

            sb.AppendLine();
            sb.AppendLine("方法比較（對應論文 Table I–III；PCQI、CCF 未實作）");
            sb.AppendLine(header);
            sb.AppendLine(Row("輸入（未處理）", input, -1));
            foreach (BaselineKind k in Enum.GetValues<BaselineKind>())
            {
                var sw = Stopwatch.StartNew();
                var o = WfacEngine.Baseline(k, input);
                sb.AppendLine(Row(WfacEngine.BaselineNames[(int)k], o, sw.Elapsed.TotalMilliseconds));
            }
            sb.AppendLine(Row("WFAC（本實作）", full!.Output, full.TimingsMs[4]));
            sb.Append(new string('=', 90));
            return sb.ToString();
        }

        // ============================================================ 參數

        private WfacSettings ReadSettings()
        {
            var s = WfacSettings.Defaults();   // 介面沒有列出的參數（ε、迭代次數…）沿用核心預設值
            s.UseColorCorrection = chkCTCC.Checked;
            s.UseGlobalContrast = chkGCIE.Checked;
            s.UseLocalContrast = chkLCIE.Checked;
            s.UseWaveletFusion = chkWDIF.Checked;
            s.Tau = (float)numTau.Value;
            s.DetailSigma = (float)numDetailSigma.Value;
            s.AttenuationRadius = (int)numAttRadius.Value;
            s.Gamma = (float)numGamma.Value;
            s.Mu = (float)numMu.Value;
            s.Lambda = (float)numLambda.Value;
            s.LocalRadius = (int)numLocalRadius.Value;
            s.AlphaLimit = (float)numAlphaLimit.Value;
            s.AlphaFallback = (float)numAlphaFallback.Value;
            s.WaveletLevels = (int)numLevels.Value;
            s.LowFrequencyRule = cboLowRule.SelectedIndex;
            return s;
        }

        private void ApplySettings(WfacSettings s)
        {
            chkCTCC.Checked = s.UseColorCorrection;
            chkGCIE.Checked = s.UseGlobalContrast;
            chkLCIE.Checked = s.UseLocalContrast;
            chkWDIF.Checked = s.UseWaveletFusion;
            SetNum(numTau, s.Tau);
            SetNum(numDetailSigma, s.DetailSigma);
            SetNum(numAttRadius, s.AttenuationRadius);
            SetNum(numGamma, s.Gamma);
            SetNum(numMu, s.Mu);
            SetNum(numLambda, s.Lambda);
            SetNum(numLocalRadius, s.LocalRadius);
            SetNum(numAlphaLimit, s.AlphaLimit);
            SetNum(numAlphaFallback, s.AlphaFallback);
            SetNum(numLevels, s.WaveletLevels);
            cboLowRule.SelectedIndex = Math.Clamp(s.LowFrequencyRule, 0, 1);
        }

        private static void SetNum(NumericUpDown n, double v) =>
            n.Value = Math.Clamp((decimal)Math.Round(v, n.DecimalPlaces), n.Minimum, n.Maximum);

        private void btnReset_Click(object? sender, EventArgs e)
        {
            if (!_coreReady) return;
            ApplySettings(WfacSettings.Defaults());
            Log("參數已恢復為預設值。");
        }

        // ============================================================ 儲存

        private void btnSave_Click(object? sender, EventArgs e)
        {
            if (_last == null) return;
            folderBrowserDialog1.Description = "選擇儲存資料夾";
            if (folderBrowserDialog1.ShowDialog(this) != DialogResult.OK) return;
            try
            {
                string dir = folderBrowserDialog1.SelectedPath, b = _inputName;
                SaveAll(dir, b, _last);
                Log($"已儲存到 {dir}（{b}_*.png）");
            }
            catch (Exception ex) { Error(ex); }
        }

        internal static void SaveAll(string dir, string b, WfacOutput r)
        {
            int w = r.Output.W, h = r.Output.H;
            r.Output.Save(Path.Combine(dir, $"{b}_wfac.png"));
            r.Corrected.Save(Path.Combine(dir, $"{b}_corrected.png"));
            r.Global.Save(Path.Combine(dir, $"{b}_global.png"));
            r.Local.Save(Path.Combine(dir, $"{b}_local.png"));
            ImageF.Heatmap(w, h, r.Illumination).Save(Path.Combine(dir, $"{b}_illumination.png"));
            ImageF.GrayMap(w, h, r.Attenuation).Save(Path.Combine(dir, $"{b}_attenuation.png"));
            ImageF.GrayMap(w, h, r.WaveletView).Save(Path.Combine(dir, $"{b}_wavelet.png"));
        }

        // ============================================================ 工具

        private static string On(bool b) => b ? "開" : "關";

        private static string MetricsText(ImageF img)
        {
            var m = WfacEngine.Metrics(img);
            return $"AG {m.Ag,7:F3}   EI {m.Ei,8:F3}   IE {m.Ie,6:F3}";
        }

        private string QualityText(ImageF img)
        {
            if (_gt == null) return "";
            var q = WfacEngine.Quality(img, _gt);
            return $"PSNR {q.Psnr:F2} dB   SSIM {q.Ssim:F4}";
        }

        private async Task<T?> RunBusy<T>(string status, Func<T> work)
        {
            if (_busy) return default;
            _busy = true;
            UpdateButtons();
            SetStatus(status);
            progressBar.Visible = true;
            try
            {
                return await Task.Run(work);
            }
            catch (Exception ex)
            {
                Error(ex);
                return default;
            }
            finally
            {
                progressBar.Visible = false;
                _busy = false;
                UpdateButtons();
            }
        }

        private void UpdateButtons()
        {
            bool idle = !_busy && _coreReady;
            btnSynth.Enabled = idle;
            btnRun.Enabled = idle && _input != null;
            btnBaseline.Enabled = idle && _input != null;
            btnCompareAll.Enabled = idle && _input != null && _reference != null;
            btnSave.Enabled = !_busy && _last != null;
            btnReset.Enabled = idle;
            btnOpen.Enabled = btnOpenRef.Enabled = !_busy;
        }

        private void ClearResults()
        {
            _last = null;
            foreach (var p in new[] { picCorrected, picIllumination, picGlobal, picLocal, picWavelet, picOutput }) Show(p, null);
        }

        private static void Show(PictureBox box, Image? img)
        {
            var old = box.Image;
            box.Image = img;
            old?.Dispose();
        }

        private void Log(string msg)
        {
            txtLog.AppendText(msg.Replace("\n", Environment.NewLine) + Environment.NewLine);
        }

        private void SetStatus(string msg) => lblStatus.Text = msg;

        private void Error(Exception ex)
        {
            Log("錯誤：" + ex.Message);
            SetStatus("發生錯誤");
            MessageBox.Show(this, ex.Message, "錯誤", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }

        private void pic_DoubleClick(object? sender, EventArgs e)
        {
            if (sender is PictureBox { Image: not null } p)
                ShowViewer(new Bitmap(p.Image), (p.Parent as GroupBox)?.Text ?? "檢視");
        }

        /// <summary>以原尺寸開新視窗檢視（可捲動）。</summary>
        private void ShowViewer(Bitmap bmp, string title)
        {
            var f = new Form { Text = title, Size = new Size(Math.Min(bmp.Width + 40, 1400), Math.Min(bmp.Height + 60, 950)), StartPosition = FormStartPosition.CenterParent };
            var panel = new Panel { Dock = DockStyle.Fill, AutoScroll = true, BackColor = Color.FromArgb(32, 32, 32) };
            panel.Controls.Add(new PictureBox { Image = bmp, SizeMode = PictureBoxSizeMode.AutoSize });
            f.Controls.Add(panel);
            f.FormClosed += (_, _) => bmp.Dispose();
            f.Show(this);
        }

        /// <summary>命令列 --uishot：產生合成圖、執行一次，再把整個視窗截圖存檔（用來檢查介面排版）。</summary>
        internal async Task UiShotAsync(string path)
        {
            if (_coreReady)
            {
                btnSynth_Click(this, EventArgs.Empty);
                while (_busy || _input == null) await Task.Delay(50);
                btnRun_Click(this, EventArgs.Empty);
                await Task.Delay(100);
                while (_busy) await Task.Delay(50);
            }
            await Task.Delay(300);
            using var bmp = new Bitmap(Width, Height);
            DrawToBitmap(bmp, new Rectangle(0, 0, Width, Height));
            bmp.Save(path, System.Drawing.Imaging.ImageFormat.Png);
        }
    }
}
