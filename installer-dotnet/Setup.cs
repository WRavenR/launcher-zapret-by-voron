// LauncherZapretByVoron — modern dark single-file installer (.NET Framework, WinForms).
// Compiled with csc; payload (app + engine zip) is embedded as a managed resource, so the
// result is ONE exe that runs on any Windows (no .NET SDK / runtime download needed).
// Source is UTF-8; compile with /codepage:65001 so Cyrillic strings are read correctly.
using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using Microsoft.Win32;

// ---------------- localization ----------------
static class L
{
    public static int Lang = 0; // 0 = ru, 1 = en
    public static string T(string ru, string en) { return Lang == 0 ? ru : en; }
}

static class Program
{
    [STAThread]
    static void Main(string[] args)
    {
        bool silent = false;
        string renderPath = null;
        foreach (string a in args)
        {
            if (a == "/S" || a == "/silent") silent = true;
            if (a == "/EN") L.Lang = 1;
            if (a == "/RU") L.Lang = 0;
            if (a.StartsWith("/render:")) renderPath = a.Substring(8);
        }
        Application.EnableVisualStyles();
        try
        {
            if (renderPath != null)
            {
                SetupForm rf = new SetupForm();
                rf.Shown += delegate
                {
                    Bitmap bmp = new Bitmap(rf.Width, rf.Height);
                    rf.DrawToBitmap(bmp, new Rectangle(0, 0, rf.Width, rf.Height));
                    bmp.Save(renderPath);
                    rf.Close();
                };
                Application.Run(rf);
                return;
            }
            if (silent) { Installer.Run(delegate(string m) { }); return; }
            Application.Run(new SetupForm());
        }
        catch (Exception ex)
        {
            try { File.WriteAllText(Path.Combine(Path.GetTempPath(), "lzv_installer_err.log"), ex.ToString()); } catch { }
        }
    }
}

// ---------------- installer core ----------------
static class Installer
{
    public const string AppGuid = "B7E4A9C2-5D1F-4E8A-9C3B-2F6A1D8E4B75";
    public const string AppVersion = "1.5.0";

