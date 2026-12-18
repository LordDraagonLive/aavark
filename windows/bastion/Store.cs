using System;
using System.Diagnostics;
using System.IO;
using System.IO.MemoryMappedFiles;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Principal;
using Microsoft.Win32;
using Microsoft.Win32.SafeHandles;

namespace Aarvak
{
    internal static class Store
    {
        const string Name = "AARVAK.Bastion.Owner";
        static readonly SecurityIdentifier Admins = new SecurityIdentifier(WellKnownSidType.BuiltinAdministratorsSid, null);
        static readonly SecurityIdentifier SystemSid = new SecurityIdentifier(WellKnownSidType.LocalSystemSid, null);

        [DllImport("advapi32.dll", CharSet=CharSet.Unicode, ExactSpelling=true)]
        static extern int RegRenameKey(SafeRegistryHandle parent, string oldName, string newName);

        internal static RegistrySecurity Permissions(SecurityIdentifier sid)
        {
            var acl = new RegistrySecurity();
            acl.SetAccessRuleProtection(true, false);
            acl.SetOwner(Admins);
            foreach (var id in new[] { Admins, SystemSid })
                acl.AddAccessRule(new RegistryAccessRule(id, RegistryRights.FullControl, AccessControlType.Allow));
            acl.AddAccessRule(new RegistryAccessRule(sid, RegistryRights.ReadKey, AccessControlType.Allow));
            return acl;
        }

        internal static bool Trusted(RegistrySecurity acl, SecurityIdentifier sid)
        {
            if (!acl.AreAccessRulesProtected || !Admins.Equals(acl.GetOwner(typeof(SecurityIdentifier)))) return false;
            bool readable = false;
            foreach (RegistryAccessRule rule in acl.GetAccessRules(true, true, typeof(SecurityIdentifier)))
            {
                if (rule.AccessControlType != AccessControlType.Allow) continue;
                if (Admins.Equals(rule.IdentityReference) || SystemSid.Equals(rule.IdentityReference)) continue;
                if (!sid.Equals(rule.IdentityReference) || (rule.RegistryRights & ~RegistryRights.ReadKey) != 0)
                    return false;
                readable = true;
            }
            return readable;
        }

        internal static byte[] Read(RegistryKey parent, SecurityIdentifier sid, bool machine)
        {
            using (var key = parent.OpenSubKey(Name, false))
            {
                if (key == null) return null;
                if (machine && !Trusted(key.GetAccessControl(), sid)) throw new UnauthorizedAccessException();
                var blob = key.GetValue("Record", null, RegistryValueOptions.DoNotExpandEnvironmentNames) as byte[];
                Owner.CheckBinding(blob, sid);
                return blob;
            }
        }

        internal static byte[] Current()
        {
            using (var root = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, RegistryView.Registry64))
            using (var parent = root.OpenSubKey("SOFTWARE", false))
                return Read(parent, Owner.Current(), true);
        }

        // Prepare the complete record under a random sibling. Rename never replaces
        // an existing key. A competing writer can win only before this rename.
        internal static bool Publish(RegistryKey parent, SecurityIdentifier sid, byte[] blob,
                                     bool machine, bool interrupt)
        {
            Owner.CheckBinding(blob, sid);
            using (var old = parent.OpenSubKey(Name, false)) if (old != null) return false;
            string temporary = Name + ".pending." + Guid.NewGuid().ToString("N");
            bool created = false;
            try
            {
                using (var key = parent.CreateSubKey(temporary, RegistryKeyPermissionCheck.ReadWriteSubTree,
                                                      machine ? Permissions(sid) : null))
                {
                    if (key == null) throw new IOException();
                    created = true;
                    if (machine && !Trusted(key.GetAccessControl(), sid)) throw new UnauthorizedAccessException();
                    key.SetValue("Record", blob, RegistryValueKind.Binary);
                    key.Flush();
                }
                if (interrupt) return false;
                int result = RegRenameKey(parent.Handle, temporary, Name);
                if (result != 0) throw new IOException();
                created = false;
                return true;
            }
            finally { if (created) parent.DeleteSubKey(temporary, false); }
        }

        // The command line contains only a random mapping name and a digest of
        // randomised ciphertext. The elevated side accepts no registry path.
        static string Digest(byte[] blob) { return BitConverter.ToString(Owner.Hash(blob)).Replace("-", ""); }

        internal static int Request(byte[] blob)
        {
            if (Owner.Elevated()) throw new UnauthorizedAccessException();
            string id = Guid.NewGuid().ToString("N");
            using (var map = MemoryMappedFile.CreateNew("Local\\Aarvak." + id, 4100))
            using (var view = map.CreateViewAccessor())
            {
                view.Write(0, blob.Length);
                view.WriteArray(4, blob, 0, blob.Length);
                var info = new ProcessStartInfo(Assembly.GetExecutingAssembly().Location,
                                                "--seal " + id + " " + Digest(blob));
                info.UseShellExecute = true;
                info.Verb = "runas";
                info.WorkingDirectory = Environment.SystemDirectory;
                using (var helper = Process.Start(info))
                {
                    helper.WaitForExit();
                    return helper.ExitCode;
                }
            }
        }

        internal static byte[] Receive(string id, string digest, SecurityIdentifier sid)
        {
            Guid nonce;
            if (!Guid.TryParseExact(id, "N", out nonce)) throw new InvalidDataException();
            using (var map = MemoryMappedFile.OpenExisting("Local\\Aarvak." + id, MemoryMappedFileRights.Read))
            using (var view = map.CreateViewAccessor(0, 4100, MemoryMappedFileAccess.Read))
            {
                int n = view.ReadInt32(0);
                if (n <= 0 || n > 4096) throw new InvalidDataException();
                byte[] blob = new byte[n];
                if (view.ReadArray(4, blob, 0, n) != n || Digest(blob) != digest) throw new InvalidDataException();
                Owner.CheckBinding(blob, sid);
                return blob;
            }
        }

        internal static int Seal(string id, string digest)
        {
            if (!Owner.Elevated()) return 2;
            var sid = Owner.Current();
            var blob = Receive(id, digest, sid);
            using (var root = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, RegistryView.Registry64))
            using (var parent = root.OpenSubKey("SOFTWARE", true))
                return Publish(parent, sid, blob, true, false) ? 0 : 3;
        }
    }
}
