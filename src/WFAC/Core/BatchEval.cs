using System.Collections.Concurrent;
using System.Diagnostics;
using System.Globalization;
using System.Text;
using WFAC.Native;

namespace WFAC.Core
{
    /// <summary>
    /// 命令列批次評估：WFAC.exe --batch &lt;輸出資料夾&gt; &lt;水下影像資料夾&gt; &lt;參考影像&gt; [清晰參考圖資料夾]
    /// 對資料夾內每張影像執行 WFAC 完整模型、4 個消融設定與 3 個比較方法，
    /// 計算 AG、EI、IE；若給了清晰參考圖資料夾（檔名相同），另外計算 PSNR、SSIM。
    /// 輸出 per_image.csv（每張影像每個方法一列）與 summary.txt（平均值與勝出次數）。
    /// 色彩轉移的參考影像對所有影像固定使用同一張，不使用資料集的清晰參考圖，避免資料外洩。
    /// </summary>
    public static class BatchEval
    {
        private static readonly string[] Extensions = { ".png", ".jpg", ".jpeg", ".bmp", ".tif", ".tiff" };

        /// <summary>方法名稱，順序即報表順序。</summary>
        public static readonly string[] Methods =
        {
            "輸入（未處理）", "Gray World", "直方圖等化 (HE)", "CLAHE",
            "-w/o CTCC", "-w/o GCIE", "-w/o LCIE", "-w/o WDIF", "WFAC（完整）",
        };

        private sealed record Row(string Image, string Method, double Ag, double Ei, double Ie, double Psnr, double Ssim, double Ms);

        public static int Run(string outDir, string rawDir, string referencePath, string? gtDir)
        {
            Directory.CreateDirectory(outDir);
            uint abi = WfacEngine.EnsureLoaded();
            var files = Directory.EnumerateFiles(rawDir)
                .Where(f => Extensions.Contains(Path.GetExtension(f).ToLowerInvariant()))
                .OrderBy(f => Path.GetFileName(f), StringComparer.Ordinal)
                .ToArray();
            if (files.Length == 0) throw new ArgumentException($"資料夾內沒有影像：{rawDir}");

            var reference = WfacEngine.ToRgb(ImageF.Load(referencePath, false, out _));
            var defaults = WfacSettings.Defaults();
            var variants = new (string Name, Action<WfacSettings> Set)[]
            {
                ("-w/o CTCC", x => x.UseColorCorrection = false),
                ("-w/o GCIE", x => x.UseGlobalContrast = false),
                ("-w/o LCIE", x => x.UseLocalContrast = false),
                ("-w/o WDIF", x => x.UseWaveletFusion = false),
            };

            // 均勻抽 12 張存結果圖，供本機製作比較圖（資料集禁止再散布，這些圖不進 repo）
            string sampleDir = Path.Combine(outDir, "samples");
            Directory.CreateDirectory(sampleDir);
            int step = Math.Max(1, files.Length / 12);

            var rows = new ConcurrentBag<Row>();
            var errors = new ConcurrentBag<string>();
            int done = 0;
            var clock = Stopwatch.StartNew();
            var progressPath = Path.Combine(outDir, "progress.txt");

            Parallel.ForEach(Enumerable.Range(0, files.Length),
                new ParallelOptions { MaxDegreeOfParallelism = Math.Max(1, Environment.ProcessorCount / 2) },
                idx =>
                {
                    string file = files[idx];
                    string name = Path.GetFileName(file);
                    try
                    {
                        var input = WfacEngine.ToRgb(ImageF.Load(file, false, out _));
                        ImageF? gt = null;
                        if (gtDir != null)
                        {
                            string g = Path.Combine(gtDir, name);
                            if (!File.Exists(g)) throw new FileNotFoundException("找不到對應的清晰參考圖", g);
                            gt = WfacEngine.ToRgb(ImageF.Load(g, false, out _));
                            if (gt.W != input.W || gt.H != input.H) throw new InvalidDataException("清晰參考圖尺寸與原圖不同");
                        }

                        // 先收在本地，整張影像所有方法都成功才加入結果，避免部分結果混進平均值
                        var local = new List<Row>(Methods.Length);
                        void Add(string method, ImageF img, double ms)
                        {
                            var m = WfacEngine.Metrics(img);
                            double psnr = double.NaN, ssim = double.NaN;
                            if (gt != null) (psnr, ssim) = WfacEngine.Quality(img, gt);
                            local.Add(new Row(name, method, m.Ag, m.Ei, m.Ie, psnr, ssim, ms));
                        }

                        bool save = idx % step == 0;
                        string stem = Path.GetFileNameWithoutExtension(name);
                        Add(Methods[0], input, 0);
                        if (save) input.Save(Path.Combine(sampleDir, $"{stem}_0_input.jpg"));

                        int k = 1;
                        foreach (BaselineKind kind in Enum.GetValues<BaselineKind>())
                        {
                            var sw = Stopwatch.StartNew();
                            var b = WfacEngine.Baseline(kind, input);
                            Add(Methods[k], b, sw.Elapsed.TotalMilliseconds);
                            if (save) b.Save(Path.Combine(sampleDir, $"{stem}_{k}_{kind}.jpg"));
                            k++;
                        }
                        foreach (var (vname, set) in variants)
                        {
                            var v = defaults.Clone(); set(v);
                            var sw = Stopwatch.StartNew();
                            var r = WfacEngine.Enhance(input, reference, v);
                            Add(vname, r.Output, sw.Elapsed.TotalMilliseconds);
                        }
                        var swFull = Stopwatch.StartNew();
                        var full = WfacEngine.Enhance(input, reference, defaults);
                        Add(Methods[8], full.Output, swFull.Elapsed.TotalMilliseconds);
                        if (save)
                        {
                            full.Output.Save(Path.Combine(sampleDir, $"{stem}_8_wfac.jpg"));
                            gt?.Save(Path.Combine(sampleDir, $"{stem}_9_reference.jpg"));
                        }
                        foreach (var row in local) rows.Add(row);
                    }
                    catch (Exception ex)
                    {
                        errors.Add($"{name}: {ex.GetType().Name}: {ex.Message}");
                    }

                    int d = Interlocked.Increment(ref done);
                    if (d % 10 == 0 || d == files.Length)
                    {
                        lock (errors)
                            File.WriteAllText(progressPath,
                                $"{d}/{files.Length} 張，經過 {clock.Elapsed:hh\\:mm\\:ss}，錯誤 {errors.Count}\n");
                    }
                });

            var all = rows.OrderBy(r => r.Image, StringComparer.Ordinal)
                          .ThenBy(r => Array.IndexOf(Methods, r.Method)).ToList();
            WriteCsv(Path.Combine(outDir, "per_image.csv"), all);

            var sb = new StringBuilder();
            sb.AppendLine($"WFAC batch evaluation (Rust core ABI v{abi})");
            sb.AppendLine($"影像資料夾：{rawDir}（{files.Length} 張，成功 {all.Select(r => r.Image).Distinct().Count()} 張）");
            sb.AppendLine($"色彩轉移參考影像（所有影像共用）：{Path.GetFileName(referencePath)}");
            sb.AppendLine($"清晰參考圖：{(gtDir ?? "無（只計算無參考指標）")}");
            sb.AppendLine($"總耗時：{clock.Elapsed:hh\\:mm\\:ss}（{Math.Max(1, Environment.ProcessorCount / 2)} 個執行緒平行）");
            sb.AppendLine();
            sb.Append(Summarize(all, gtDir != null));
            if (!errors.IsEmpty)
            {
                sb.AppendLine();
                sb.AppendLine($"錯誤 {errors.Count} 張：");
                foreach (var e in errors.OrderBy(x => x, StringComparer.Ordinal)) sb.AppendLine("  " + e);
            }
            File.WriteAllText(Path.Combine(outDir, "summary.txt"), sb.ToString());
            return errors.IsEmpty ? 0 : 2;
        }