    public static string OverrideTarget = null;
    public static string Target
    {
        get
        {
            if (!string.IsNullOrEmpty(OverrideTarget)) return OverrideTarget;
            return Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "Programs", "LauncherZapretByVoron");
        }
    }
    public static string ExePath
    {
        get { return Path.Combine(Target, "LauncherZapretByVoron.exe"); }
    }

    // Reads the embedded payload zip from the manifest resources.
    static byte[] ReadPayload()
    {
        foreach (string name in typeof(Installer).Assembly.GetManifestResourceNames())
        {
            if (name.IndexOf("payload", StringComparison.OrdinalIgnoreCase) >= 0)
            {
                using (Stream s = typeof(Installer).Assembly.GetManifestResourceStream(name))
                {
                    MemoryStream ms = new MemoryStream();
                    s.CopyTo(ms);
                    return ms.ToArray();
                }
            }
        }
        throw new Exception("payload resource not found");
    }

    static void RunPS(string script)
    {
        string f = Path.Combine(Path.GetTempPath(), "lzv_step.ps1");
        File.WriteAllText(f, script);
        ProcessStartInfo psi = new ProcessStartInfo();
        psi.FileName = "powershell.exe";
        psi.Arguments = "-NoProfile -ExecutionPolicy Bypass -File \"" + f + "\"";
        psi.WindowStyle = ProcessWindowStyle.Hidden;
        psi.UseShellExecute = false;
        psi.CreateNoWindow = true;
        Process p = Process.Start(psi);
        p.WaitForExit();
    }

    static string Quote(string s) { return "'" + s.Replace("'", "''") + "'"; }

    // --- previous-install detection (port of Inno FindPrevByAppId) ---
    public static bool PrevFound = false;
    public static string PrevDir = "";
    public static string PrevVer = "";

    // Scan HKLM(64), HKLM(WOW) and HKCU for the AppId uninstall key
    // (port of Inno FindPrevByAppId across all hives).
    public static void DetectPrev()
    {
        PrevFound = false; PrevDir = ""; PrevVer = "";
        string key = "{" + AppGuid + "}_is1";
        string[] roots = {
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\",
            "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\"
        };
        for (int i = 0; i < roots.Length; i++)
        {
            if (ReadFrom(roots[i] + key, ref PrevDir, ref PrevVer)) { PrevFound = true; return; }
        }
        try
        {
            using (RegistryKey k = Registry.CurrentUser.OpenSubKey(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\" + key))
            {
                if (k != null && ReadVals(k, ref PrevDir, ref PrevVer)) { PrevFound = true; }
            }
        }
        catch { }
    }

    static bool ReadFrom(string sub, ref string loc, ref string ver)
    {
        try
        {
            using (RegistryKey baseK = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, RegistryView.Registry64))
            using (RegistryKey k = baseK.OpenSubKey(sub))
            {
                if (k == null) return false;
                return ReadVals(k, ref loc, ref ver);
            }
        }
        catch { return false; }
    }

    static bool ReadVals(RegistryKey k, ref string loc, ref string ver)
    {
        object l = k.GetValue("InstallLocation");
        if (l == null || l.ToString().Length == 0) return false;
        loc = l.ToString();
        object v = k.GetValue("DisplayVersion");
        ver = (v == null) ? "" : v.ToString();
        return true;
    }

    public static void RunPSStop()
    {
        // Kill processes and stop services that keep the WinDivert kernel driver loaded;
        // a loaded driver file cannot be deleted/replaced. (Port of Inno InitializeSetup.)
        Run("taskkill /F /IM winws2.exe");
        Run("taskkill /F /IM winws.exe");
        Run("taskkill /F /IM LauncherZapretByVoron.exe");
        Run("net stop zapret");
        Run("net stop WinDivert");
        Run("net stop WinDivert14");
        System.Threading.Thread.Sleep(1200);
    }

    static void Run(string exe)
    {
        try
        {
            ProcessStartInfo psi = new ProcessStartInfo();
            psi.FileName = "cmd.exe";
            psi.Arguments = "/c " + exe;
            psi.WindowStyle = ProcessWindowStyle.Hidden;
            psi.UseShellExecute = false;
            psi.CreateNoWindow = true;
            Process p = Process.Start(psi);
            p.WaitForExit();
        }
        catch { }
    }

    public static void Run(Action<string> log)
    {
        string target = Target;
        log(L.T("Распаковка…", "Extracting…"));
        byte[] payload = ReadPayload();
        string tmpZip = Path.Combine(Path.GetTempPath(), "lzv_payload_" + AppGuid + ".zip");
        File.WriteAllBytes(tmpZip, payload);
        string tmpDir = Path.Combine(Path.GetTempPath(), "lzv_extract_" + AppGuid);
        if (Directory.Exists(tmpDir)) Directory.Delete(tmpDir, true);
        Directory.CreateDirectory(tmpDir);
        RunPS("Expand-Archive -LiteralPath " + Quote(tmpZip) + " -DestinationPath " + Quote(tmpDir) + " -Force");

        string srcApp = Path.Combine(tmpDir, "LauncherZapretByVoron");
        if (!Directory.Exists(srcApp)) srcApp = tmpDir; // fallback if zip layout differs

        log(L.T("Копирование файлов…", "Copying files…"));
        RunPSStop(); // stop WinDivert/zapret so the locked engine files can be replaced
        if (Directory.Exists(target)) Directory.Delete(target, true);
        CopyTree(srcApp, target);

        log(L.T("Ярлыки…", "Shortcuts…"));
        string exe = Path.Combine(target, "LauncherZapretByVoron.exe");
        string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
        string commonDesktop = Environment.GetFolderPath(Environment.SpecialFolder.CommonDesktopDirectory);
        string startMenu = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.StartMenu), "Programs");
        RunPS(
            "Remove-Item -Force -ErrorAction SilentlyContinue " + Quote(Path.Combine(desktop, "LauncherZapretByVoron.lnk")) + ";" +
            "Remove-Item -Force -ErrorAction SilentlyContinue " + Quote(Path.Combine(commonDesktop, "LauncherZapretByVoron.lnk")) + ";" +
            "Remove-Item -Force -ErrorAction SilentlyContinue " + Quote(Path.Combine(startMenu, "LauncherZapretByVoron.lnk")) + ";" +
            "$ws=New-Object -ComObject WScript.Shell;" +
            "$l=$ws.CreateShortcut(" + Quote(Path.Combine(desktop, "LauncherZapretByVoron.lnk")) + ");" +
            "$l.TargetPath=" + Quote(exe) + ";$l.IconLocation=" + Quote(exe + ",0") + ";$l.Save();" +
            "if(-not(Test-Path " + Quote(startMenu) + ")){New-Item -ItemType Directory -Force " + Quote(startMenu) + " | Out-Null};" +
            "$s=$ws.CreateShortcut(" + Quote(Path.Combine(startMenu, "LauncherZapretByVoron.lnk")) + ");" +
            "$s.TargetPath=" + Quote(exe) + ";$s.IconLocation=" + Quote(exe + ",0") + ";$s.Save();");

        log(L.T("Реестр…", "Registry…"));
        using (RegistryKey k = Registry.CurrentUser.CreateSubKey(
            @"Software\Microsoft\Windows\CurrentVersion\Uninstall\{" + AppGuid + "}_is1"))
        {
            k.SetValue("DisplayName", "LauncherZapretByVoron");
            k.SetValue("DisplayVersion", AppVersion);
            k.SetValue("InstallLocation", target);
            k.SetValue("Publisher", "Voron");
        }

        try { File.Delete(tmpZip); } catch { }
        try { Directory.Delete(tmpDir, true); } catch { }
        log(L.T("Готово", "Done"));
    }

    static void CopyTree(string src, string dst)
    {
        Directory.CreateDirectory(dst);
        foreach (string dir in Directory.GetDirectories(src))
        {
            CopyTree(dir, Path.Combine(dst, Path.GetFileName(dir)));
        }
        foreach (string file in Directory.GetFiles(src))
        {
            File.Copy(file, Path.Combine(dst, Path.GetFileName(file)), true);
        }
    }
}

