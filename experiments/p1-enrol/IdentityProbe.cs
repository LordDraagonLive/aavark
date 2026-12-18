// Standalone .NET Framework test. No real owner database or enrolment API.
using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;

internal static class IdentityProbe
{
    private static byte[] AccountBytes()
    {
        // Reject an impersonating thread rather than silently using its token.
        using (var impersonated = WindowsIdentity.GetCurrent(true))
            if (impersonated != null) throw new InvalidOperationException();
        using (var identity = WindowsIdentity.GetCurrent(false))
        {
            if (!identity.IsAuthenticated || identity.IsSystem || identity.IsAnonymous ||
                identity.User == null || !identity.User.IsAccountSid())
                throw new InvalidOperationException();
            var bytes = new byte[identity.User.BinaryLength];
            identity.User.GetBinaryForm(bytes, 0);
            return bytes;
        }
    }

    private static byte[] Purpose(Guid installation)
    {
        return Encoding.ASCII.GetBytes("aarvak/fixture/owner/v1/" + installation.ToString("N"));
    }

    private static byte[] Protect(byte[] data, Guid installation)
    {
        try
        {
            return ProtectedData.Protect(data, Purpose(installation), DataProtectionScope.CurrentUser);
        }
        finally { Array.Clear(data, 0, data.Length); }
    }

    private static int Verify(Guid installation)
    {
        byte[] actual = AccountBytes();
        byte[] expected = null;
        try
        {
            using (var input = new BinaryReader(Console.OpenStandardInput()))
            {
                int length = input.ReadInt32();
                if (length <= 0 || length > 4096) return 12;
                var blob = input.ReadBytes(length);
                if (blob.Length != length || input.BaseStream.ReadByte() != -1) return 12;
                try
                {
                    expected = ProtectedData.Unprotect(blob, Purpose(installation),
                                                       DataProtectionScope.CurrentUser);
                }
                catch (CryptographicException) { return 11; }
                return actual.SequenceEqual(expected) ? 0 : 10;
            }
        }
        finally
        {
            Array.Clear(actual, 0, actual.Length);
            if (expected != null) Array.Clear(expected, 0, expected.Length);
        }
    }

    private static void Check(Guid installation, byte[] blob, int expected, string label)
    {
        var launch = new ProcessStartInfo(Assembly.GetExecutingAssembly().Location,
                                          installation.ToString("N"));
        launch.UseShellExecute = false;
        launch.CreateNoWindow = true;
        launch.RedirectStandardInput = true;
        using (var child = Process.Start(launch))
        {
            using (var output = new BinaryWriter(child.StandardInput.BaseStream))
            {
                output.Write(blob.Length);
                output.Write(blob);
            }
            if (!child.WaitForExit(10000))
            {
                child.Kill();
                throw new TimeoutException();
            }
            if (child.ExitCode != expected) throw new InvalidOperationException();
        }
        Console.WriteLine("PASS " + label);
    }

    private static int Main(string[] args)
    {
        try
        {
            if (args.Length == 1) return Verify(Guid.ParseExact(args[0], "N"));
            if (args.Length != 0) return 2;
            var installation = Guid.NewGuid();
            string path = Path.Combine(Path.GetTempPath(), "aarvak-" + Guid.NewGuid().ToString("N"));
            using (var file = new FileStream(path, FileMode.CreateNew, FileAccess.ReadWrite,
                                              FileShare.None, 4096, FileOptions.DeleteOnClose))
            {
                var sealedRecord = Protect(AccountBytes(), installation);
                file.Write(sealedRecord, 0, sealedRecord.Length);
                file.Flush(true);
                file.Position = 0;
                var blob = new BinaryReader(file).ReadBytes(sealedRecord.Length);
                Check(installation, blob, 0, "current token in fresh process");
                var mismatch = AccountBytes();
                mismatch[mismatch.Length - 1] ^= 1;
                Check(installation, Protect(mismatch, installation), 10, "different account record denied");
                Check(Guid.NewGuid(), blob, 11, "different installation denied");
                var changed = (byte[])blob.Clone();
                changed[changed.Length / 2] ^= 1;
                Check(installation, changed, 11, "modified ciphertext denied");
                Check(installation, new byte[0], 12, "empty record denied");
                var replacement = Protect(AccountBytes(), installation);
                if (replacement.SequenceEqual(blob)) throw new InvalidOperationException();
                Check(installation, replacement, 0, "same user can mint a fresh matching record");
            }
            if (File.Exists(path)) throw new IOException();
            Console.WriteLine("PASS temporary record removed");
            return 0;
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine("Probe failed: " + ex.GetType().Name);
            return 1;
        }
    }
}
