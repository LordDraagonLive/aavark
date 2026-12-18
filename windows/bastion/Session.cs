using System;
using System.IO;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
using Microsoft.Win32;

namespace Aarvak
{
    // Local UI only. Never send these records to a service or treat them as Galaxy grants.
    internal sealed class Session
    {
        readonly RegistryKey profile;
        const string Active = "Session.v1";
        const string Spelling = "LegacyName.v1";
        static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);

        internal Session(RegistryKey key) { profile = key; }

        static byte[] Purpose(byte[] record, string field)
        {
            return Utf8.GetBytes("AARVAK/Bastion/" + field + "/" +
                                 Convert.ToBase64String(Owner.Hash(record)));
        }

        byte[] Read(byte[] record, string field)
        {
            var blob = profile.GetValue(field, null, RegistryValueOptions.DoNotExpandEnvironmentNames) as byte[];
            if (blob == null || blob.Length == 0 || blob.Length > 262144) return null;
            try { return ProtectedData.Unprotect(blob, Purpose(record,field), DataProtectionScope.CurrentUser); }
            catch (CryptographicException) { return null; }
        }

        void Write(byte[] record, string field, byte[] data)
        {
            byte[] blob = ProtectedData.Protect(data, Purpose(record,field), DataProtectionScope.CurrentUser);
            profile.SetValue(field, blob, RegistryValueKind.Binary);
            profile.Flush();
        }

        string Original(byte[] record)
        {
            byte[] bytes = Read(record, Spelling);
            if (bytes == null) return null;
            try { return Utf8.GetString(bytes); }
            catch (DecoderFallbackException) { return null; }
            finally { Array.Clear(bytes, 0, bytes.Length); }
        }

        internal bool NeedsSpelling(byte[] record)
        {
            return Owner.Legacy(record, Owner.Current()) && Original(record) == null;
        }

        internal byte[] SignIn(byte[] record, string name, string password)
        {
            SecurityIdentifier sid = Owner.Current();
            bool legacy = Owner.Legacy(record, sid);
            string original = legacy ? Original(record) : null;
            if (!Owner.Login(record, sid, name, password, original)) return null;
            if (legacy && !String.Equals(original, name, StringComparison.OrdinalIgnoreCase))
            {
                // Only save a spelling after the original digest and password matched.
                byte[] bytes = Utf8.GetBytes(name);
                try { Write(record, Spelling, bytes); }
                finally { Array.Clear(bytes, 0, bytes.Length); }
            }
            byte[] token = new byte[32];
            using (var rng = RandomNumberGenerator.Create()) rng.GetBytes(token);
            try
            {
                Write(record, Active, token);
                return Owner.Hash(token);
            }
            finally { Array.Clear(token, 0, token.Length); }
        }

        internal byte[] Resume(byte[] record)
        {
            if (record == null) return null;
            Owner.CheckBinding(record, Owner.Current());
            byte[] token = Read(record, Active);
            if (token == null) return null;
            try { return token.Length == 32 ? Owner.Hash(token) : null; }
            finally { Array.Clear(token, 0, token.Length); }
        }

        internal string Handshake(byte[] record, byte[] active)
        {
            byte[] token = Resume(record);
            if (token == null || active == null || !Owner.Same(active,token)) throw new IOException();
            string id = BitConverter.ToString(Owner.Hash(record)).Replace("-", "").ToLowerInvariant();
            string field = "Chat.v1." + id;
            using (var gate = new System.Threading.Mutex(false, "AarvakChatKey-" + id))
            {
                if (!gate.WaitOne(3000)) throw new IOException();
                try
                {
                    if (profile.GetValue(field) == null)
                    {
                        byte[] fresh = new byte[96];
                        try
                        {
                            using (var rng = RandomNumberGenerator.Create()) rng.GetBytes(fresh);
                            Write(record, field, fresh);
                        }
                        finally { Array.Clear(fresh, 0, fresh.Length); }
                    }
                    byte[] keys = Read(record, field);
                    if (keys == null || keys.Length != 96) throw new IOException();
                    try
                    {
                        return "{\"owner\":\"" + id + "\",\"keys\":\"" +
                               BitConverter.ToString(keys).Replace("-", "") + "\"}";
                    }
                    finally { Array.Clear(keys, 0, keys.Length); }
                }
                finally { gate.ReleaseMutex(); }
            }
        }

        internal void SignOut()
        {
            profile.DeleteValue(Active, false);
            profile.Flush();
            if (profile.GetValue(Active) != null) throw new IOException();
        }
    }
}