// ---------------- UI helpers ----------------
sealed class RoundedButton : Button
{
    public RoundedButton()
    {
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                 ControlStyles.OptimizedDoubleBuffer, true);
        FlatStyle = FlatStyle.Flat;
        FlatAppearance.BorderSize = 0;
    }
    protected override void OnPaint(PaintEventArgs e)
    {
        e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
        using (GraphicsPath p = Round(this.ClientRectangle, 9))
        {
            e.Graphics.FillPath(new SolidBrush(BackColor), p);
            TextRenderer.DrawText(e.Graphics, Text, Font, this.ClientRectangle,
                ForeColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
        }
    }
    static GraphicsPath Round(Rectangle r, int rad)
    {
        GraphicsPath p = new GraphicsPath();
        int d = rad * 2;
        p.AddArc(r.X, r.Y, d, d, 180, 90);
        p.AddArc(r.Right - d, r.Y, d, d, 270, 90);
        p.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
        p.AddArc(r.X, r.Bottom - d, d, d, 90, 90);
        p.CloseFigure();
        return p;
    }
    protected override void OnSizeChanged(EventArgs e)
    {
        base.OnSizeChanged(e);
        using (GraphicsPath p = Round(new Rectangle(0, 0, Width, Height), 9)) Region = new Region(p);
    }
}

sealed class DarkProgress : Control
{
    public int Percent = 0;
    public DarkProgress()
    {
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                 ControlStyles.OptimizedDoubleBuffer, true);
        Height = 6;
    }
    protected override void OnPaint(PaintEventArgs e)
    {
        e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
        using (SolidBrush track = new SolidBrush(Color.FromArgb(38, 44, 54)))
        using (SolidBrush fill = new SolidBrush(Color.FromArgb(79, 140, 255)))
        {
            e.Graphics.FillRectangle(track, new Rectangle(0, 0, Width, Height));
            int w = (int)(Width * Math.Min(100, Math.Max(0, Percent)) / 100.0);
            e.Graphics.FillRectangle(fill, new Rectangle(0, 0, w, Height));
        }
    }
}

