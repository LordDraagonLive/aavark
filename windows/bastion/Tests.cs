using System;
using System.Diagnostics;
using System.Reflection;
using System.IO;
using System.IO.MemoryMappedFiles;
using System.Linq;
using System.Security.AccessControl;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Win32;

namespace Aarvak
{
    internal static class Tests
    {
        static void Require(bool ok, string label)
        {
            if (!ok) throw new InvalidOperationException(label);
            Console.WriteLine("PASS " + label);
        }

        static void Reject<T>(Action op, string label) where T: Exception
        {
            try { op(); }
            catch (T) { Require(true, label); return; }
            throw new InvalidOperationException(label);
        }

        [STAThread]
        static int Main(string[] args)
        {
            try
            {
                if (args.Length == 2)
                {
                    string path = @"Software\AARVAK-Test-" + Guid.ParseExact(args[0], "N").ToString("N");
                    using (var key = Registry.CurrentUser.OpenSubKey(path))
                    using (var app = new Window(() => (byte[])key.GetValue("Fixture"), b => 1, new Session(key)))
                        return app.Controls.OfType<Button>().Single().Text == args[1] ? 0 : 2;
                }
                Run();
                return 0;
            }
            catch (Exception err)
            {
                Console.Error.WriteLine("FAIL " + err.GetType().Name + err.StackTrace);
                return 1;
            }
        }

        static void Restart(string id, string expected)
        {
            var info = new ProcessStartInfo(Assembly.GetExecutingAssembly().Location,
                                            id + " \"" + expected + "\"");
            info.UseShellExecute = false;
            info.CreateNoWindow = true;
            using (var child = Process.Start(info))
                Require(child.WaitForExit(10000) && child.ExitCode == 0, "new process shows " + expected);
        }

        static void SessionChecks(RegistryKey key, string id)
        {
            var sid = Owner.Current();
            var secret = Guid.NewGuid().ToString("N") + "a";
            var legacy = Owner.Encode(sid, "FiXture", secret, 1);
            var other = Owner.Create(sid, "FiXture", secret);
            var local = new Session(key);
            key.SetValue("Fixture", legacy);
            Require(local.NeedsSpelling(legacy) && local.SignIn(legacy,"fixture",secret) == null,
                    "legacy digest needs original spelling");
            Require(local.SignIn(legacy,"FiXture",secret.ToUpperInvariant()) == null &&
                    local.Resume(legacy) == null && local.NeedsSpelling(legacy), "bad password cannot migrate");
            byte[] active = local.SignIn(legacy,"FiXture",secret);
            Require(active != null && !local.NeedsSpelling(legacy) && Owner.Same(active, local.Resume(legacy)),
                    "legacy spelling saved after successful login");
            Restart(id,"Sign out");
            Require(local.Resume(null) == null && local.Resume(other) == null, "no session transfer to replacement");
            local.SignOut();
            Restart(id,"Sign in");
            Require(local.SignIn(legacy,"fixture",secret.ToUpperInvariant()) == null &&
                    local.SignIn(legacy,"different",secret) == null, "legacy password case and username checked");
            var fresh = local.SignIn(legacy,"FIXTURE",secret);
            Require(fresh != null && !Owner.Same(active, fresh), "case-insensitive re-login rotates token");
            local.SignOut();
            Require(local.SignIn(legacy,"fixture",secret) != null, "lowercase login after sign-out");
            byte[] blob = (byte[])key.GetValue("Session.v1");
            blob[blob.Length / 2] ^= 1;
            key.SetValue("Session.v1",blob);
            Restart(id,"Sign in");
            Require(local.Resume(legacy) == null, "tampered session rejected");
            local.SignOut();
            Require(local.SignIn(other,"fIXture",secret) != null, "new record ignores username case immediately");
            local.SignOut();
        }

