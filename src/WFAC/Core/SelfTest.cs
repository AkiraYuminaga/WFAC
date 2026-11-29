using System.Text;
using WFAC.Native;

namespace WFAC.Core
{
    /// <summary>
    /// 命令列自我測試：WFAC.exe --selftest &lt;輸出資料夾&gt; [水下影像 參考影像]
    /// 不開視窗，跑完整流程、消融實驗與比較方法，把結果影像和 report.txt 寫到輸出資料夾。
    /// 沒給影像時使用內建合成資料（附清晰原圖，可算 PSNR / SSIM）。
    /// </summary>
    public static class SelfTest
    {
        public static int Run(string outDir, string? inputPath, string? referencePath)
        {
            Directory.CreateDirectory(outDir);
            uint abi = WfacEngine.EnsureLoaded();
            var sb = new StringBuilder();
            sb.AppendLine($"WFAC self-test (Rust core ABI v{abi})");

            ImageF input, reference; ImageF? gt = null;
            if (inputPath == null)
            {
                (gt, input, reference) = WfacEngine.Synthetic(512, 384, 7);
                sb.AppendLine("Input: synthetic underwater scene 512x384 (with ground truth)");
            }
            else
            {
                if (referencePath == null) throw new ArgumentException("需要同時指定水下影像與參考影像");
                input = WfacEngine.ToRgb(ImageF.Load(inputPath, false, out _));
                reference = WfacEngine.ToRgb(ImageF.Load(referencePath, false, out _));
                sb.AppendLine($"Input: {Path.GetFileName(inputPath)} ({input.W}x{input.H}), reference: {Path.GetFileName(referencePath)}");
            }

            input.Save(Path.Combine(outDir, "00_input.png"));
            reference.Save(Path.Combine(outDir, "01_reference.png"));
            gt?.Save(Path.Combine(outDir, "02_ground_truth.png"));

            var s = WfacSettings.Defaults();
            var r = WfacEngine.Enhance(input, reference, s);
            int w = input.W, h = input.H;
            r.Corrected.Save(Path.Combine(outDir, "10_corrected.png"));
            ImageF.GrayMap(w, h, r.Attenuation).Save(Path.Combine(outDir, "11_attenuation.png"));
            ImageF.Heatmap(w, h, r.Illumination).Save(Path.Combine(outDir, "12_illumination.png"));
            ImageF.GrayMap(w, h, r.Weight).Save(Path.Combine(outDir, "13_weight.png"));
            r.Global.Save(Path.Combine(outDir, "14_global.png"));
            r.Local.Save(Path.Combine(outDir, "15_local.png"));
            ImageF.GrayMap(w, h, r.WaveletView).Save(Path.Combine(outDir, "16_wavelet.png"));
            r.Output.Save(Path.Combine(outDir, "20_wfac_output.png"));

            int k = 30;
            foreach (BaselineKind kind in Enum.GetValues<BaselineKind>())
                WfacEngine.Baseline(kind, input).Save(Path.Combine(outDir, $"{k++}_{kind}.png"));

            var variants = new (string File, Action<WfacSettings> Set)[]
            {
                ("40_wo_CTCC", x => x.UseColorCorrection = false),
                ("41_wo_GCIE", x => x.UseGlobalContrast = false),
                ("42_wo_LCIE", x => x.UseLocalContrast = false),
                ("43_wo_WDIF", x => x.UseWaveletFusion = false),
            };
            foreach (var (file, set) in variants)
            {
                var v = s.Clone(); set(v);
                WfacEngine.Enhance(input, reference, v).Output.Save(Path.Combine(outDir, file + ".png"));
            }

            var t = r.TimingsMs;
            sb.AppendLine($"Timings (ms): color={t[0]:F0}, global={t[1]:F0}, local={t[2]:F0}, fusion={t[3]:F0}, total={t[4]:F0}");
            sb.AppendLine(Form1.BuildReport(input, reference, gt, s));
            File.WriteAllText(Path.Combine(outDir, "report.txt"), sb.ToString());
            return 0;
        }
    }
}