// ---------------- main form ----------------
sealed class SetupForm : Form
{
    [DllImport("user32.dll")] static extern bool ReleaseCapture();
    [DllImport("user32.dll")] static extern IntPtr SendMessage(IntPtr hWnd, int msg, IntPtr w, IntPtr l);

    RoundedButton btnInstall, btnClose, btnBrowse;
    Button langRu, langEn;
    DarkProgress progress;
    Label status, title, sub, pathTitle, pathValue, info;
    bool done = false;

    public SetupForm()
    {
        FormBorderStyle = FormBorderStyle.None;
        AutoScaleMode = AutoScaleMode.None; // fixed layout: never reflows/clips at any DPI
        BackColor = Color.FromArgb(11, 18, 32);
        ForeColor = Color.FromArgb(231, 234, 240);
        Font = new Font("Segoe UI", 9F);
        ClientSize = new Size(460, 320);
        StartPosition = FormStartPosition.CenterScreen;

        Panel head = new Panel();
        head.BackColor = Color.Transparent;
        head.Dock = DockStyle.Top;
        head.Height = 76;
        head.MouseDown += Drag;
        Controls.Add(head);

        title = new Label();
        title.AutoSize = false;
        title.Text = "LauncherZapretByVoron";
        title.Font = new Font("Segoe UI", 14F, FontStyle.Bold);
        title.ForeColor = Color.FromArgb(231, 234, 240);
        title.SetBounds(76, 16, 244, 30);
        head.Controls.Add(title);

        sub = new Label();
        sub.AutoSize = false;
        sub.Font = new Font("Segoe UI", 9.5F);
        sub.ForeColor = Color.FromArgb(139, 148, 163);
        sub.SetBounds(78, 44, 300, 20);
        head.Controls.Add(sub);

        // language switch — standard flat buttons (no custom Region, so they never clip)
        langRu = new Button();
        langRu.Text = "RU"; langRu.SetBounds(322, 12, 36, 26);
        langRu.FlatStyle = FlatStyle.Flat; langRu.FlatAppearance.BorderSize = 0;
        langRu.Anchor = AnchorStyles.Top | AnchorStyles.Right;
        langRu.Font = new Font("Segoe UI", 8.5F, FontStyle.Bold);
        langRu.Click += delegate { L.Lang = 0; ApplyLanguage(); };
        head.Controls.Add(langRu);
        langEn = new Button();
        langEn.Text = "EN"; langEn.SetBounds(362, 12, 36, 26);
        langEn.FlatStyle = FlatStyle.Flat; langEn.FlatAppearance.BorderSize = 0;
        langEn.Anchor = AnchorStyles.Top | AnchorStyles.Right;
        langEn.Font = new Font("Segoe UI", 8.5F, FontStyle.Bold);
        langEn.Click += delegate { L.Lang = 1; ApplyLanguage(); };
        head.Controls.Add(langEn);

        Button x = new Button();
        x.Text = "✕";
        x.FlatStyle = FlatStyle.Flat; x.FlatAppearance.BorderSize = 0;
        x.BackColor = Color.FromArgb(11, 18, 32);
        x.ForeColor = Color.FromArgb(139, 148, 163);
        x.SetBounds(412, 10, 30, 30);
        x.Anchor = AnchorStyles.Top | AnchorStyles.Right;
        x.Click += delegate { Close(); };
        head.Controls.Add(x);

        // detection result (inline, like the old Inno InfoLabel)
        info = new Label();
        info.AutoSize = false;
        info.Font = new Font("Segoe UI", 8.5F);
        info.ForeColor = Color.FromArgb(53, 192, 122);
        info.SetBounds(28, 80, 404, 16);
        Controls.Add(info);

        // install folder (shown BEFORE the install button so the user sees where it goes)
        pathTitle = new Label();
        pathTitle.AutoSize = false;
        pathTitle.Font = new Font("Segoe UI", 8.5F);
        pathTitle.ForeColor = Color.FromArgb(139, 148, 163);
        pathTitle.SetBounds(28, 100, 250, 18);
        Controls.Add(pathTitle);

        pathValue = new Label();
        pathValue.AutoSize = false;
        pathValue.Font = new Font("Segoe UI", 9F);
        pathValue.ForeColor = Color.FromArgb(122, 162, 247);
        pathValue.SetBounds(28, 118, 330, 36);
        Controls.Add(pathValue);

        btnBrowse = new RoundedButton();
        btnBrowse.Text = "Обзор…";
        btnBrowse.BackColor = Color.FromArgb(23, 27, 34);
        btnBrowse.ForeColor = Color.FromArgb(231, 234, 240);
        btnBrowse.Font = new Font("Segoe UI", 8.5F);
        btnBrowse.SetBounds(366, 114, 66, 30);
        btnBrowse.Anchor = AnchorStyles.Top | AnchorStyles.Right;
        btnBrowse.Click += Browse;
        Controls.Add(btnBrowse);

        status = new Label();
        status.AutoSize = false;
        status.SetBounds(28, 160, 404, 40);
        Controls.Add(status);

        progress = new DarkProgress();
        progress.SetBounds(28, 210, 404, 6);
        progress.Visible = false; // hidden until an install actually starts
        Controls.Add(progress);

        btnInstall = new RoundedButton();
        btnInstall.BackColor = Color.FromArgb(29, 78, 216);
        btnInstall.ForeColor = Color.White;
        btnInstall.Font = new Font("Segoe UI", 10F, FontStyle.Bold);
        btnInstall.SetBounds(28, 240, 180, 40);
        btnInstall.Click += Install;
        Controls.Add(btnInstall);

        btnClose = new RoundedButton();
        btnClose.BackColor = Color.FromArgb(23, 27, 34);
        btnClose.ForeColor = Color.FromArgb(231, 234, 240);
        btnClose.SetBounds(220, 240, 120, 40);
        btnClose.Click += delegate { Close(); };
        Controls.Add(btnClose);

        // Detect a previously installed copy (port of Inno detection) and prefill.
        Installer.DetectPrev();
        if (Installer.PrevFound && Installer.PrevDir.Length > 0)
        {
            Installer.OverrideTarget = Installer.PrevDir;
        }

        ApplyLanguage();
    }