        static void Run()
        {
            var sid = Owner.Current();
            var other = new SecurityIdentifier(WellKnownSidType.LocalSystemSid, null);
            string user = "Fixture";
            string pass = Guid.NewGuid().ToString("N");
            byte[] blob = Owner.Create(sid, user, pass);
            Require(Owner.Login(blob, sid, user, pass), "login");
            Require(!Owner.Login(blob, sid, user, pass+"x") && !Owner.Login(blob, sid, "other", pass),
                    "bad password and username denied");
            Require(!Owner.Valid(" ", pass) && !Owner.Valid(user, ""), "empty inputs denied");
            Reject<UnauthorizedAccessException>(() => Owner.CheckBinding(blob, other), "different SID denied");
            var changed = (byte[])blob.Clone();
            changed[changed.Length / 2] ^= 1;
            Reject<CryptographicException>(() => Owner.CheckBinding(changed, sid), "tampering denied");
            var permissions = Store.Permissions(sid);
            Require(Store.Trusted(permissions, sid), "expected machine ACL");
            permissions.AddAccessRule(new RegistryAccessRule(sid, RegistryRights.SetValue, AccessControlType.Allow));
            Require(!Store.Trusted(permissions, sid), "writable ACL denied");
            string id = Guid.NewGuid().ToString("N");
            string digest = BitConverter.ToString(Owner.Hash(blob)).Replace("-", "");
            using (var map = MemoryMappedFile.CreateNew("Local\\Aarvak." + id, 4100))
            using (var view = map.CreateViewAccessor())
            {
                view.Write(0, blob.Length);
                view.WriteArray(4, blob, 0, blob.Length);
                Require(Owner.Same(blob, Store.Receive(id, digest, sid)), "handoff");
                Reject<InvalidDataException>(() => Store.Receive(id,"changed",sid), "bad digest denied");
                Reject<UnauthorizedAccessException>(() => Store.Receive(id,digest,other), "other approver denied");
                view.Write(0, Int32.MaxValue);
                Reject<InvalidDataException>(() => Store.Receive(id,digest,sid), "oversize denied");
            }
            Reject<FileNotFoundException>(() => Store.Receive(id,digest,sid), "closed handoff denied");
            string scope = "Software\\AARVAK-Test-" + Guid.NewGuid().ToString("N");
            using (var root = RegistryKey.OpenBaseKey(RegistryHive.CurrentUser, RegistryView.Registry64))
            {
                try
                {
                    using (var parent = root.CreateSubKey(scope))
                    {
                        Require(!Store.Publish(parent,sid,blob,false,true) && parent.SubKeyCount == 0,
                                "interrupted publish cleaned");
                        var tasks = Enumerable.Range(0, 2).Select(i => Task.Run(() => {
                            using (var p = root.OpenSubKey(scope,true))
                            {
                                try { return Store.Publish(p,sid,blob,false,false); }
                                catch (IOException) { return false; }
                            }
                        })).ToArray();
                        Task.WaitAll(tasks);
                        Require(tasks.Count(t => t.Result) == 1 && parent.SubKeyCount == 1, "one winner");
                    }
                    using (var reopened = root.OpenSubKey(scope,true))
                    {
                        Require(!Store.Publish(reopened,sid,Owner.Create(sid,user,pass+"y"),false,false),
                                "replacement denied");
                        Require(Owner.Login(Store.Read(reopened,sid,false),sid,user,pass), "reopen and verify");
                    }
                }
                finally { root.DeleteSubKeyTree(scope, false); }
                using (var missing = root.OpenSubKey(scope)) Require(missing == null, "test key removed");
            }
            Application.EnableVisualStyles();
            string testId = Guid.NewGuid().ToString("N");
            string profile = @"Software\AARVAK-Test-" + testId;
            try
            {
                using (var key = Registry.CurrentUser.CreateSubKey(profile))
                {
                    SessionChecks(key, testId);
                    FormChecks(new Session(key));
                    if (Environment.GetEnvironmentVariable("AARVAK_TEST_CHAT") == "1")
                        Connected(new Session(key));
                }
            }
            finally { Registry.CurrentUser.DeleteSubKeyTree(profile, false); }
        }

        static void WaitForScript(Chat chat, string script, int limit, string check)
        {
            var timer = Stopwatch.StartNew();
            while (timer.ElapsedMilliseconds < limit)
            {
                Application.DoEvents();
                System.Threading.Thread.Sleep(100);
                if (chat.browser.CoreWebView2 == null) continue;
                var result = chat.browser.ExecuteScriptAsync(script);
                while (!result.IsCompleted) { Application.DoEvents(); System.Threading.Thread.Sleep(10); }
                if (result.Result == "true") { Require(true, check); return; }
            }
            Console.WriteLine("FAIL " + check);
            throw new TimeoutException();
        }