        private static void WriteCsv(string path, List<Row> rows)
        {
            var inv = CultureInfo.InvariantCulture;
            var sb = new StringBuilder("image,method,ag,ei,ie,psnr,ssim,ms\n");
            foreach (var r in rows)
                sb.AppendLine(string.Join(",", Quote(r.Image), Quote(r.Method),
                    r.Ag.ToString("F4", inv), r.Ei.ToString("F4", inv), r.Ie.ToString("F4", inv),
                    double.IsNaN(r.Psnr) ? "" : r.Psnr.ToString("F4", inv),
                    double.IsNaN(r.Ssim) ? "" : r.Ssim.ToString("F5", inv),
                    r.Ms.ToString("F1", inv)));
            File.WriteAllText(path, sb.ToString(), new UTF8Encoding(true));
        }

        /// <summary>CSV 欄位加引號，內部的引號重複一次（RFC 4180）。</summary>
        private static string Quote(string s) => "\"" + s.Replace("\"", "\"\"") + "\"";

        /// <summary>每個方法的平均值，以及 WFAC 完整模型在各指標「贏過所有比較方法」的張數。</summary>
        private static string Summarize(List<Row> rows, bool hasGt)
        {
            var sb = new StringBuilder();
            var metrics = new List<(string Name, Func<Row, double> Get)>
            {
                ("AG↑", r => r.Ag), ("EI↑", r => r.Ei), ("IE↑", r => r.Ie),
            };
            if (hasGt) { metrics.Add(("PSNR↑", r => r.Psnr)); metrics.Add(("SSIM↑", r => r.Ssim)); }

            sb.AppendLine("各方法平均值（括號內為標準差）");
            sb.Append($"{"方法",-16}");
            foreach (var m in metrics) sb.Append($"{m.Name,22}");
            sb.AppendLine();
            foreach (string method in Methods)
            {
                var sel = rows.Where(r => r.Method == method).ToList();
                if (sel.Count == 0) continue;
                sb.Append($"{method,-16}");
                foreach (var m in metrics)
                {
                    var v = sel.Select(m.Get).ToArray();
                    double mean = v.Average();
                    double sd = Math.Sqrt(v.Select(x => (x - mean) * (x - mean)).Average());
                    sb.Append($"{$"{mean:F4} ({sd:F3})",22}");
                }
                sb.AppendLine();
            }

            sb.AppendLine();
            sb.AppendLine("WFAC（完整）在每張影像上贏過「輸入、Gray World、HE、CLAHE」全部的張數");
            var byImage = rows.GroupBy(r => r.Image).ToList();
            string[] rivals = { Methods[0], Methods[1], Methods[2], Methods[3] };
            foreach (var m in metrics)
            {
                int wins = 0, total = 0;
                foreach (var g in byImage)
                {
                    var full = g.FirstOrDefault(r => r.Method == Methods[8]);
                    var others = g.Where(r => rivals.Contains(r.Method)).ToList();
                    if (full == null || others.Count != rivals.Length) continue;
                    total++;
                    if (others.All(o => m.Get(full) > m.Get(o))) wins++;
                }
                sb.AppendLine($"  {m.Name,-6} {wins}/{total}（{100.0 * wins / Math.Max(1, total):F1}%）");
            }
            return sb.ToString();
        }
    }
}