    void UpdateInfo()
    {
        if (Installer.PrevFound)
        {
            string ver = Installer.PrevVer.Length == 0 ? "?" : Installer.PrevVer;
            info.Text = L.T("Обнаружена установленная копия v", "Existing copy v") + ver +
                L.T(" — обновление заменит файлы в папке выше.", " — update will replace files in the folder above.");
            info.ForeColor = Color.FromArgb(53, 192, 122);
        }
        else
        {
            info.Text = L.T("Ранее установленная копия не найдена — чистая установка.",
                            "No previous copy found — clean install.");
            info.ForeColor = Color.FromArgb(139, 148, 163);
        }
    }

    void ApplyLanguage()
    {
        sub.Text = L.T("установщик · ", "installer · ") + Installer.AppVersion;
        btnInstall.Text = done ? L.T("Запустить", "Launch") : L.T("Установить", "Install");
        btnClose.Text = L.T("Отмена", "Cancel");
        pathTitle.Text = L.T("Папка установки:", "Install folder:");
        pathValue.Text = Installer.Target;
        btnBrowse.Text = L.T("Обзор…", "Browse…");
        if (!done)
        {
            status.Text = L.T("Нажмите «Установить», чтобы продолжить.", "Click “Install” to continue.");
            status.ForeColor = Color.FromArgb(139, 148, 163);
        }
        langRu.BackColor = L.Lang == 0 ? Color.FromArgb(29, 78, 216) : Color.FromArgb(23, 27, 34);
        langRu.ForeColor = Color.White;
        langEn.BackColor = L.Lang == 1 ? Color.FromArgb(29, 78, 216) : Color.FromArgb(23, 27, 34);
        langEn.ForeColor = Color.White;
        UpdateInfo();
    }

