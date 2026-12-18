using System;
using System.Drawing;
using System.Windows.Forms;
using Microsoft.Win32;

namespace Aarvak
{
    internal sealed class Window : Form
    {
        readonly TextBox username = new TextBox();
        readonly TextBox password = new TextBox();
        readonly TextBox repeat = new TextBox();
        readonly Label title = new Label();
        readonly Label note = new Label();
        readonly Label status = new Label();
        readonly Label confirmation;
        readonly Label nameLabel;
        readonly Label passwordLabel;
        readonly Button action = new Button();
        readonly Session session;
        readonly Timer refresh = new Timer { Interval = 2000 };
        byte[] active;
        readonly Func<byte[]> readOwner;
        readonly Func<byte[], int> publish;
        readonly Color muted = Color.FromArgb(172, 189, 205);
        readonly Color mint = Color.FromArgb(114, 232, 198);
        bool setup;

        T Put<T>(T control, int y, int height, string text) where T : Control
        {
            control.SetBounds(40, y, 392, height);
            control.Text = text;
            Controls.Add(control);
            return control;
        }

        Label Field(TextBox box, string label, int y, bool secret)
        {
            var caption = Put(new Label(), y, 24, label);
            caption.ForeColor = muted;
            box.AccessibleName = label;
            box.UseSystemPasswordChar = secret;
            box.Font = new Font("Segoe UI", 13);
            box.BackColor = Color.FromArgb(235, 241, 244);
            box.ForeColor = Color.FromArgb(17, 32, 45);
            Put(box, y + 26, 32, "");
            return caption;
        }

        readonly string chatRoot;
        Chat chat;
        internal Window(Func<byte[]> read, Func<byte[], int> write, Session session, string root = null)
        {
            this.session = session;
            chatRoot = root;
            Shown += delegate { OpenChat(); };
            readOwner = read;
            publish = write;
            Text = "AARVAK  |  Bastion";
            Font = new Font("Segoe UI", 10);
            StartPosition = FormStartPosition.CenterScreen;
            FormBorderStyle = FormBorderStyle.FixedSingle;
            MaximizeBox = false;
            BackColor = Color.FromArgb(15, 26, 39);
            ForeColor = Color.White;
            ClientSize = new Size(472, 574);
            Put(new Label(), 30, 24, "A A R V A K     /     B A S T I O N").ForeColor = mint;
            Put(title, 66, 50, "").Font = new Font("Segoe UI", 22, FontStyle.Bold);
            Put(note, 124, 64, "").ForeColor = muted;
            nameLabel = Field(username, "Username", 194, false);
            passwordLabel = Field(password, "AARVAK password", 268, true);
            confirmation = Field(repeat, "Confirm password", 342, true);
            Put(action, 430, 48, "");
            action.FlatStyle = FlatStyle.Flat;
            action.FlatAppearance.BorderSize = 0;
            action.BackColor = mint;
            action.ForeColor = BackColor;
            action.Font = new Font("Segoe UI", 11, FontStyle.Bold);
            Put(status, 494, 70, "").ForeColor = Color.FromArgb(255, 197, 139);
            action.Click += Submit;
            AcceptButton = action;
            refresh.Tick += CheckSession;
            Activated += CheckSession;
            Disposed += delegate { refresh.Dispose(); };
            var record = readOwner();
            byte[] restored = session.Resume(record);
            if (restored != null) ShowSignedIn(restored);
            else
            {
                ShowMode(record == null);
                if (record != null && session.NeedsSpelling(record))
                    note.Text = "Use your original username capitalization once. After this sign-in, any capitalization will work.";
            }
        }

        void ShowSignedIn(byte[] token)
        {
            active = token;
            setup = false;
            username.Clear();
            password.Clear();
            repeat.Clear();
            nameLabel.Visible = username.Visible = passwordLabel.Visible = password.Visible = false;
            confirmation.Visible = repeat.Visible = false;
            title.Text = "Signed in";
            note.Text = "You’ll stay signed in on this Windows account until you sign out, even after a restart.";
            action.Text = "Sign out";
            action.Top = 202;
            status.Top = 266;
            status.Text = "";
            ClientSize = new Size(472, 344);
            AcceptButton = null;
            ActiveControl = null;
            refresh.Start();
            if (Visible) BeginInvoke(new Action(OpenChat));
        }

        bool Authorized()
        {
            try
            {
                byte[] current = session.Resume(readOwner());
                return active != null && current != null && Aarvak.Owner.Same(active, current);
            }
            catch (Exception) { return false; }
        }

