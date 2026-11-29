namespace WFAC.Core
{
    /// <summary>基本濾波工具（單一平面 float[]，邊界採複製邊緣 replicate）。</summary>
    public static class Filters
    {
        public static float[] GaussianKernel(double sigma)
        {
            int r = Math.Max(1, (int)Math.Ceiling(3 * sigma));
            var k = new float[2 * r + 1];
            double sum = 0;
            for (int i = -r; i <= r; i++) { double v = Math.Exp(-i * i / (2 * sigma * sigma)); k[i + r] = (float)v; sum += v; }
            for (int i = 0; i < k.Length; i++) k[i] = (float)(k[i] / sum);
            return k;
        }

        /// <summary>可分離高斯模糊。sigma &lt;= 0 時回傳副本。</summary>
        public static float[] Gaussian(float[] src, int w, int h, double sigma)
        {
            if (sigma <= 0) return (float[])src.Clone();
            return SeparableConv(src, w, h, GaussianKernel(sigma));
        }

        public static float[] SeparableConv(float[] src, int w, int h, float[] k)
        {
            int r = k.Length / 2;
            var tmp = new float[w * h];
            var dst = new float[w * h];
            Parallel.For(0, h, y =>
            {
                int row = y * w;
                for (int x = 0; x < w; x++)
                {
                    float s = 0;
                    for (int j = -r; j <= r; j++)
                    {
                        int xx = x + j; xx = xx < 0 ? 0 : (xx >= w ? w - 1 : xx);
                        s += k[j + r] * src[row + xx];
                    }
                    tmp[row + x] = s;
                }
            });
            Parallel.For(0, h, y =>
            {
                for (int x = 0; x < w; x++)
                {
                    float s = 0;
                    for (int j = -r; j <= r; j++)
                    {
                        int yy = y + j; yy = yy < 0 ? 0 : (yy >= h ? h - 1 : yy);
                        s += k[j + r] * tmp[yy * w + x];
                    }
                    dst[y * w + x] = s;
                }
            });
            return dst;
        }

        /// <summary>方框平均（積分影像，O(N)），半徑 r。</summary>
        public static float[] BoxMean(float[] src, int w, int h, int r)
        {
            var integ = new double[(w + 1) * (h + 1)];
            for (int y = 0; y < h; y++)
            {
                double rs = 0;
                for (int x = 0; x < w; x++)
                {
                    rs += src[y * w + x];
                    integ[(y + 1) * (w + 1) + x + 1] = integ[y * (w + 1) + x + 1] + rs;
                }
            }
            var dst = new float[w * h];
            Parallel.For(0, h, y =>
            {
                int y0 = Math.Max(0, y - r), y1 = Math.Min(h - 1, y + r);
                for (int x = 0; x < w; x++)
                {
                    int x0 = Math.Max(0, x - r), x1 = Math.Min(w - 1, x + r);
                    double s = integ[(y1 + 1) * (w + 1) + x1 + 1] - integ[y0 * (w + 1) + x1 + 1]
                             - integ[(y1 + 1) * (w + 1) + x0] + integ[y0 * (w + 1) + x0];
                    dst[y * w + x] = (float)(s / ((y1 - y0 + 1) * (x1 - x0 + 1)));
                }
            });
            return dst;
        }

        /// <summary>中央差分梯度（步距 d）。</summary>
        public static void Gradient(float[] src, int w, int h, int d, out float[] gx, out float[] gy)
        {
            var ox = new float[w * h]; var oy = new float[w * h];
            Parallel.For(0, h, y =>
            {
                int ym = Math.Max(0, y - d), yp = Math.Min(h - 1, y + d);
                for (int x = 0; x < w; x++)
                {
                    int xm = Math.Max(0, x - d), xp = Math.Min(w - 1, x + d);
                    ox[y * w + x] = (src[y * w + xp] - src[y * w + xm]) / (2f * d);
                    oy[y * w + x] = (src[yp * w + x] - src[ym * w + x]) / (2f * d);
                }
            });
            gx = ox; gy = oy;
        }

        /// <summary>4-鄰域拉普拉斯。</summary>
        public static float[] Laplacian(float[] src, int w, int h)
        {
            var dst = new float[w * h];
            Parallel.For(0, h, y =>
            {
                int ym = Math.Max(0, y - 1), yp = Math.Min(h - 1, y + 1);
                for (int x = 0; x < w; x++)
                {
                    int xm = Math.Max(0, x - 1), xp = Math.Min(w - 1, x + 1);
                    dst[y * w + x] = src[y * w + xm] + src[y * w + xp] + src[ym * w + x] + src[yp * w + x] - 4 * src[y * w + x];
                }
            });
            return dst;
        }

        /// <summary>取樣後求百分位數 q∈[0,1]。</summary>
        public static float Percentile(float[] v, double q)
        {
            int step = Math.Max(1, v.Length / 200_000);
            var s = new float[(v.Length + step - 1) / step];
            for (int i = 0, j = 0; i < v.Length; i += step, j++) s[j] = v[i];
            Array.Sort(s);
            int idx = (int)Math.Clamp(Math.Round(q * (s.Length - 1)), 0, s.Length - 1);
            return s[idx];
        }

        public static void ForEachPlane(ImageF src, ImageF dst, Func<float[], float[]> f)
        {
            for (int c = 0; c < src.C; c++) dst.P[c] = f(src.P[c]);
        }
    }
}
