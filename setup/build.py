# Makes "Bob Setup.exe" and "Smooth Bocchita Edition Setup.exe".
#   build.py look       only the windows, and a picture of every state
#   build.py all        with everything inside
#   build.py smooth     only the setup of Smooth
import io
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

from PIL import Image

import looks

HERE = Path(__file__).parent
TOP = HERE.parents[1]
WORK, OUT = HERE / "work", TOP / "Setup files"
BOB, SMOOTH = TOP / "Bob", TOP / "Smooth Bocchita Edition"
NET = Path(r"C:\Windows\Microsoft.NET\Framework64\v4.0.30319")
MANIFEST = '''<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo><application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
<dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness></windowsSettings></application><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility></assembly>'''


def compile(name, define, look, pictures, icon, payload, out):
    folder = WORK / name
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "page.xaml").write_text(look, encoding="utf-8")
    (folder / "app.manifest").write_text(MANIFEST, encoding="utf-8")
    for part, picture in pictures.items():
        picture.save(folder / f"{part}.png")
    if payload is None:
        payload = folder / "payload.zip"
        zipfile.ZipFile(payload, "w").close()
    refs = ["System.dll", "System.Core.dll", "Microsoft.CSharp.dll", "System.Xaml.dll", "System.IO.Compression.dll", "System.IO.Compression.FileSystem.dll",
            r"WPF\PresentationFramework.dll", r"WPF\PresentationCore.dll", r"WPF\WindowsBase.dll"]
    done = subprocess.run([NET / "csc.exe", "/nologo", "/target:winexe", "/platform:x64", "/optimize+", "/warn:3", f"/define:{define}", f"/win32icon:{icon}", f"/win32manifest:{folder / 'app.manifest'}",
                           *(f"/reference:{NET / r}" for r in refs), f"/resource:{folder / 'page.xaml'},page.xaml", *(f"/resource:{folder / part}.png,{part}.png" for part in pictures),
                           f"/resource:{payload},payload.zip", f"/out:{out}", HERE / "Setup.cs"], capture_output=True, text=True)
    if done.stdout.strip():
        print(done.stdout)
    if done.returncode:
        sys.exit(1)


def pack(out, folder=None, files=()):
    # Dates are the same for all, so nothing about your PC is in them
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        every = [(p, p.relative_to(folder).as_posix()) for p in sorted(folder.rglob("*")) if p.is_file()] if folder else []
        for path, name in [*every, *files]:
            info = zipfile.ZipInfo(name, (2026, 12, 29, 12, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, Path(path).read_bytes())
    return out


def pictures():
    demo = HERE.parent / "setup-demo-2"
    return {"picture": Image.open(demo / "bob_clean.png")}, {"picture": Image.open(WORK / "smooth-icon.png"), "line": Image.open(demo / "line.png"), "real": Image.open(demo / "real.png")}


def main(what):
    bob, icon = pictures()
    bob_icon, smooth_icon = BOB / "assets/bob.ico", SMOOTH / "source/crates/shell/res/smooth.ico"
    bye = WORK / "Uninstall Bob.exe"
    WORK.mkdir(exist_ok=True)
    compile("bye", "BOB;BYE", looks.BYE, bob, bob_icon, None, bye)
    if what == "look":
        compile("bob", "BOB", looks.BOB, bob, bob_icon, None, WORK / "bob look.exe")
        compile("smooth", "SMOOTH", looks.SMOOTH, icon, smooth_icon, None, WORK / "smooth look.exe")
        return
    OUT.mkdir(exist_ok=True)
    if what != "smooth":
        bob_setup(bob, bob_icon, bye)
    smooth_setup(icon, smooth_icon)
    for f in OUT.glob("*.exe"):
        print(f.name, round(f.stat().st_size / 1e6, 1), "MB")


def bob_setup(bob, bob_icon, bye):
    source = TOP / "tools/github/bob"
    bob_source = pack(WORK / "bob-source.zip", files=[(source / f, "Bob/" + f) for f in subprocess.run(["git", "-C", source, "ls-files"], capture_output=True, text=True).stdout.split("\n") if f])
    inside = pack(WORK / "bob.zip", WORK / "dist/BOB", [(bye, "Uninstall Bob.exe"), (BOB / "NOTICE.txt", "NOTICE.txt"), (BOB / "LICENSE", "LICENSE.txt"), (bob_source, "source-code.zip")])
    compile("bob", "BOB", looks.BOB, bob, bob_icon, inside, OUT / "Bob Setup.exe")


def smooth_setup(icon, smooth_icon):
    code = SMOOTH / "source"
    smooth_source = pack(WORK / "smooth-source.zip", files=[(p, "Smooth Bocchita Edition/" + p.relative_to(code).as_posix()) for p in sorted(code.rglob("*")) if p.is_file() and "target" not in p.relative_to(code).parts])
    notice = WORK / "NOTICE.txt"
    notice.write_bytes((SMOOTH / "NOTICE.txt").read_bytes().replace(b"in the folder source", b"in source-code.zip"))
    inside = pack(WORK / "smooth.zip", files=[(TOP / "tools/target/release/SmoothBocchitaEdition.exe", "SmoothBocchitaEdition.exe"), (SMOOTH / "config.toml", "config.toml"), (notice, "NOTICE.txt"),
                                              (SMOOTH / "LICENSE", "LICENSE.txt"), (HERE / "Smooth README.txt", "README.txt"), (smooth_source, "source-code.zip")])
    compile("smooth", "SMOOTH", looks.SMOOTH, icon, smooth_icon, inside, OUT / "Smooth Bocchita Edition Setup.exe")


main(sys.argv[1])
