using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using MiM_iVision;

namespace WFAC.Core
{
    /// <summary>
    /// 浮點多通道影像（值域 [0,1]），通道以平面 (planar) 儲存：P[c][y*W+x]。
    /// C = 1（灰階）或 3（R,G,B）。所有演算法皆只操作此類別，與 UI 無關。
    /// </summary>
    public sealed class ImageF
    {
        public int W { get; }
        public int H { get; }
        public int C => P.Length;
        public float[][] P { get; }
        public int N => W * H;

        public ImageF(int w, int h, int c)
        {
            W = w; H = h;
            P = new float[c][];
            for (int i = 0; i < c; i++) P[i] = new float[w * h];
        }

        public ImageF(int w, int h, float[][] planes)
        {
            W = w; H = h; P = planes;
        }

        public static ImageF FromPlane(int w, int h, float[] plane) => new ImageF(w, h, new[] { plane });

        public ImageF Clone()
        {
            var p = new float[C][];
            for (int i = 0; i < C; i++) p[i] = (float[])P[i].Clone();
            return new ImageF(W, H, p);
        }

        /// <summary>亮度 Y = 0.299R + 0.587G + 0.114B（灰階則直接回傳副本）。</summary>
        public float[] Luminance()
        {
            if (C == 1) return (float[])P[0].Clone();
            var y = new float[N];
            for (int i = 0; i < N; i++) y[i] = 0.299f * P[0][i] + 0.587f * P[1][i] + 0.114f * P[2][i];
            return y;
        }

        public ImageF ToGray() => FromPlane(W, H, Luminance());

        public void Clamp01()
        {
            foreach (var p in P)
                for (int i = 0; i < p.Length; i++) p[i] = p[i] < 0 ? 0 : (p[i] > 1 ? 1 : p[i]);
        }

        /// <summary>最長邊縮到 maxSide 以內（區域平均），避免大圖跑太久。</summary>
        public ImageF Downscale(int maxSide)
        {
            int longSide = Math.Max(W, H);
            if (maxSide <= 0 || longSide <= maxSide) return Clone();
            double s = (double)longSide / maxSide;
            int nw = Math.Max(1, (int)Math.Round(W / s)), nh = Math.Max(1, (int)Math.Round(H / s));
            var dst = new ImageF(nw, nh, C);
            for (int c = 0; c < C; c++)
            {
                var src = P[c]; var d = dst.P[c];
                Parallel.For(0, nh, y =>
                {
                    int y0 = (int)(y * s), y1 = Math.Min(H, Math.Max(y0 + 1, (int)((y + 1) * s)));
                    for (int x = 0; x < nw; x++)
                    {
                        int x0 = (int)(x * s), x1 = Math.Min(W, Math.Max(x0 + 1, (int)((x + 1) * s)));
                        double sum = 0; int cnt = 0;
                        for (int yy = y0; yy < y1; yy++)
                            for (int xx = x0; xx < x1; xx++) { sum += src[yy * W + xx]; cnt++; }
                        d[y * nw + x] = (float)(sum / cnt);
                    }
                });
            }
            return dst;
        }

        // ================================================================== I/O

        /// <summary>
        /// 讀檔。BMP 且勾選灰階時，優先使用課程提供的 iImage 函式庫 (iImage_x64.dll) 讀取；
        /// 其餘情況（PNG/JPG/彩色、或 DLL 不存在）使用 System.Drawing。
        /// </summary>
        public static ImageF Load(string path, bool forceGray, out string loader)
        {
            if (forceGray && Path.GetExtension(path).Equals(".bmp", StringComparison.OrdinalIgnoreCase))
            {
                var g = TryLoadGrayWithIImage(path);
                if (g != null) { loader = "iImage (iImage_x64.dll)"; return g; }
            }
            using var bmp = new Bitmap(path);
            loader = "System.Drawing";
            var img = FromBitmap(bmp);
            return forceGray ? img.ToGray() : img;
        }

        private static ImageF? TryLoadGrayWithIImage(string path)
        {
            IntPtr img = IntPtr.Zero;
            try
            {
                img = iImage.CreateGrayiImage();
                if (iImage.iReadImage(img, path) != E_iVision_ERRORS.E_OK) return null;
                int w = iImage.GetWidth(img), h = iImage.GetHeight(img);
                if (w <= 0 || h <= 0) return null;
                var data = new byte[w * h];
                if (iImage.iPointerFromiImage(img, ref data[0], w, h) != E_iVision_ERRORS.E_OK) return null;
                var p = new float[w * h];
                for (int i = 0; i < p.Length; i++) p[i] = data[i] / 255f;
                return FromPlane(w, h, p);
            }
            catch (Exception ex) when (ex is DllNotFoundException || ex is EntryPointNotFoundException || ex is BadImageFormatException)
            {
                return null;
            }
            finally
            {
                if (img != IntPtr.Zero) { try { iImage.DestroyiImage(img); } catch { } }
            }
        }

