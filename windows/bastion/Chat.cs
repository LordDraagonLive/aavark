using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using System;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Windows.Forms;

namespace Aarvak
{
    internal sealed class Chat : Panel
    {
        readonly string root;
        readonly Func<bool> valid;
        readonly Func<string> handshake;
        internal readonly WebView2 browser = new WebView2();
        readonly Label notice = new Label();
        Process core;
        bool closed;

        internal Chat(string root, Func<bool> valid, Func<string> handshake)
        {
            this.root = root;
            this.valid = valid;
            this.handshake = handshake;
            browser.Dock = DockStyle.Fill;
            notice.Dock = DockStyle.Fill;
            notice.TextAlign = System.Drawing.ContentAlignment.MiddleCenter;
            notice.Text = "Opening local chat...";
            Controls.Add(notice);
            Controls.Add(browser);
        }

        void Fail()
        {
            if (closed) return;
            notice.Text = "Local chat unavailable. Close other AARVAK windows and reopen the app.";
            notice.Visible = true;
            notice.BringToFront();
            browser.Visible = false;
        }

        internal async void Start()
        {
            try
            {
                string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
                string app = AppDomain.CurrentDomain.BaseDirectory;
                string desktop = Path.GetFullPath(Path.Combine(app, "..", "..", "desktop"));
                Directory.CreateDirectory(root);
                var environment = await CoreWebView2Environment.CreateAsync(null, Path.Combine(root, "View"));
                if (closed || !valid()) return;
                await browser.EnsureCoreWebView2Async(environment);
                if (closed || !valid()) return;
                var view = browser.CoreWebView2;
                view.Settings.AreDevToolsEnabled = false;
                view.Settings.AreDefaultContextMenusEnabled = false;
                view.Settings.AreHostObjectsAllowed = false;
                view.Settings.AreBrowserAcceleratorKeysEnabled = false;
                view.Settings.IsPasswordAutosaveEnabled = false;
                view.Settings.IsGeneralAutofillEnabled = false;
                view.PermissionRequested += (s,e) => e.State = CoreWebView2PermissionState.Deny;
                view.NewWindowRequested += (s,e) => e.Handled = true;
                view.DownloadStarting += (s,e) => e.Cancel = true;
                view.FrameNavigationStarting += (s,e) => e.Cancel = true;
                bool first = true;
                view.NavigationStarting += (s,e) => {
                    // NavigateToString starts as data:text/html and commits as about:blank.
                    e.Cancel = !first || !e.Uri.StartsWith("data:text/html;charset=utf-8;base64,",StringComparison.OrdinalIgnoreCase);
                    first = false;
                };
                view.AddWebResourceRequestedFilter("*", CoreWebView2WebResourceContext.All);
                view.WebResourceRequested += (s,e) => {
                    if (e.Request.Uri != "about:blank")
                        e.Response = environment.CreateWebResourceResponse(null,403,"Denied","");
                };
                var info = new ProcessStartInfo(Path.Combine(desktop,"target","debug","aarvak-chat.exe"));
                info.UseShellExecute = false;
                info.CreateNoWindow = true;
                info.RedirectStandardInput = info.RedirectStandardOutput = true;
                info.StandardOutputEncoding = new UTF8Encoding(false);
                info.EnvironmentVariables.Clear();
                foreach (string key in new[]{"SystemRoot","COMSPEC","USERPROFILE","APPDATA","TEMP","TMP"})
                    info.EnvironmentVariables[key] = Environment.GetEnvironmentVariable(key);
                info.EnvironmentVariables["PATH"] = Environment.SystemDirectory;
                info.EnvironmentVariables["AARVAK_ROOT"] = root;
                info.EnvironmentVariables["AARVAK_DESKTOP"] = desktop;
                info.EnvironmentVariables["AARVAK_NODE"] = Path.Combine(local,@"Programs\Aarvak-Node\node-v26.15.0-win-x64\node.exe");
                info.EnvironmentVariables["AARVAK_PG"] = Path.Combine(local,@"Aarvak-P0-04\pgsql\bin");
                string auth = handshake();
                core = Process.Start(info);
                var pipe = new StreamWriter(core.StandardInput.BaseStream,new UTF8Encoding(false));
                pipe.AutoFlush = true;
                pipe.WriteLine(auth);
                core.OutputDataReceived += (s,e) => {
                    if (closed) return;
                    try {
                        BeginInvoke(new Action(delegate {
                            if (closed) return;
                            try {
                                if (e.Data == null || !valid() || view.Source != "about:blank") { Fail(); return; }
                                view.PostWebMessageAsJson(e.Data);
                            } catch (Exception) { Fail(); }
                        }));
                    } catch (InvalidOperationException) { }
                };
                view.WebMessageReceived += (s,e) => {
                    if (closed || e.Source != "about:blank" || !valid()) return;
                    try {
                        string frame = e.WebMessageAsJson;
                        if (frame.Length > 32000 || frame.Contains("\n") || frame.Contains("\r")) { Fail(); return; }
                        pipe.WriteLine(frame);
                    } catch (Exception) { Fail(); }
                };
                core.BeginOutputReadLine();
                notice.Visible = false;
                view.NavigateToString(File.ReadAllText(Path.Combine(desktop,"target","chat.html")));
            }
            catch (Exception) { Fail(); }
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing && !closed)
            {
                closed = true;
                if (core != null)
                {
                    try { core.StandardInput.Close(); }
                    catch (IOException) { }
                    core.Dispose();
                }
            }
            base.Dispose(disposing);
        }
    }
}
