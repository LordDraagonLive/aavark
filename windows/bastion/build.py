"""Build with the installed Windows .NET Framework compiler. Never launch setup."""
import argparse
import hashlib
import urllib.request
import zipfile
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / "target" / "bastion"


def webview(folder):
    package = "webview2.1.0.4402.50.nupkg"
    cache = OUT.parent / "chat-build" / package
    cache.parent.mkdir(exist_ok=True, parents=True)
    if not cache.exists():
        urllib.request.urlretrieve(
            "https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.4402.50/microsoft." + package, cache)
    if hashlib.sha256(cache.read_bytes()).hexdigest() != "ce932a5fc2e49a050839434eec3d31f8ff0b7cb8e2ffcc79cb541b256f4b1f2b":
        raise ValueError("WebView2 package digest")
    refs = []
    with zipfile.ZipFile(cache) as archive:
        for member in ["lib/net462/Microsoft.Web.WebView2.Core.dll",
                       "lib/net462/Microsoft.Web.WebView2.WinForms.dll",
                       "runtimes/win-x64/native/WebView2Loader.dll", "LICENSE.txt"]:
            dest = folder / Path(member).name
            dest.write_bytes(archive.read(member))
            if member.startswith("lib/"):
                refs.append("/reference:" + str(dest))
    return refs


def compile_app(path, test=False):
    compiler = Path(os.environ["SystemRoot"]) / "Microsoft.NET/Framework64/v4.0.30319/csc.exe"
    args = [compiler, "/nologo", "/warnaserror", "/platform:x64", "/optimize+", "/codepage:65001",
            "/reference:System.Security.dll", "/reference:System.Drawing.dll",
            "/reference:System.Windows.Forms.dll", "/out:" + str(path)]
    args.extend(webview(path.parent))
    if test:
        args += ["/main:Aarvak.Tests", "Tests.cs"]
    else:
        args += ["/target:winexe", "/win32manifest:app.manifest"]
    subprocess.run(args + ["Owner.cs", "Store.cs", "Session.cs", "Window.cs", "Chat.cs"], check=True, cwd=HERE, timeout=45)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--test", action="store_true")
    parser.add_argument("--connected", action="store_true")
    opts = parser.parse_args()
    if opts.connected:
        opts.test = True
        os.environ["AARVAK_TEST_CHAT"] = "1"
    desktop = HERE.parents[1] / "desktop"
    OUT.mkdir(exist_ok=True, parents=True)
    subprocess.run(["cargo","build","--locked"], check=True, cwd=desktop)
    subprocess.run(["node","build.mjs"], check=True, cwd=desktop)
    if opts.test:
        with tempfile.TemporaryDirectory(dir=OUT.parent, prefix="aarvak-bastion-") as folder:
            probe = Path(folder) / "Probe.exe"
            compile_app(probe, test=True)
            subprocess.run([probe], check=True, timeout=270, cwd=OUT.parent)
    OUT.mkdir(exist_ok=True, parents=True)
    compile_app(OUT / "Aarvak.exe")
    print("Built target/bastion/Aarvak.exe")
