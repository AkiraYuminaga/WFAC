using System.Runtime.InteropServices;

namespace WFAC.Native
{
    /// <summary>
    /// wfac_core.dll（Rust 核心）的 P/Invoke 宣告。
    /// 結構的欄位順序與型別必須和 core/src/ffi.rs 完全一致；ABI 改版時兩邊的 ABI_VERSION 要一起改。
    /// </summary>
    internal static class WfacNative
    {
        private const string Dll = "wfac_core.dll";

        /// <summary>這個 C# 端預期的 ABI 版本（對應 ffi.rs 的 ABI_VERSION）。</summary>
        public const uint ExpectedAbiVersion = 1;

        [StructLayout(LayoutKind.Sequential)]
        public struct ConstBuffer
        {
            public IntPtr Ptr;
            public nuint Len;
            public static readonly ConstBuffer Null = new() { Ptr = IntPtr.Zero, Len = 0 };
        }

        [StructLayout(LayoutKind.Sequential)]
        public struct Buffer
        {
            public IntPtr Ptr;
            public nuint Len;
            public static readonly Buffer Null = new() { Ptr = IntPtr.Zero, Len = 0 };
        }

        [StructLayout(LayoutKind.Sequential)]
        public struct Params
        {
            public int UseColorCorrection;
            public int UseGlobalContrast;
            public int UseLocalContrast;
            public int UseWaveletFusion;
            public float Tau;
            public float DetailSigma;
            public int AttenuationRadius;
            public float Gamma;
            public float Mu;
            public float Lambda;
            public float Sigma;
            public float Epsilon;
            public int IrlsIterations;
            public int CgMaxIterations;
            public float CgTolerance;
            public int LocalRadius;
            public float AlphaLimit;
            public float AlphaFallback;
            public int WaveletLevels;
            public int LowFrequencyRule;
        }

        [StructLayout(LayoutKind.Sequential)]
        public struct Outputs
        {
            public Buffer Output;
            public Buffer Corrected;
            public Buffer Global;
            public Buffer Local;
            public Buffer Attenuation;
            public Buffer Illumination;
            public Buffer Weight;
            public Buffer WaveletView;
            // timings_ms: [f64; 5] = 色彩、全域、局部、融合、總計
            public double TimeColor;
            public double TimeGlobal;
            public double TimeLocal;
            public double TimeFusion;
            public double TimeTotal;
        }

        [StructLayout(LayoutKind.Sequential)]
        public struct Metrics
        {
            public double Ag;
            public double Ei;
            public double Ie;
        }

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern uint wfac_abi_version();

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern IntPtr wfac_error_message(int code);

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern int wfac_default_params(out Params p);

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern int wfac_enhance(ConstBuffer raw, uint w, uint h, ConstBuffer reference, uint refW, uint refH,
                                              ref Params p, ref Outputs o);

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern int wfac_metrics(ConstBuffer img, uint w, uint h, uint channels, out Metrics m);

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern int wfac_quality(ConstBuffer a, ConstBuffer b, uint w, uint h, uint channels,
                                              out double psnr, out double ssim);

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern int wfac_baseline(int kind, ConstBuffer img, uint w, uint h, Buffer output);

        [DllImport(Dll, CallingConvention = CallingConvention.Cdecl)]
        public static extern int wfac_synthetic(uint w, uint h, uint seed, Buffer clear, Buffer degraded, Buffer reference);
    }
}