    void Browse(object s, EventArgs e)
    {
        FolderBrowserDialog d = new FolderBrowserDialog();
        if (d.ShowDialog() == DialogResult.OK)
        {
            Installer.OverrideTarget = d.SelectedPath;
            pathValue.Text = d.SelectedPath;
        }
    }

    void Drag(object s, MouseEventArgs e)
    {
        if (e.Button == MouseButtons.Left)
        {
            ReleaseCapture();
            SendMessage(Handle, 0xA1, new IntPtr(0x2), IntPtr.Zero);
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        base.OnPaint(e);
        e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
        DrawLogo(e.Graphics, 24, 16, 44);
        using (GraphicsPath p = Round(new Rectangle(0, 0, Width, Height), 12)) Region = new Region(p);
    }

    static GraphicsPath Round(Rectangle r, int rad)
    {
        GraphicsPath g = new GraphicsPath();
        int d = rad * 2;
        g.AddArc(r.X, r.Y, d, d, 180, 90);
        g.AddArc(r.Right - d, r.Y, d, d, 270, 90);
        g.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
        g.AddArc(r.X, r.Bottom - d, d, d, 90, 90);
        g.CloseFigure();
        return g;
    }

    static void DrawLogo(Graphics g, float x, float y, float s)
    {
        float[][] V = new float[][] {
            new float[]{120,120},new float[]{256,408},new float[]{392,120},
            new float[]{312,120},new float[]{256,292},new float[]{200,120} };
        float[][] B = new float[][] {
            new float[]{312,88},new float[]{212,272},new float[]{272,272},
            new float[]{236,424},new float[]{352,224},new float[]{288,224},new float[]{340,88} };
        PointF[] pv = ToPts(V, x, y, s / 512f);
        PointF[] pb = ToPts(B, x, y, s / 512f);
        using (GraphicsPath gv = new GraphicsPath())
        {
            gv.AddPolygon(pv);
            using (LinearGradientBrush br = new LinearGradientBrush(
                new RectangleF(x, y, s, s), Color.FromArgb(34, 211, 238),
                Color.FromArgb(37, 99, 235), LinearGradientMode.ForwardDiagonal))
                g.FillPath(br, gv);
        }
        using (GraphicsPath gb = new GraphicsPath())
        {
            gb.AddPolygon(pb);
            g.FillPath(new SolidBrush(Color.FromArgb(250, 201, 21)), gb);
        }
    }

    static PointF[] ToPts(float[][] src, float x, float y, float s)
    {
        PointF[] r = new PointF[src.Length];
        for (int i = 0; i < src.Length; i++) r[i] = new PointF(x + src[i][0] * s, y + src[i][1] * s);
        return r;
    }

    void Install(object s, EventArgs e)
    {
        if (done) // launch the app
        {
            try
            {
                string exe = Installer.ExePath;
                if (File.Exists(exe)) Process.Start(exe);
                Close();
            }
            catch { }
            return;
        }
        btnInstall.Enabled = false;
        progress.Visible = true;
        status.ForeColor = Color.FromArgb(231, 234, 240);
        progress.Percent = 10; progress.Invalidate();
        try
        {
            Installer.Run(delegate(string m)
            {
                status.Text = m;
                status.Invalidate();
                progress.Percent += 18;
                if (progress.Percent > 90) progress.Percent = 90;
                progress.Invalidate();
                Application.DoEvents();
            });
            done = true;
            status.Text = L.T("Установка завершена. Ярлык на рабочем столе создан.",
                              "Installation complete. Desktop shortcut created.");
            status.ForeColor = Color.FromArgb(53, 192, 122);
            btnInstall.Text = L.T("Запустить", "Launch");
            btnInstall.Enabled = true;
            progress.Percent = 100; progress.Invalidate();
        }
        catch (Exception ex)
        {
            status.Text = L.T("Ошибка: ", "Error: ") + ex.Message;
            status.ForeColor = Color.FromArgb(239, 90, 90);
            btnInstall.Enabled = true;
        }
    }
}