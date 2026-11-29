using System.Runtime.InteropServices;
using WFAC.Core;

namespace WFAC.Native
{
    /// <summary>WFAC 的所有參數（對應論文各節）。預設值由 Rust 核心提供，C# 端不另外寫一份。</summary>
    public sealed class WfacSettings
    {
        // 模組開關（論文 Table IV 的消融項目）
        public bool UseColorCorrection { get; set; } = true;   // CTCC
        public bool UseGlobalContrast { get; set; } = true;    // GCIE
        public bool UseLocalContrast { get; set; } = true;     // LCIE
        public bool UseWaveletFusion { get; set; } = true;     // WDIF

        // III-B 色彩轉移補償
        public float Tau { get; set; }
        public float DetailSigma { get; set; }
        public int AttenuationRadius { get; set; }

        // III-C-1 全域對比
        public float Gamma { get; set; }
        public float Mu { get; set; }
        public float Lambda { get; set; }
        public float Sigma { get; set; }
        public float Epsilon { get; set; }
        public int IrlsIterations { get; set; }
        public int CgMaxIterations { get; set; }
        public float CgTolerance { get; set; }

        // III-C-2 局部對比
        public int LocalRadius { get; set; }
        public float AlphaLimit { get; set; }
        public float AlphaFallback { get; set; }

        // III-D 小波融合
        public int WaveletLevels { get; set; }
        /// <summary>0 = 絕對值最大（論文），1 = 平均。</summary>
        public int LowFrequencyRule { get; set; }

        public WfacSettings Clone() => (WfacSettings)MemberwiseClone();

        /// <summary>向 Rust 核心取得預設參數。</summary>
        public static WfacSettings Defaults()
        {
            WfacEngine.Check(WfacNative.wfac_default_params(out var p));
            return FromNative(p);
        }

        internal static WfacSettings FromNative(WfacNative.Params p) => new()
        {
            UseColorCorrection = p.UseColorCorrection != 0,
            UseGlobalContrast = p.UseGlobalContrast != 0,
            UseLocalContrast = p.UseLocalContrast != 0,
            UseWaveletFusion = p.UseWaveletFusion != 0,
            Tau = p.Tau, DetailSigma = p.DetailSigma, AttenuationRadius = p.AttenuationRadius,
            Gamma = p.Gamma, Mu = p.Mu, Lambda = p.Lambda, Sigma = p.Sigma, Epsilon = p.Epsilon,
            IrlsIterations = p.IrlsIterations, CgMaxIterations = p.CgMaxIterations, CgTolerance = p.CgTolerance,
            LocalRadius = p.LocalRadius, AlphaLimit = p.AlphaLimit, AlphaFallback = p.AlphaFallback,
            WaveletLevels = p.WaveletLevels, LowFrequencyRule = p.LowFrequencyRule,
        };

        internal WfacNative.Params ToNative() => new()
        {
            UseColorCorrection = UseColorCorrection ? 1 : 0,
            UseGlobalContrast = UseGlobalContrast ? 1 : 0,
            UseLocalContrast = UseLocalContrast ? 1 : 0,
            UseWaveletFusion = UseWaveletFusion ? 1 : 0,
            Tau = Tau, DetailSigma = DetailSigma, AttenuationRadius = AttenuationRadius,
            Gamma = Gamma, Mu = Mu, Lambda = Lambda, Sigma = Sigma, Epsilon = Epsilon,
            IrlsIterations = IrlsIterations, CgMaxIterations = CgMaxIterations, CgTolerance = CgTolerance,
            LocalRadius = LocalRadius, AlphaLimit = AlphaLimit, AlphaFallback = AlphaFallback,
            WaveletLevels = WaveletLevels, LowFrequencyRule = LowFrequencyRule,
        };
    }

    /// <summary>WFAC 一次執行的所有中間結果。</summary>
    public sealed class WfacOutput
    {
        public required ImageF Output { get; init; }
        public required ImageF Corrected { get; init; }
        public required ImageF Global { get; init; }
        public required ImageF Local { get; init; }
        public required float[] Attenuation { get; init; }
        public required float[] Illumination { get; init; }
        public required float[] Weight { get; init; }
        public required float[] WaveletView { get; init; }
        /// <summary>色彩、全域、局部、融合、總計（毫秒）。</summary>
        public required double[] TimingsMs { get; init; }
    }

    public enum BaselineKind { GrayWorld = 0, HistogramEqualization = 1, Clahe = 2 }

    public readonly record struct QualityMetrics(double Ag, double Ei, double Ie);

    /// <summary>
    /// Rust 核心的安全包裝：負責把 ImageF 轉成平面陣列、固定 (pin) 記憶體、檢查回傳碼。
    /// 其他 C# 程式只透過這個類別呼叫核心，不直接碰 WfacNative。
    /// </summary>
    public static class WfacEngine
    {
        public static readonly string[] BaselineNames = { "Gray World", "直方圖等化 (HE)", "CLAHE" };

        /// <summary>確認 DLL 存在且 ABI 版本相符，回傳版本號；失敗時丟出說明清楚的例外。</summary>
        public static uint EnsureLoaded()
        {
            uint v;
            try { v = WfacNative.wfac_abi_version(); }
            catch (DllNotFoundException ex)
            {
                throw new InvalidOperationException(
                    "找不到 wfac_core.dll（Rust 核心）。請先安裝 Rust 與 Visual Studio「使用 C++ 的桌面開發」，再重新建置。", ex);
            }
            if (v != WfacNative.ExpectedAbiVersion)
                throw new InvalidOperationException($"wfac_core.dll 版本不符：DLL 為 {v}，程式需要 {WfacNative.ExpectedAbiVersion}。請重新建置。");
            return v;
        }

