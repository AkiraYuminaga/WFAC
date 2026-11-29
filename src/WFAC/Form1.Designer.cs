namespace WFAC
{
    partial class Form1
    {
        /// <summary>
        ///  Required designer variable.
        /// </summary>
        private System.ComponentModel.IContainer components = null;

        /// <summary>
        ///  Clean up any resources being used.
        /// </summary>
        /// <param name="disposing">true if managed resources should be disposed; otherwise, false.</param>
        protected override void Dispose(bool disposing)
        {
            if (disposing && (components != null))
            {
                components.Dispose();
            }
            base.Dispose(disposing);
        }

        #region Windows Form Designer generated code

        /// <summary>
        ///  Required method for Designer support - do not modify
        ///  the contents of this method with the code editor.
        /// </summary>
        private void InitializeComponent()
        {
            components = new System.ComponentModel.Container();
            pnlLeft = new Panel();
            btnSave = new Button();
            grpCompare = new GroupBox();
            btnCompareAll = new Button();
            btnBaseline = new Button();
            cboBaseline = new ComboBox();
            btnReset = new Button();
            btnRun = new Button();
            grpParams = new GroupBox();
            cboLowRule = new ComboBox();
            lblLowRule = new Label();
            numLevels = new NumericUpDown();
            lblLevels = new Label();
            numAlphaFallback = new NumericUpDown();
            lblAlphaFallback = new Label();
            numAlphaLimit = new NumericUpDown();
            lblAlphaLimit = new Label();
            numLocalRadius = new NumericUpDown();
            lblLocalRadius = new Label();
            numLambda = new NumericUpDown();
            lblLambda = new Label();
            numMu = new NumericUpDown();
            lblMu = new Label();
            numGamma = new NumericUpDown();
            lblGamma = new Label();
            numAttRadius = new NumericUpDown();
            lblAttRadius = new Label();
            numDetailSigma = new NumericUpDown();
            lblDetailSigma = new Label();
            numTau = new NumericUpDown();
            lblTau = new Label();
            grpModules = new GroupBox();
            chkWDIF = new CheckBox();
            chkLCIE = new CheckBox();
            chkGCIE = new CheckBox();
            chkCTCC = new CheckBox();
            grpFile = new GroupBox();
            numMaxSide = new NumericUpDown();
            lblMaxSide = new Label();
            btnSynth = new Button();
            btnOpenRef = new Button();
            btnOpen = new Button();
            splitMain = new SplitContainer();
            tlpImages = new TableLayoutPanel();
            grpImg1 = new GroupBox();
            picInput = new PictureBox();
            grpImg2 = new GroupBox();
            picReference = new PictureBox();
            grpImg3 = new GroupBox();
            picCorrected = new PictureBox();
            grpImg4 = new GroupBox();
            picIllumination = new PictureBox();
            grpImg5 = new GroupBox();
            picGlobal = new PictureBox();
            grpImg6 = new GroupBox();
            picLocal = new PictureBox();
            grpImg7 = new GroupBox();
            picWavelet = new PictureBox();
            grpImg8 = new GroupBox();
            picOutput = new PictureBox();
            txtLog = new TextBox();
            statusStrip = new StatusStrip();
            lblStatus = new ToolStripStatusLabel();
            progressBar = new ToolStripProgressBar();
            openFileDialog1 = new OpenFileDialog();
            folderBrowserDialog1 = new FolderBrowserDialog();
            toolTip1 = new ToolTip(components);
            pnlLeft.SuspendLayout();
            grpCompare.SuspendLayout();
            grpParams.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)numLevels).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numAlphaFallback).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numAlphaLimit).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numLocalRadius).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numLambda).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numMu).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numGamma).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numAttRadius).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numDetailSigma).BeginInit();
            ((System.ComponentModel.ISupportInitialize)numTau).BeginInit();
            grpModules.SuspendLayout();
            grpFile.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)numMaxSide).BeginInit();
            ((System.ComponentModel.ISupportInitialize)splitMain).BeginInit();
            splitMain.Panel1.SuspendLayout();
            splitMain.Panel2.SuspendLayout();
            splitMain.SuspendLayout();
            tlpImages.SuspendLayout();
            grpImg1.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picInput).BeginInit();
            grpImg2.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picReference).BeginInit();
            grpImg3.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picCorrected).BeginInit();
            grpImg4.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picIllumination).BeginInit();
            grpImg5.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picGlobal).BeginInit();
            grpImg6.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picLocal).BeginInit();
            grpImg7.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picWavelet).BeginInit();
            grpImg8.SuspendLayout();
            ((System.ComponentModel.ISupportInitialize)picOutput).BeginInit();
            statusStrip.SuspendLayout();
            SuspendLayout();
            //
            // pnlLeft
            //
            pnlLeft.AutoScroll = true;
            pnlLeft.Controls.Add(btnSave);
            pnlLeft.Controls.Add(grpCompare);
            pnlLeft.Controls.Add(btnReset);
            pnlLeft.Controls.Add(btnRun);
            pnlLeft.Controls.Add(grpParams);
            pnlLeft.Controls.Add(grpModules);
            pnlLeft.Controls.Add(grpFile);
            pnlLeft.Dock = DockStyle.Left;
            pnlLeft.Location = new Point(0, 0);
            pnlLeft.Name = "pnlLeft";
            pnlLeft.Padding = new Padding(6);
            pnlLeft.Size = new Size(320, 907);
            pnlLeft.TabIndex = 0;
            //
            // grpFile
            //
            grpFile.Controls.Add(numMaxSide);
            grpFile.Controls.Add(lblMaxSide);
            grpFile.Controls.Add(btnSynth);
            grpFile.Controls.Add(btnOpenRef);
            grpFile.Controls.Add(btnOpen);
            grpFile.Location = new Point(9, 6);
            grpFile.Name = "grpFile";
            grpFile.Size = new Size(290, 158);
            grpFile.TabIndex = 0;
            grpFile.TabStop = false;
            grpFile.Text = "影像";
            //
            // btnOpen
            //
            btnOpen.Location = new Point(12, 24);
            btnOpen.Name = "btnOpen";
            btnOpen.Size = new Size(266, 28);
            btnOpen.TabIndex = 0;
            btnOpen.Text = "開啟水下影像...";
            toolTip1.SetToolTip(btnOpen, "讀取要增強的水下影像（PNG / JPG / BMP）");
            btnOpen.UseVisualStyleBackColor = true;
            btnOpen.Click += btnOpen_Click;
            //
            // btnOpenRef
            //
            btnOpenRef.Location = new Point(12, 56);
            btnOpenRef.Name = "btnOpenRef";
            btnOpenRef.Size = new Size(266, 28);
            btnOpenRef.TabIndex = 1;
            btnOpenRef.Text = "開啟參考影像...";
            toolTip1.SetToolTip(btnOpenRef, "色彩轉移補償 (CTCC) 用的參考影像：一張在正常光線下拍攝、色彩自然的照片");
            btnOpenRef.UseVisualStyleBackColor = true;
            btnOpenRef.Click += btnOpenRef_Click;
            //
            // btnSynth
            //
            btnSynth.Location = new Point(12, 88);
            btnSynth.Name = "btnSynth";
            btnSynth.Size = new Size(266, 28);
            btnSynth.TabIndex = 2;
            btnSynth.Text = "產生合成測試圖";
            toolTip1.SetToolTip(btnSynth, "產生模擬的水下退化影像，附清晰原圖 (GT) 與參考影像，可計算 PSNR / SSIM");
            btnSynth.UseVisualStyleBackColor = true;
            btnSynth.Click += btnSynth_Click;
            //
            // lblMaxSide
            //
            lblMaxSide.AutoSize = true;
            lblMaxSide.Location = new Point(12, 126);
            lblMaxSide.Name = "lblMaxSide";
            lblMaxSide.Size = new Size(118, 15);
            lblMaxSide.TabIndex = 3;
            lblMaxSide.Text = "長邊上限 (0=不限)";
            //
            // numMaxSide
            //
            numMaxSide.Increment = new decimal(new int[] { 128, 0, 0, 0 });
            numMaxSide.Location = new Point(192, 122);
            numMaxSide.Maximum = new decimal(new int[] { 8192, 0, 0, 0 });
            numMaxSide.Name = "numMaxSide";
            numMaxSide.Size = new Size(86, 23);
            numMaxSide.TabIndex = 4;
            toolTip1.SetToolTip(numMaxSide, "讀入的影像若長邊超過此值會先縮小，避免大圖跑太久");
            numMaxSide.Value = new decimal(new int[] { 1024, 0, 0, 0 });
            //
            // grpModules
            //
            grpModules.Controls.Add(chkWDIF);
            grpModules.Controls.Add(chkLCIE);
            grpModules.Controls.Add(chkGCIE);
            grpModules.Controls.Add(chkCTCC);
            grpModules.Location = new Point(9, 170);
            grpModules.Name = "grpModules";
            grpModules.Size = new Size(290, 130);
            grpModules.TabIndex = 1;
            grpModules.TabStop = false;
            grpModules.Text = "模組（論文 Table IV 消融）";
            //
            // chkCTCC
            //
            chkCTCC.AutoSize = true;
            chkCTCC.Checked = true;
            chkCTCC.CheckState = CheckState.Checked;
            chkCTCC.Location = new Point(12, 24);
            chkCTCC.Name = "chkCTCC";
            chkCTCC.Size = new Size(180, 19);
            chkCTCC.TabIndex = 0;
            chkCTCC.Text = "CTCC 色彩轉移補償";
            chkCTCC.UseVisualStyleBackColor = true;
            //
            // chkGCIE
            //
            chkGCIE.AutoSize = true;
            chkGCIE.Checked = true;
            chkGCIE.CheckState = CheckState.Checked;
            chkGCIE.Location = new Point(12, 50);
            chkGCIE.Name = "chkGCIE";
            chkGCIE.Size = new Size(160, 19);
            chkGCIE.TabIndex = 1;
            chkGCIE.Text = "GCIE 全域對比增強";
            chkGCIE.UseVisualStyleBackColor = true;
            //
            // chkLCIE
            //
            chkLCIE.AutoSize = true;
            chkLCIE.Checked = true;
            chkLCIE.CheckState = CheckState.Checked;
            chkLCIE.Location = new Point(12, 76);
            chkLCIE.Name = "chkLCIE";
            chkLCIE.Size = new Size(160, 19);
            chkLCIE.TabIndex = 2;
            chkLCIE.Text = "LCIE 局部對比增強";
            chkLCIE.UseVisualStyleBackColor = true;
            //
            // chkWDIF
            //
            chkWDIF.AutoSize = true;
            chkWDIF.Checked = true;
            chkWDIF.CheckState = CheckState.Checked;
            chkWDIF.Location = new Point(12, 102);
            chkWDIF.Name = "chkWDIF";
            chkWDIF.Size = new Size(240, 19);
            chkWDIF.TabIndex = 3;
            chkWDIF.Text = "WDIF 小波分解融合（關閉＝平均）";
            chkWDIF.UseVisualStyleBackColor = true;
            //
            // grpParams
            //
            grpParams.Controls.Add(cboLowRule);
            grpParams.Controls.Add(lblLowRule);
            grpParams.Controls.Add(numLevels);
            grpParams.Controls.Add(lblLevels);
            grpParams.Controls.Add(numAlphaFallback);
            grpParams.Controls.Add(lblAlphaFallback);
            grpParams.Controls.Add(numAlphaLimit);
            grpParams.Controls.Add(lblAlphaLimit);
            grpParams.Controls.Add(numLocalRadius);
            grpParams.Controls.Add(lblLocalRadius);
            grpParams.Controls.Add(numLambda);
            grpParams.Controls.Add(lblLambda);
            grpParams.Controls.Add(numMu);
            grpParams.Controls.Add(lblMu);
            grpParams.Controls.Add(numGamma);
            grpParams.Controls.Add(lblGamma);
            grpParams.Controls.Add(numAttRadius);
            grpParams.Controls.Add(lblAttRadius);
            grpParams.Controls.Add(numDetailSigma);
            grpParams.Controls.Add(lblDetailSigma);
            grpParams.Controls.Add(numTau);
            grpParams.Controls.Add(lblTau);
            grpParams.Location = new Point(9, 306);
            grpParams.Name = "grpParams";
            grpParams.Size = new Size(290, 340);
            grpParams.TabIndex = 2;
            grpParams.TabStop = false;
            grpParams.Text = "參數";
            //
            // lblTau
            //
            lblTau.AutoSize = true;
            lblTau.Location = new Point(12, 28);
            lblTau.Name = "lblTau";
            lblTau.Size = new Size(120, 15);
            lblTau.TabIndex = 0;
            lblTau.Text = "τ 光強度 (式 5)";
            //
            // numTau
            //
            numTau.DecimalPlaces = 2;
            numTau.Increment = new decimal(new int[] { 1, 0, 0, 65536 });
            numTau.Location = new Point(192, 24);
            numTau.Maximum = new decimal(new int[] { 5, 0, 0, 0 });
            numTau.Minimum = new decimal(new int[] { 1, 0, 0, 65536 });
            numTau.Name = "numTau";
            numTau.Size = new Size(86, 23);
            numTau.TabIndex = 1;
            toolTip1.SetToolTip(numTau, "最大衰減圖 I_AM = max_c mean(1 − I_c^τ)，論文預設 1.2");
            numTau.Value = new decimal(new int[] { 12, 0, 0, 65536 });
            //
            // lblDetailSigma
            //
            lblDetailSigma.AutoSize = true;
            lblDetailSigma.Location = new Point(12, 56);
            lblDetailSigma.Name = "lblDetailSigma";
            lblDetailSigma.Size = new Size(100, 15);
            lblDetailSigma.TabIndex = 2;
            lblDetailSigma.Text = "細節層 σ (式 6)";
            //
            // numDetailSigma
            //
            numDetailSigma.DecimalPlaces = 1;
            numDetailSigma.Increment = new decimal(new int[] { 5, 0, 0, 65536 });
            numDetailSigma.Location = new Point(192, 52);
            numDetailSigma.Maximum = new decimal(new int[] { 10, 0, 0, 0 });
            numDetailSigma.Name = "numDetailSigma";
            numDetailSigma.Size = new Size(86, 23);
            numDetailSigma.TabIndex = 3;
            toolTip1.SetToolTip(numDetailSigma, "細節層 I_D = I_CT − G_σ ∗ I_CT 的高斯 σ（論文未給，0 = 不加細節）");
            numDetailSigma.Value = new decimal(new int[] { 2, 0, 0, 0 });
            //
            // lblAttRadius
            //
            lblAttRadius.AutoSize = true;
            lblAttRadius.Location = new Point(12, 84);
            lblAttRadius.Name = "lblAttRadius";
            lblAttRadius.Size = new Size(112, 15);
            lblAttRadius.TabIndex = 4;
            lblAttRadius.Text = "衰減圖視窗半徑";
            //
            // numAttRadius
            //
            numAttRadius.Location = new Point(192, 80);
            numAttRadius.Maximum = new decimal(new int[] { 64, 0, 0, 0 });
            numAttRadius.Name = "numAttRadius";
            numAttRadius.Size = new Size(86, 23);
            numAttRadius.TabIndex = 5;
            toolTip1.SetToolTip(numAttRadius, "式 5 的區域平均視窗半徑（論文未給）");
            numAttRadius.Value = new decimal(new int[] { 7, 0, 0, 0 });
            //
            // lblGamma
            //
            lblGamma.AutoSize = true;
            lblGamma.Location = new Point(12, 112);
            lblGamma.Name = "lblGamma";
            lblGamma.Size = new Size(94, 15);
            lblGamma.TabIndex = 6;
            lblGamma.Text = "γ 伽瑪 (式 7)";
            //
            // numGamma
            //
            numGamma.DecimalPlaces = 2;
            numGamma.Increment = new decimal(new int[] { 1, 0, 0, 65536 });
            numGamma.Location = new Point(192, 108);
            numGamma.Maximum = new decimal(new int[] { 5, 0, 0, 0 });
            numGamma.Minimum = new decimal(new int[] { 1, 0, 0, 65536 });
            numGamma.Name = "numGamma";
            numGamma.Size = new Size(86, 23);
            numGamma.TabIndex = 7;
            toolTip1.SetToolTip(numGamma, "I_G = I_CC^γ，論文預設 1.4");
            numGamma.Value = new decimal(new int[] { 14, 0, 0, 65536 });
            //
            // lblMu
            //
            lblMu.AutoSize = true;
            lblMu.Location = new Point(12, 140);
            lblMu.Name = "lblMu";
            lblMu.Size = new Size(128, 15);
            lblMu.TabIndex = 8;
            lblMu.Text = "μ 權重指數 (I_W=T^μ)";
            //
            // numMu
            //
            numMu.DecimalPlaces = 2;
            numMu.Increment = new decimal(new int[] { 1, 0, 0, 65536 });
            numMu.Location = new Point(192, 136);
            numMu.Maximum = new decimal(new int[] { 5, 0, 0, 0 });
            numMu.Minimum = new decimal(new int[] { 1, 0, 0, 65536 });
            numMu.Name = "numMu";
            numMu.Size = new Size(86, 23);
            numMu.TabIndex = 9;
            toolTip1.SetToolTip(numMu, "權重圖 I_W = T^μ 的指數，控制增強程度（論文未給）");
            numMu.Value = new decimal(new int[] { 1, 0, 0, 0 });
            //
            // lblLambda
            //
            lblLambda.AutoSize = true;
            lblLambda.Location = new Point(12, 168);
            lblLambda.Name = "lblLambda";
            lblLambda.Size = new Size(116, 15);
            lblLambda.TabIndex = 10;
            lblLambda.Text = "k 光照平滑 (式 9)";
            //
            // numLambda
            //
            numLambda.DecimalPlaces = 2;
            numLambda.Increment = new decimal(new int[] { 5, 0, 0, 131072 });
            numLambda.Location = new Point(192, 164);
            numLambda.Maximum = new decimal(new int[] { 5, 0, 0, 0 });
            numLambda.Name = "numLambda";
            numLambda.Size = new Size(86, 23);
            numLambda.TabIndex = 11;
            toolTip1.SetToolTip(numLambda, "式 9 平滑項權重 k，越大光照圖越平滑（論文未給）");
            numLambda.Value = new decimal(new int[] { 15, 0, 0, 131072 });
            //
            // lblLocalRadius
            //
            lblLocalRadius.AutoSize = true;
            lblLocalRadius.Location = new Point(12, 196);
            lblLocalRadius.Name = "lblLocalRadius";
            lblLocalRadius.Size = new Size(120, 15);
            lblLocalRadius.TabIndex = 12;
            lblLocalRadius.Text = "局部視窗半徑 r";
            //
            // numLocalRadius
            //
            numLocalRadius.Location = new Point(192, 192);
            numLocalRadius.Maximum = new decimal(new int[] { 128, 0, 0, 0 });
            numLocalRadius.Minimum = new decimal(new int[] { 1, 0, 0, 0 });
            numLocalRadius.Name = "numLocalRadius";
            numLocalRadius.Size = new Size(86, 23);
            numLocalRadius.TabIndex = 13;
            toolTip1.SetToolTip(numLocalRadius, "式 12–13 局部區塊的半徑，區塊大小為 2r+1（論文未給）");
            numLocalRadius.Value = new decimal(new int[] { 12, 0, 0, 0 });
            //
            // lblAlphaLimit
            //
            lblAlphaLimit.AutoSize = true;
            lblAlphaLimit.Location = new Point(12, 224);
            lblAlphaLimit.Name = "lblAlphaLimit";
            lblAlphaLimit.Size = new Size(100, 15);
            lblAlphaLimit.TabIndex = 14;
            lblAlphaLimit.Text = "α 上限 (式 14)";
            //
            // numAlphaLimit
            //
            numAlphaLimit.DecimalPlaces = 1;
            numAlphaLimit.Increment = new decimal(new int[] { 1, 0, 0, 65536 });
            numAlphaLimit.Location = new Point(192, 220);
            numAlphaLimit.Maximum = new decimal(new int[] { 10, 0, 0, 0 });
            numAlphaLimit.Minimum = new decimal(new int[] { 5, 0, 0, 65536 });
            numAlphaLimit.Name = "numAlphaLimit";
            numAlphaLimit.Size = new Size(86, 23);
            numAlphaLimit.TabIndex = 15;
            toolTip1.SetToolTip(numAlphaLimit, "α = σ_G/σ_B 超過此值時改用替代值，論文為 2.5");
            numAlphaLimit.Value = new decimal(new int[] { 25, 0, 0, 65536 });
            //
            // lblAlphaFallback
            //
            lblAlphaFallback.AutoSize = true;
            lblAlphaFallback.Location = new Point(12, 252);
            lblAlphaFallback.Name = "lblAlphaFallback";
            lblAlphaFallback.Size = new Size(64, 15);
            lblAlphaFallback.TabIndex = 16;
            lblAlphaFallback.Text = "α 替代值";
            //
            // numAlphaFallback
            //
            numAlphaFallback.DecimalPlaces = 1;
            numAlphaFallback.Increment = new decimal(new int[] { 1, 0, 0, 65536 });
            numAlphaFallback.Location = new Point(192, 248);
            numAlphaFallback.Maximum = new decimal(new int[] { 10, 0, 0, 0 });
            numAlphaFallback.Minimum = new decimal(new int[] { 5, 0, 0, 65536 });
            numAlphaFallback.Name = "numAlphaFallback";
            numAlphaFallback.Size = new Size(86, 23);
            numAlphaFallback.TabIndex = 17;
            toolTip1.SetToolTip(numAlphaFallback, "α 超過上限時使用的值，論文為 2.2");
            numAlphaFallback.Value = new decimal(new int[] { 22, 0, 0, 65536 });
            //
            // lblLevels
            //
            lblLevels.AutoSize = true;
            lblLevels.Location = new Point(12, 280);
            lblLevels.Name = "lblLevels";
            lblLevels.Size = new Size(64, 15);
            lblLevels.TabIndex = 18;
            lblLevels.Text = "小波層數";
            //
            // numLevels
            //
            numLevels.Location = new Point(192, 276);
            numLevels.Maximum = new decimal(new int[] { 6, 0, 0, 0 });
            numLevels.Minimum = new decimal(new int[] { 1, 0, 0, 0 });
            numLevels.Name = "numLevels";
            numLevels.Size = new Size(86, 23);
            numLevels.TabIndex = 19;
            toolTip1.SetToolTip(numLevels, "Haar 小波分解層數（論文未給）");
            numLevels.Value = new decimal(new int[] { 2, 0, 0, 0 });
            //
            // lblLowRule
            //
            lblLowRule.AutoSize = true;
            lblLowRule.Location = new Point(12, 308);
            lblLowRule.Name = "lblLowRule";
            lblLowRule.Size = new Size(64, 15);
            lblLowRule.TabIndex = 20;
            lblLowRule.Text = "低頻融合";
            //
            // cboLowRule
            //
            cboLowRule.DropDownStyle = ComboBoxStyle.DropDownList;
            cboLowRule.FormattingEnabled = true;
            cboLowRule.Items.AddRange(new object[] { "絕對值最大 (論文)", "平均" });
            cboLowRule.Location = new Point(132, 304);
            cboLowRule.Name = "cboLowRule";
            cboLowRule.Size = new Size(146, 23);
            cboLowRule.TabIndex = 21;
            toolTip1.SetToolTip(cboLowRule, "最粗層近似係數的融合方式；論文式 21–22 對所有子頻帶都用絕對值最大");
            //
            // btnRun
            //
            btnRun.Font = new Font("Microsoft JhengHei UI", 10F, FontStyle.Bold);
            btnRun.Location = new Point(9, 652);
            btnRun.Name = "btnRun";
            btnRun.Size = new Size(290, 38);
            btnRun.TabIndex = 3;
            btnRun.Text = "▶ 執行 WFAC 增強";
            btnRun.UseVisualStyleBackColor = true;
            btnRun.Click += btnRun_Click;
            //
            // btnReset
            //
            btnReset.Location = new Point(9, 694);
            btnReset.Name = "btnReset";
            btnReset.Size = new Size(290, 28);
            btnReset.TabIndex = 4;
            btnReset.Text = "參數恢復預設值";
            btnReset.UseVisualStyleBackColor = true;
            btnReset.Click += btnReset_Click;
            //
            // grpCompare
            //
            grpCompare.Controls.Add(btnCompareAll);
            grpCompare.Controls.Add(btnBaseline);
            grpCompare.Controls.Add(cboBaseline);
            grpCompare.Location = new Point(9, 728);
            grpCompare.Name = "grpCompare";
            grpCompare.Size = new Size(290, 124);
            grpCompare.TabIndex = 5;
            grpCompare.TabStop = false;
            grpCompare.Text = "比較與消融實驗";
            //
            // cboBaseline
            //
            cboBaseline.DropDownStyle = ComboBoxStyle.DropDownList;
            cboBaseline.FormattingEnabled = true;
            cboBaseline.Location = new Point(12, 24);
            cboBaseline.Name = "cboBaseline";
            cboBaseline.Size = new Size(266, 23);
            cboBaseline.TabIndex = 0;
            //
            // btnBaseline
            //
            btnBaseline.Location = new Point(12, 54);
            btnBaseline.Name = "btnBaseline";
            btnBaseline.Size = new Size(266, 28);
            btnBaseline.TabIndex = 1;
            btnBaseline.Text = "執行比較方法";
            btnBaseline.UseVisualStyleBackColor = true;
            btnBaseline.Click += btnBaseline_Click;
            //
            // btnCompareAll
            //
            btnCompareAll.Location = new Point(12, 86);
            btnCompareAll.Name = "btnCompareAll";
            btnCompareAll.Size = new Size(266, 28);
            btnCompareAll.TabIndex = 2;
            btnCompareAll.Text = "消融 + 全部比較";
            toolTip1.SetToolTip(btnCompareAll, "重現論文 Table IV 消融實驗，並與比較方法一起列出 AG / EI / IE");
            btnCompareAll.UseVisualStyleBackColor = true;
            btnCompareAll.Click += btnCompareAll_Click;
            //
            // btnSave
            //
            btnSave.Location = new Point(9, 858);
            btnSave.Name = "btnSave";
            btnSave.Size = new Size(290, 28);
            btnSave.TabIndex = 6;
            btnSave.Text = "儲存所有結果...";
            btnSave.UseVisualStyleBackColor = true;
            btnSave.Click += btnSave_Click;
            //
            // splitMain
            //
            splitMain.Dock = DockStyle.Fill;
            splitMain.Location = new Point(320, 0);
            splitMain.Name = "splitMain";
            splitMain.Orientation = Orientation.Horizontal;
            //
            // splitMain.Panel1
            //
            splitMain.Panel1.Controls.Add(tlpImages);
            //
            // splitMain.Panel2
            //
            splitMain.Panel2.Controls.Add(txtLog);
            splitMain.Size = new Size(1164, 907);
            splitMain.SplitterDistance = 680;
            splitMain.TabIndex = 1;
            //
            // tlpImages
            //
            tlpImages.ColumnCount = 4;
            tlpImages.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 25F));
            tlpImages.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 25F));
            tlpImages.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 25F));
            tlpImages.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 25F));
            tlpImages.Controls.Add(grpImg1, 0, 0);
            tlpImages.Controls.Add(grpImg2, 1, 0);
            tlpImages.Controls.Add(grpImg3, 2, 0);
            tlpImages.Controls.Add(grpImg4, 3, 0);
            tlpImages.Controls.Add(grpImg5, 0, 1);
            tlpImages.Controls.Add(grpImg6, 1, 1);
            tlpImages.Controls.Add(grpImg7, 2, 1);
            tlpImages.Controls.Add(grpImg8, 3, 1);
            tlpImages.Dock = DockStyle.Fill;
            tlpImages.Location = new Point(0, 0);
            tlpImages.Name = "tlpImages";
            tlpImages.RowCount = 2;
            tlpImages.RowStyles.Add(new RowStyle(SizeType.Percent, 50F));
            tlpImages.RowStyles.Add(new RowStyle(SizeType.Percent, 50F));
            tlpImages.Size = new Size(1164, 680);
            tlpImages.TabIndex = 0;
            //
            // grpImg1
            //
            grpImg1.Controls.Add(picInput);
            grpImg1.Dock = DockStyle.Fill;
            grpImg1.Name = "grpImg1";
            grpImg1.TabIndex = 0;
            grpImg1.TabStop = false;
            grpImg1.Text = "① 輸入影像";
            //
            // picInput
            //
            picInput.BackColor = Color.FromArgb(32, 32, 32);
            picInput.Dock = DockStyle.Fill;
            picInput.Name = "picInput";
            picInput.SizeMode = PictureBoxSizeMode.Zoom;
            picInput.TabIndex = 0;
            picInput.TabStop = false;
            picInput.DoubleClick += pic_DoubleClick;
            //
            // grpImg2
            //
            grpImg2.Controls.Add(picReference);
            grpImg2.Dock = DockStyle.Fill;
            grpImg2.Name = "grpImg2";
            grpImg2.TabIndex = 1;
            grpImg2.TabStop = false;
            grpImg2.Text = "② 參考影像";
            //
            // picReference
            //
            picReference.BackColor = Color.FromArgb(32, 32, 32);
            picReference.Dock = DockStyle.Fill;
            picReference.Name = "picReference";
            picReference.SizeMode = PictureBoxSizeMode.Zoom;
            picReference.TabIndex = 0;
            picReference.TabStop = false;
            picReference.DoubleClick += pic_DoubleClick;
            //
            // grpImg3
            //
            grpImg3.Controls.Add(picCorrected);
            grpImg3.Dock = DockStyle.Fill;
            grpImg3.Name = "grpImg3";
            grpImg3.TabIndex = 2;
            grpImg3.TabStop = false;
            grpImg3.Text = "③ 色彩校正 I_CC";
            //
            // picCorrected
            //
            picCorrected.BackColor = Color.FromArgb(32, 32, 32);
            picCorrected.Dock = DockStyle.Fill;
            picCorrected.Name = "picCorrected";
            picCorrected.SizeMode = PictureBoxSizeMode.Zoom;
            picCorrected.TabIndex = 0;
            picCorrected.TabStop = false;
            picCorrected.DoubleClick += pic_DoubleClick;
            //
            // grpImg4
            //
            grpImg4.Controls.Add(picIllumination);
            grpImg4.Dock = DockStyle.Fill;
            grpImg4.Name = "grpImg4";
            grpImg4.TabIndex = 3;
            grpImg4.TabStop = false;
            grpImg4.Text = "④ 光照圖 T（權重 I_W）";
            //
            // picIllumination
            //
            picIllumination.BackColor = Color.FromArgb(32, 32, 32);
            picIllumination.Dock = DockStyle.Fill;
            picIllumination.Name = "picIllumination";
            picIllumination.SizeMode = PictureBoxSizeMode.Zoom;
            picIllumination.TabIndex = 0;
            picIllumination.TabStop = false;
            picIllumination.DoubleClick += pic_DoubleClick;
            //
            // grpImg5
            //
            grpImg5.Controls.Add(picGlobal);
            grpImg5.Dock = DockStyle.Fill;
            grpImg5.Name = "grpImg5";
            grpImg5.TabIndex = 4;
            grpImg5.TabStop = false;
            grpImg5.Text = "⑤ 全域對比 I_global";
            //
            // picGlobal
            //
            picGlobal.BackColor = Color.FromArgb(32, 32, 32);
            picGlobal.Dock = DockStyle.Fill;
            picGlobal.Name = "picGlobal";
            picGlobal.SizeMode = PictureBoxSizeMode.Zoom;
            picGlobal.TabIndex = 0;
            picGlobal.TabStop = false;
            picGlobal.DoubleClick += pic_DoubleClick;
            //
            // grpImg6
            //
            grpImg6.Controls.Add(picLocal);
            grpImg6.Dock = DockStyle.Fill;
            grpImg6.Name = "grpImg6";
            grpImg6.TabIndex = 5;
            grpImg6.TabStop = false;
            grpImg6.Text = "⑥ 局部對比 I_local";
            //
            // picLocal
            //
            picLocal.BackColor = Color.FromArgb(32, 32, 32);
            picLocal.Dock = DockStyle.Fill;
            picLocal.Name = "picLocal";
            picLocal.SizeMode = PictureBoxSizeMode.Zoom;
            picLocal.TabIndex = 0;
            picLocal.TabStop = false;
            picLocal.DoubleClick += pic_DoubleClick;
            //
            // grpImg7
            //
            grpImg7.Controls.Add(picWavelet);
            grpImg7.Dock = DockStyle.Fill;
            grpImg7.Name = "grpImg7";
            grpImg7.TabIndex = 6;
            grpImg7.TabStop = false;
            grpImg7.Text = "⑦ 小波子頻帶（輸出亮度）";
            //
            // picWavelet
            //
            picWavelet.BackColor = Color.FromArgb(32, 32, 32);
            picWavelet.Dock = DockStyle.Fill;
            picWavelet.Name = "picWavelet";
            picWavelet.SizeMode = PictureBoxSizeMode.Zoom;
            picWavelet.TabIndex = 0;
            picWavelet.TabStop = false;
            picWavelet.DoubleClick += pic_DoubleClick;
            //
            // grpImg8
            //
            grpImg8.Controls.Add(picOutput);
            grpImg8.Dock = DockStyle.Fill;
            grpImg8.Name = "grpImg8";
            grpImg8.TabIndex = 7;
            grpImg8.TabStop = false;
            grpImg8.Text = "⑧ WFAC 輸出";
            //
            // picOutput
            //
            picOutput.BackColor = Color.FromArgb(32, 32, 32);
            picOutput.Dock = DockStyle.Fill;
            picOutput.Name = "picOutput";
            picOutput.SizeMode = PictureBoxSizeMode.Zoom;
            picOutput.TabIndex = 0;
            picOutput.TabStop = false;
            picOutput.DoubleClick += pic_DoubleClick;
            //
            // txtLog
            //
            txtLog.Dock = DockStyle.Fill;
            txtLog.Font = new Font("Consolas", 9.5F);
            txtLog.Location = new Point(0, 0);
            txtLog.Multiline = true;
            txtLog.Name = "txtLog";
            txtLog.ReadOnly = true;
            txtLog.ScrollBars = ScrollBars.Both;
            txtLog.Size = new Size(1164, 223);
            txtLog.TabIndex = 0;
            txtLog.WordWrap = false;
            //
            // statusStrip
            //
            statusStrip.Items.AddRange(new ToolStripItem[] { lblStatus, progressBar });
            statusStrip.Location = new Point(0, 907);
            statusStrip.Name = "statusStrip";
            statusStrip.Size = new Size(1484, 24);
            statusStrip.TabIndex = 2;
            //
            // lblStatus
            //
            lblStatus.Name = "lblStatus";
            lblStatus.Size = new Size(1367, 19);
            lblStatus.Spring = true;
            lblStatus.Text = "就緒";
            lblStatus.TextAlign = ContentAlignment.MiddleLeft;
            //
            // progressBar
            //
            progressBar.MarqueeAnimationSpeed = 30;
            progressBar.Name = "progressBar";
            progressBar.Size = new Size(100, 18);
            progressBar.Style = ProgressBarStyle.Marquee;
            progressBar.Visible = false;
            //
            // openFileDialog1
            //
            openFileDialog1.Filter = "影像檔|*.png;*.jpg;*.jpeg;*.bmp;*.tif;*.tiff|所有檔案|*.*";
            //
            // Form1
            //
            AutoScaleDimensions = new SizeF(7F, 15F);
            AutoScaleMode = AutoScaleMode.Font;
            ClientSize = new Size(1484, 931);
            Controls.Add(splitMain);
            Controls.Add(pnlLeft);
            Controls.Add(statusStrip);
            MinimumSize = new Size(1100, 700);
            Name = "Form1";
            StartPosition = FormStartPosition.CenterScreen;
            Text = "WFAC — 小波分解融合優勢對比的水下影像增強（DIP 期末專題）";
            Load += Form1_Load;
            pnlLeft.ResumeLayout(false);
            grpCompare.ResumeLayout(false);
            grpParams.ResumeLayout(false);
            grpParams.PerformLayout();
            ((System.ComponentModel.ISupportInitialize)numLevels).EndInit();
            ((System.ComponentModel.ISupportInitialize)numAlphaFallback).EndInit();
            ((System.ComponentModel.ISupportInitialize)numAlphaLimit).EndInit();
            ((System.ComponentModel.ISupportInitialize)numLocalRadius).EndInit();
            ((System.ComponentModel.ISupportInitialize)numLambda).EndInit();
            ((System.ComponentModel.ISupportInitialize)numMu).EndInit();
            ((System.ComponentModel.ISupportInitialize)numGamma).EndInit();
            ((System.ComponentModel.ISupportInitialize)numAttRadius).EndInit();
            ((System.ComponentModel.ISupportInitialize)numDetailSigma).EndInit();
            ((System.ComponentModel.ISupportInitialize)numTau).EndInit();
            grpModules.ResumeLayout(false);
            grpModules.PerformLayout();
            grpFile.ResumeLayout(false);
            grpFile.PerformLayout();
            ((System.ComponentModel.ISupportInitialize)numMaxSide).EndInit();
            splitMain.Panel1.ResumeLayout(false);
            splitMain.Panel2.ResumeLayout(false);
            splitMain.Panel2.PerformLayout();
            ((System.ComponentModel.ISupportInitialize)splitMain).EndInit();
            splitMain.ResumeLayout(false);
            tlpImages.ResumeLayout(false);
            grpImg1.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picInput).EndInit();
            grpImg2.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picReference).EndInit();
            grpImg3.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picCorrected).EndInit();
            grpImg4.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picIllumination).EndInit();
            grpImg5.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picGlobal).EndInit();
            grpImg6.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picLocal).EndInit();
            grpImg7.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picWavelet).EndInit();
            grpImg8.ResumeLayout(false);
            ((System.ComponentModel.ISupportInitialize)picOutput).EndInit();
            statusStrip.ResumeLayout(false);
            statusStrip.PerformLayout();
            ResumeLayout(false);
            PerformLayout();
        }

        #endregion

        private Panel pnlLeft;
        private GroupBox grpFile;
        private Button btnOpen;
        private Button btnOpenRef;
        private Button btnSynth;
        private Label lblMaxSide;
        private NumericUpDown numMaxSide;
        private GroupBox grpModules;
        private CheckBox chkCTCC;
        private CheckBox chkGCIE;
        private CheckBox chkLCIE;
        private CheckBox chkWDIF;
        private GroupBox grpParams;
        private Label lblTau;
        private NumericUpDown numTau;
        private Label lblDetailSigma;
        private NumericUpDown numDetailSigma;
        private Label lblAttRadius;
        private NumericUpDown numAttRadius;
        private Label lblGamma;
        private NumericUpDown numGamma;
        private Label lblMu;
        private NumericUpDown numMu;
        private Label lblLambda;
        private NumericUpDown numLambda;
        private Label lblLocalRadius;
        private NumericUpDown numLocalRadius;
        private Label lblAlphaLimit;
        private NumericUpDown numAlphaLimit;
        private Label lblAlphaFallback;
        private NumericUpDown numAlphaFallback;
        private Label lblLevels;
        private NumericUpDown numLevels;
        private Label lblLowRule;
        private ComboBox cboLowRule;
        private Button btnRun;
        private Button btnReset;
        private GroupBox grpCompare;
        private ComboBox cboBaseline;
        private Button btnBaseline;
        private Button btnCompareAll;
        private Button btnSave;
        private SplitContainer splitMain;
        private TableLayoutPanel tlpImages;
        private GroupBox grpImg1;
        private PictureBox picInput;
        private GroupBox grpImg2;
        private PictureBox picReference;
        private GroupBox grpImg3;
        private PictureBox picCorrected;
        private GroupBox grpImg4;
        private PictureBox picIllumination;
        private GroupBox grpImg5;
        private PictureBox picGlobal;
        private GroupBox grpImg6;
        private PictureBox picLocal;
        private GroupBox grpImg7;
        private PictureBox picWavelet;
        private GroupBox grpImg8;
        private PictureBox picOutput;
        private TextBox txtLog;
        private StatusStrip statusStrip;
        private ToolStripStatusLabel lblStatus;
        private ToolStripProgressBar progressBar;
        private OpenFileDialog openFileDialog1;
        private FolderBrowserDialog folderBrowserDialog1;
        private ToolTip toolTip1;
    }
}
