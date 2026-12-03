namespace WFAC
{
    internal static class Program
    {
        /// <summary>
        ///  應用程式進入點。
        ///  --selftest &lt;輸出資料夾&gt; [水下影像 參考影像]：不開視窗，跑完整實驗並輸出報告。
        ///  --batch &lt;輸出資料夾&gt; &lt;水下影像資料夾&gt; &lt;參考影像&gt; [清晰參考圖資料夾]：批次評估整個資料夾。
        ///  --uishot &lt;png&gt;：開啟視窗、跑一次合成資料後截圖（檢查介面排版用）。
        /// </summary>
        [STAThread]
        static int Main(string[] args)
        {
            if (args.Length >= 2 && args[0] == "--selftest")
            {
                try
                {
                    return Core.SelfTest.Run(args[1], args.Length > 2 ? args[2] : null, args.Length > 3 ? args[3] : null);
                }
                catch (Exception ex)
                {
                    Directory.CreateDirectory(args[1]);
                    File.WriteAllText(Path.Combine(args[1], "error.txt"), ex.ToString());
                    return 1;
                }
            }

            if (args.Length >= 4 && args[0] == "--batch")
            {
                try
                {
                    return Core.BatchEval.Run(args[1], args[2], args[3], args.Length > 4 ? args[4] : null);
                }
                catch (Exception ex)
                {
                    Directory.CreateDirectory(args[1]);
                    File.WriteAllText(Path.Combine(args[1], "error.txt"), ex.ToString());
                    return 1;
                }
            }

            ApplicationConfiguration.Initialize();
            if (args.Length >= 2 && args[0] == "--uishot")
            {
                var f = new Form1();
                f.Shown += async (_, _) => { await f.UiShotAsync(args[1]); f.Close(); };
                Application.Run(f);
                return 0;
            }
            Application.Run(new Form1());
            return 0;
        }
    }
}