        internal static void Check(int code)
        {
            if (code == 0) return;
            string msg = Marshal.PtrToStringAnsi(WfacNative.wfac_error_message(code)) ?? "unknown";
            throw new InvalidOperationException($"Rust 核心回傳錯誤 {code}：{msg}");
        }

        public static WfacOutput Enhance(ImageF raw, ImageF? reference, WfacSettings s)
        {
            raw = ToRgb(raw);
            int w = raw.W, h = raw.H, n = w * h;
            var input = Pack(raw);
            var refData = reference != null ? Pack(ToRgb(reference)) : null;
            float[] output = new float[3 * n], corrected = new float[3 * n], global = new float[3 * n], local = new float[3 * n];
            float[] attenuation = new float[n], illumination = new float[n], weight = new float[n], view = new float[n];

            using var pins = new PinScope();
            var p = s.ToNative();
            var o = new WfacNative.Outputs
            {
                Output = pins.Out(output), Corrected = pins.Out(corrected), Global = pins.Out(global), Local = pins.Out(local),
                Attenuation = pins.Out(attenuation), Illumination = pins.Out(illumination), Weight = pins.Out(weight),
                WaveletView = pins.Out(view),
            };
            var refBuf = refData != null ? pins.In(refData) : WfacNative.ConstBuffer.Null;
            Check(WfacNative.wfac_enhance(pins.In(input), (uint)w, (uint)h, refBuf,
                                          (uint)(reference?.W ?? 0), (uint)(reference?.H ?? 0), ref p, ref o));
            return new WfacOutput
            {
                Output = Unpack(output, w, h), Corrected = Unpack(corrected, w, h),
                Global = Unpack(global, w, h), Local = Unpack(local, w, h),
                Attenuation = attenuation, Illumination = illumination, Weight = weight, WaveletView = view,
                TimingsMs = new[] { o.TimeColor, o.TimeGlobal, o.TimeLocal, o.TimeFusion, o.TimeTotal },
            };
        }

        public static QualityMetrics Metrics(ImageF img)
        {
            using var pins = new PinScope();
            Check(WfacNative.wfac_metrics(pins.In(Pack(img)), (uint)img.W, (uint)img.H, (uint)img.C, out var m));
            return new QualityMetrics(m.Ag, m.Ei, m.Ie);
        }

        public static (double Psnr, double Ssim) Quality(ImageF a, ImageF b)
        {
            a = ToRgb(a); b = ToRgb(b);
            using var pins = new PinScope();
            Check(WfacNative.wfac_quality(pins.In(Pack(a)), pins.In(Pack(b)), (uint)a.W, (uint)a.H, 3, out var p, out var s));
            return (p, s);
        }

        public static ImageF Baseline(BaselineKind kind, ImageF img)
        {
            img = ToRgb(img);
            var output = new float[3 * img.N];
            using var pins = new PinScope();
            Check(WfacNative.wfac_baseline((int)kind, pins.In(Pack(img)), (uint)img.W, (uint)img.H, pins.Out(output)));
            return Unpack(output, img.W, img.H);
        }

        public static (ImageF Clear, ImageF Degraded, ImageF Reference) Synthetic(int w, int h, uint seed)
        {
            int len = 3 * w * h;
            float[] clear = new float[len], degraded = new float[len], reference = new float[len];
            using var pins = new PinScope();
            Check(WfacNative.wfac_synthetic((uint)w, (uint)h, seed, pins.Out(clear), pins.Out(degraded), pins.Out(reference)));
            return (Unpack(clear, w, h), Unpack(degraded, w, h), Unpack(reference, w, h));
        }

        // ------------------------------------------------------------ helpers

        /// <summary>灰階影像複製成三通道（WFAC 需要 RGB）。</summary>
        public static ImageF ToRgb(ImageF img) =>
            img.C == 3 ? img : new ImageF(img.W, img.H, new[] { (float[])img.P[0].Clone(), (float[])img.P[0].Clone(), (float[])img.P[0].Clone() });

        private static float[] Pack(ImageF img)
        {
            var data = new float[img.C * img.N];
            for (int c = 0; c < img.C; c++) Array.Copy(img.P[c], 0, data, c * img.N, img.N);
            return data;
        }

        private static ImageF Unpack(float[] data, int w, int h)
        {
            int n = w * h;
            var img = new ImageF(w, h, 3);
            for (int c = 0; c < 3; c++) Array.Copy(data, c * n, img.P[c], 0, n);
            return img;
        }

        /// <summary>在呼叫期間固定陣列位置，避免 GC 搬動；Dispose 時一起釋放。</summary>
        private sealed class PinScope : IDisposable
        {
            private readonly List<GCHandle> _handles = new();

            private IntPtr Pin(float[] a)
            {
                var hd = GCHandle.Alloc(a, GCHandleType.Pinned);
                _handles.Add(hd);
                return hd.AddrOfPinnedObject();
            }

            public WfacNative.ConstBuffer In(float[] a) => new() { Ptr = Pin(a), Len = (nuint)a.Length };
            public WfacNative.Buffer Out(float[] a) => new() { Ptr = Pin(a), Len = (nuint)a.Length };

            public void Dispose()
            {
                foreach (var hd in _handles) hd.Free();
                _handles.Clear();
            }
        }
    }
}