        /// <summary>Bitmap → RGB ImageF（若三通道完全相同則自動轉為單通道）。</summary>
        public static ImageF FromBitmap(Bitmap src)
        {
            int w = src.Width, h = src.Height;
            using var bmp = new Bitmap(w, h, PixelFormat.Format32bppArgb);
            using (var g = Graphics.FromImage(bmp)) g.DrawImage(src, 0, 0, w, h);
            var bd = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            var raw = new byte[bd.Stride * h];
            int stride = bd.Stride;
            Marshal.Copy(bd.Scan0, raw, 0, raw.Length);
            bmp.UnlockBits(bd);

            var img = new ImageF(w, h, 3);
            bool gray = true;
            for (int y = 0; y < h; y++)
                for (int x = 0; x < w; x++)
                {
                    int p = y * stride + x * 4, i = y * w + x;
                    byte b = raw[p], gg = raw[p + 1], r = raw[p + 2];
                    if (r != gg || gg != b) gray = false;
                    img.P[0][i] = r / 255f; img.P[1][i] = gg / 255f; img.P[2][i] = b / 255f;
                }
            return gray ? FromPlane(w, h, img.P[0]) : img;
        }

        public Bitmap ToBitmap()
        {
            var bmp = new Bitmap(W, H, PixelFormat.Format24bppRgb);
            var bd = bmp.LockBits(new Rectangle(0, 0, W, H), ImageLockMode.WriteOnly, PixelFormat.Format24bppRgb);
            int stride = bd.Stride;
            var raw = new byte[stride * H];
            var r = P[0]; var g = C >= 3 ? P[1] : P[0]; var b = C >= 3 ? P[2] : P[0];
            for (int y = 0; y < H; y++)
                for (int x = 0; x < W; x++)
                {
                    int i = y * W + x, o = y * stride + x * 3;
                    raw[o] = ToByte(b[i]); raw[o + 1] = ToByte(g[i]); raw[o + 2] = ToByte(r[i]);
                }
            Marshal.Copy(raw, 0, bd.Scan0, raw.Length);
            bmp.UnlockBits(bd);
            return bmp;
        }

        public static byte ToByte(float v)
        {
            int t = (int)Math.Round(v * 255f);
            return (byte)(t < 0 ? 0 : (t > 255 ? 255 : t));
        }

        public void Save(string path)
        {
            using var bmp = ToBitmap();
            var fmt = Path.GetExtension(path).ToLowerInvariant() switch
            {
                ".png" => ImageFormat.Png,
                ".jpg" or ".jpeg" => ImageFormat.Jpeg,
                ".tif" or ".tiff" => ImageFormat.Tiff,
                _ => ImageFormat.Bmp
            };
            bmp.Save(path, fmt);
        }

        /// <summary>單通道 [0,1] map → 偽彩色（jet）。invert=true 時低值為暖色。</summary>
        public static Bitmap Heatmap(int w, int h, float[] map, bool invert = false)
        {
            var img = new ImageF(w, h, 3);
            for (int i = 0; i < map.Length; i++)
            {
                float v = Math.Clamp(map[i], 0f, 1f);
                if (invert) v = 1f - v;
                img.P[0][i] = Math.Clamp(1.5f - Math.Abs(4f * v - 3f), 0f, 1f);
                img.P[1][i] = Math.Clamp(1.5f - Math.Abs(4f * v - 2f), 0f, 1f);
                img.P[2][i] = Math.Clamp(1.5f - Math.Abs(4f * v - 1f), 0f, 1f);
            }
            return img.ToBitmap();
        }

        /// <summary>單通道 map → 灰階 Bitmap；invert=true 時以白底黑線顯示（邊緣圖慣例）。</summary>
        public static Bitmap GrayMap(int w, int h, float[] map, bool invert = false)
        {
            var p = new float[map.Length];
            for (int i = 0; i < p.Length; i++) p[i] = invert ? 1f - map[i] : map[i];
            return FromPlane(w, h, p).ToBitmap();
        }
    }
}