        void OpenChat()
        {
            if (chatRoot == null || chat != null || !Authorized()) return;
            chat = new Chat(chatRoot, Authorized, () => session.Handshake(readOwner(), active));
            chat.Dock = DockStyle.Fill;
            Controls.Add(chat);
            chat.BringToFront();
            action.Parent = chat;
            action.Dock = DockStyle.Bottom;
            action.Height = 38;
            FormBorderStyle = FormBorderStyle.Sizable;
            MaximizeBox = true;
            MinimumSize = new Size(730, 520);
            ClientSize = new Size(980, 660);
            CenterToScreen();
            chat.Start();
        }

        void CheckSession(object sender, EventArgs args)
        {
            if (active == null) return;
            try
            {
                byte[] current = session.Resume(readOwner());
                if (current != null && Aarvak.Owner.Same(active, current)) return;
            }
            catch (Exception) { /* Fail closed on loss of access to either record. */ }
            ShowMode(false);
            status.Text = "Session ended. Sign in again.";
        }

        void ShowMode(bool first)
        {
            if (chat != null)
            {
                action.Dock = DockStyle.None;
                action.Parent = this;
                action.SetBounds(40, 202, 392, 48);
                chat.Dispose();
                chat = null;
                WindowState = FormWindowState.Normal;
                MinimumSize = Size.Empty;
                FormBorderStyle = FormBorderStyle.FixedSingle;
                MaximizeBox = false;
            }
            setup = first;
            refresh.Stop();
            active = null;
            ClientSize = new Size(472, first ? 574 : 504);
            action.Top = first ? 430 : 360;
            status.Top = action.Top + 64;
            AcceptButton = action;
            password.Clear();
            repeat.Clear();
            username.Clear();
            nameLabel.Visible = username.Visible = passwordLabel.Visible = password.Visible = true;
            confirmation.Visible = repeat.Visible = first;
            title.Text = first ? "Create your account" : "Welcome back";
            note.Text = first ? "Choose a separate AARVAK password. Windows will ask for one-time approval. Use this same Windows account."
                              : "Username capitalization doesn’t matter. Your password is case-sensitive. Sign out to end the saved session.";
            action.Text = first ? "Create account" : "Sign in";
            status.Text = "";
            ActiveControl = username;
        }

        void Submit(object sender, EventArgs args)
        {
            if (active != null)
            {
                try { session.SignOut(); ShowMode(false); }
                catch (Exception) { status.Text = "Could not remove the saved session. Try signing out again."; }
                return;
            }
            if (!Aarvak.Owner.Valid(username.Text, password.Text))
            {
                status.Text = "Enter your username and password.";
                return;
            }
            if (setup && password.Text != repeat.Text)
            {
                status.Text = "The passwords do not match.";
                repeat.Clear();
                repeat.Focus();
                return;
            }
            action.Enabled = false;
            UseWaitCursor = true;
            try
            {
                var record = readOwner();
                var sid = Aarvak.Owner.Current();
                if (setup)
                {
                    if (record != null) { ShowMode(false); return; }
                    byte[] pending = Aarvak.Owner.Create(sid, username.Text, password.Text);
                    password.Clear();
                    repeat.Clear();
                    if (publish(pending) != 0 || !Aarvak.Owner.Same(pending, readOwner()))
                    {
                        status.Text = "Setup could not be confirmed. Reopen the app and approve with the same Windows account.";
                        return;
                    }
                    ShowMode(false);
                    note.Text = "Account created. Sign in with your new AARVAK username and password.";
                }
                else
                {
                    byte[] token = record == null ? null : session.SignIn(record, username.Text, password.Text);
                    if (token != null) ShowSignedIn(token);
                    else status.Text = "Sign-in failed. Check the username and password.";
                }
            }
            catch (System.ComponentModel.Win32Exception e)
            {
                status.Text = e.NativeErrorCode == 1223 ? "Windows approval cancelled." : "Windows could not start setup.";
            }
            catch (Exception)
            {
                status.Text = "Unable to verify local account state. Close the app and check your Windows account.";
            }
            finally
            {
                password.Clear();
                repeat.Clear();
                action.Enabled = true;
                UseWaitCursor = false;
            }
        }

        [STAThread]
        static int Main(string[] args)
        {
            try
            {
                if (args.Length == 3 && args[0] == "--seal") return Store.Seal(args[1], args[2]);
                if (args.Length != 0) return 2;
                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                if (Aarvak.Owner.Elevated())
                {
                    MessageBox.Show("Open AARVAK normally. Only the one-time approval runs as administrator.", "AARVAK");
                    return 2;
                }
                using (var key = Registry.CurrentUser.CreateSubKey(@"Software\AARVAK\Bastion"))
                    Application.Run(new Window(Store.Current, Store.Request, new Session(key), System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Aarvak", "Chat")));
                return 0;
            }
            catch (Exception)
            {
                if (args.Length == 0)
                    MessageBox.Show("The local account record could not be verified. Setup will remain closed.", "AARVAK");
                return 1;
            }
        }
    }
}
