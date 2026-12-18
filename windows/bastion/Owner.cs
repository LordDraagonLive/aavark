using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;

namespace Aarvak
{
    internal static class Owner
    {
        static readonly byte[] Purpose = Encoding.ASCII.GetBytes("AARVAK/local-owner/1");
        static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);
        internal static SecurityIdentifier Current()
        {
            using (var thread = WindowsIdentity.GetCurrent(true))
                if (thread != null) throw new InvalidOperationException();
            using (var token = WindowsIdentity.GetCurrent(false))
            {
                if (!token.IsAuthenticated || token.IsAnonymous || token.IsSystem ||
                    token.User == null || !token.User.IsAccountSid()) throw new UnauthorizedAccessException();
                return token.User;
            }
        }

        internal static bool Elevated()
        {
            using (var token = WindowsIdentity.GetCurrent(false))
                return new WindowsPrincipal(token).IsInRole(WindowsBuiltInRole.Administrator);
        }

        internal static byte[] Hash(byte[] value)
        {
            using (var sha = SHA256.Create()) return sha.ComputeHash(value);
        }

        internal static bool Same(byte[] a, byte[] b)
        {
            if (a.Length != b.Length) return false;
            int different = 0;
            for (int i = 0; i < a.Length; i++) different |= a[i] ^ b[i];
            return different == 0;
        }

        // Windows CNG PBKDF2-HMAC-SHA256. Record version 1 fixes the cost.
        [DllImport("bcrypt.dll", CharSet=CharSet.Unicode, ExactSpelling=true)]
        static extern int BCryptOpenAlgorithmProvider(out IntPtr handle, string name, string provider, uint flags);
        [DllImport("bcrypt.dll")]
        static extern int BCryptDeriveKeyPBKDF2(IntPtr handle, byte[] password, int passwordSize,
            byte[] salt, int saltSize, ulong iterations, [Out] byte[] result, int length, uint flags);
        [DllImport("bcrypt.dll")]
        static extern int BCryptCloseAlgorithmProvider(IntPtr handle, uint flags);

        static byte[] Derive(string password, byte[] salt)
        {
            IntPtr handle;
            if (BCryptOpenAlgorithmProvider(out handle, "SHA256", null, 8) != 0)
                throw new CryptographicException();
            byte[] input = null;
            try
            {
                input = Utf8.GetBytes(password);
                var key = new byte[32];
                if (BCryptDeriveKeyPBKDF2(handle, input, input.Length, salt, salt.Length,
                                           600000, key, key.Length, 0) != 0)
                    throw new CryptographicException();
                return key;
            }
            finally
            {
                if (input != null) Array.Clear(input, 0, input.Length);
                BCryptCloseAlgorithmProvider(handle, 0);
            }
        }

        internal static bool Valid(string name, string password)
        {
            return !String.IsNullOrWhiteSpace(name) && !String.IsNullOrWhiteSpace(password);
        }

        internal static byte[] Create(SecurityIdentifier sid, string name, string password)
        {
            return Encode(sid, name, password, 2);
        }

        // Version 1 kept only the exact-case digest. Never rewrite the UAC-protected record.
        internal static byte[] Encode(SecurityIdentifier sid, string name, string password, byte version)
        {
            if (!Valid(name,password)) throw new ArgumentException();
            var salt = new byte[32];
            using (var rng = RandomNumberGenerator.Create()) rng.GetBytes(salt);
            byte[] verifier = Derive(password, salt);
            byte[] data = new byte[1 + sid.BinaryLength + 96];
            try
            {
                data[0] = version;
                sid.GetBinaryForm(data, 1);
                int at = 1 + sid.BinaryLength;
                Hash(Utf8.GetBytes(version == 1 ? name : name.ToUpperInvariant())).CopyTo(data, at);
                salt.CopyTo(data, at + 32);
                verifier.CopyTo(data, at + 64);
                return ProtectedData.Protect(data, Purpose, DataProtectionScope.CurrentUser);
            }
            finally
            {
                Array.Clear(data, 0, data.Length);
                Array.Clear(verifier, 0, verifier.Length);
            }
        }

        static byte[] Open(byte[] blob, SecurityIdentifier sid)
        {
            if (blob == null || blob.Length == 0 || blob.Length > 4096) throw new InvalidDataException();
            byte[] plain = ProtectedData.Unprotect(blob, Purpose, DataProtectionScope.CurrentUser);
            var expected = new byte[sid.BinaryLength];
            sid.GetBinaryForm(expected, 0);
            bool ok = plain.Length == 97 + expected.Length && (plain[0] == 1 || plain[0] == 2);
            for (int i = 0; ok && i < expected.Length; i++) ok = plain[1+i] == expected[i];
            if (ok) return plain;
            Array.Clear(plain, 0, plain.Length);
            throw new UnauthorizedAccessException();
        }

        internal static void CheckBinding(byte[] blob, SecurityIdentifier sid)
        {
            byte[] plain = Open(blob, sid);
            Array.Clear(plain, 0, plain.Length);
        }

        internal static bool Legacy(byte[] blob, SecurityIdentifier sid)
        {
            byte[] plain = Open(blob, sid);
            try { return plain[0] == 1; }
            finally { Array.Clear(plain, 0, plain.Length); }
        }

        internal static bool Login(byte[] blob, SecurityIdentifier sid, string name, string password,
                                   string previousSpelling = null)
        {
            if (!Valid(name,password)) return false;
            byte[] plain = Open(blob, sid);
            byte[] calculated = null;
            try
            {
                int at = 1 + sid.BinaryLength;
                byte[] salt = new byte[32];
                Array.Copy(plain, at + 32, salt, 0, 32);
                calculated = Derive(password, salt);
                byte[] username = Hash(Utf8.GetBytes(plain[0] == 1 ? name : name.ToUpperInvariant()));
                bool alias = plain[0] == 1 && previousSpelling != null &&
                    String.Equals(name, previousSpelling, StringComparison.OrdinalIgnoreCase);
                byte[] original = alias ? Hash(Utf8.GetBytes(previousSpelling)) : username;
                int diff = 0;
                int exact = 0, migrated = 0;
                for (int i = 0; i < 32; i++)
                {
                    exact |= username[i] ^ plain[at+i];
                    migrated |= original[i] ^ plain[at+i];
                    diff |= calculated[i] ^ plain[at+64+i];
                }
                return diff == 0 && (exact == 0 || migrated == 0);
            }
            finally
            {
                Array.Clear(plain, 0, plain.Length);
                if (calculated != null) Array.Clear(calculated, 0, calculated.Length);
            }
        }
    }
}