        static void Connected(Session session)
        {
            var password = Guid.NewGuid().ToString("N");
            var record = Owner.Create(Owner.Current(), "Fixture", password);
            var token = session.SignIn(record, "fixture", password);
            Require(session.Handshake(record, token) == session.Handshake(record, token), "protected keys persist");
            string root = Path.Combine(Path.GetTempPath(), "Aarvak-Test-" + Guid.NewGuid().ToString("N"));
            using (var app = new Window(() => record, b => 1, session, root))
            {
                app.ShowInTaskbar = false;
                app.Opacity = 0;
                app.Show();
                Application.DoEvents();
                var chat = app.Controls.OfType<Chat>().Single();
                WaitForScript(chat, "!!document.querySelector('textarea:enabled')", 35000, "Svelte opened local database");
                WaitForScript(chat, @"(()=>{const box=document.querySelector('textarea');
                    box.value='Reply only with 5';box.dispatchEvent(new Event('input',{bubbles:true}));
                    box.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));return true})()", 3000, "keyboard send");
                WaitForScript(chat, @"!!document.querySelector('textarea:enabled') &&
                    !!document.querySelector('section .user + strong + p') &&
                    !document.querySelector('section .user + strong + p').textContent.startsWith('No local reply')",
                    190000, "desktop received local reply");
                var button = chat.Controls.OfType<Button>().Single();
                Require(button.Visible && button.Text == "Sign out", "sign out available in chat");
                button.PerformClick();
                Require(chat.IsDisposed && session.Resume(record) == null && button.Text == "Sign in", "chat disposed on logout");
                Reject<IOException>(() => session.Handshake(record, token), "signed out key access denied");
            }
            for (int n = 0; n < 100 && Directory.Exists(root); n++)
            {
                System.Threading.Thread.Sleep(150);
                Application.DoEvents();
                if (Directory.GetFiles(root,"postmaster.pid",SearchOption.AllDirectories).Length != 0) continue;
                try { Directory.Delete(root,true); } catch (IOException) { }
            }
            Require(!Directory.Exists(root), "test profile and database removed");
        }

        static void FormChecks(Session session)
        {
            string user = "Fixture";
            string pass = Guid.NewGuid().ToString("N");
            byte[] memory = null;
            int requests = 0;
            using (var app = new Window(() => memory, pending => {
                requests++;
                if (requests == 1) throw new System.ComponentModel.Win32Exception(1223);
                memory = pending;
                return 0;
            }, session))
            {
                var inputs = app.Controls.OfType<TextBox>().ToList();
                var name = inputs.Single(b => b.AccessibleName == "Username");
                var secret = inputs.Single(b => b.AccessibleName == "AARVAK password");
                var confirm = inputs.Single(b => b.AccessibleName == "Confirm password");
                var button = (Button)app.AcceptButton;
                Action click = () => typeof(Button).GetMethod("OnClick",
                    System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Instance)
                    .Invoke(button, new object[] { EventArgs.Empty });
                Require(secret.UseSystemPasswordChar && confirm.UseSystemPasswordChar, "masked inputs");
                name.Text = user;
                secret.Text = pass;
                confirm.Text = pass+"x";
                click();
                Require(requests == 0 && confirm.Text == "", "mismatch before approval");
                confirm.Text = pass;
                click();
                Require(requests == 1 && memory == null && secret.Text == "" && confirm.Text == "",
                        "cancelled approval clears secrets");
                secret.Text = confirm.Text = pass;
                click();
                Require(memory != null && button.Text == "Sign in" && secret.Text == "" && confirm.Text == "",
                        "setup returns to sign-in");
                name.Text = user;
                secret.Text = pass+"x";
                click();
                Require(button.Text == "Sign in" && secret.Text == "", "form rejects invalid login");
                secret.Text = pass;
                click();
                Require(button.Text == "Sign out" && requests == 2, "form login without elevation");
                using (var second = new Window(() => memory, b => 1, session))
                {
                    var signOut = second.Controls.OfType<Button>().Single();
                    Require(signOut.Text == "Sign out", "another window restores session");
                    typeof(Button).GetMethod("OnClick", BindingFlags.NonPublic | BindingFlags.Instance)
                        .Invoke(signOut, new object[] { EventArgs.Empty });
                    Require(signOut.Text == "Sign in" && session.Resume(memory) == null, "explicit sign out");
                }
                typeof(Form).GetMethod("OnActivated", BindingFlags.NonPublic | BindingFlags.Instance)
                    .Invoke(app, new object[] { EventArgs.Empty });
                Require(button.Text == "Sign in" && name.Text == "" && secret.Text == "", "other window revoked");
            }
        }
    }
}
