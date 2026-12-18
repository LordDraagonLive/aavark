"""Build a disposable Windows-only token probe. Do not collect identifying output."""
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


def main():
    source = Path(__file__).resolve().with_name("IdentityProbe.cs")
    compiler = Path(os.environ["SystemRoot"]) / "Microsoft.NET/Framework64/v4.0.30319/csc.exe"
    with TemporaryDirectory(prefix="aarvak-token-") as work:
        exe = Path(work) / "check.exe"
        subprocess.run([compiler, "/nologo", "/warnaserror", "/reference:System.Security.dll",
                        "/out:" + str(exe), source], check=True, cwd=work, timeout=30)
        subprocess.run([exe], check=True, cwd=work, timeout=80)
    if Path(work).exists():
        raise RuntimeError("Probe directory retained")
    print("PASS temporary executable removed")


if __name__ == "__main__":
    main()
