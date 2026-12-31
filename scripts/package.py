#!/usr/bin/env python3
"""Package a release build into dist/. Run `cargo build --release` first."""
import os
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAME = "pulse3d-control-center"
DIST = ROOT / "dist"


def uninstall_list(stage):
    """Delete only what was installed: the user may have picked a shared folder."""
    lines = []
    for path in sorted(stage.rglob("*"), key=lambda p: len(p.parts), reverse=True):
        rel = str(path.relative_to(stage)).replace("/", "\\")
        lines.append(f'{"RMDir" if path.is_dir() else "Delete"} "$INSTDIR\\{rel}"')
    (DIST / "uninstall-files.nsh").write_text("\n".join(lines) + "\n", encoding="utf-8")


def windows(stage, exe):
    deploy = shutil.which("windeployqt6") or shutil.which("windeployqt")
    if not deploy:
        sys.exit("windeployqt not found: add Qt's bin folder to PATH")
    subprocess.run([deploy, "--release", "--compiler-runtime", "--qmldir",
                    str(ROOT / "control-surface" / "qml"), str(stage / exe.name)], check=True)
    uninstall_list(stage)
    fallback = Path(os.environ.get("ProgramFiles(x86)", "")) / "NSIS" / "makensis.exe"
    nsis = shutil.which("makensis") or (str(fallback) if fallback.is_file() else None)
    if nsis:
        subprocess.run([nsis, str(ROOT / "installer.nsi")], check=True)
    else:
        print(f"NSIS not found, so no installer. Portable folder: {stage}")


def linux(stage):
    shutil.copy2(ROOT / "platform/linux/70-pulse3d.rules", stage)
    shutil.copy2(ROOT / "control-surface/assets/icons/icon.png", stage / f"{NAME}.png")
    (stage / f"{NAME}.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=PULSE 3D Control Center\n"
        f"Exec={NAME}\nIcon={NAME}\nCategories=AudioVideo;Audio;Settings;\n")
    with tarfile.open(DIST / f"{NAME}-linux.tar.gz", "w:gz") as tar:
        tar.add(stage, arcname=NAME)


def main():
    exe = ROOT / "target" / "release" / (NAME + (".exe" if os.name == "nt" else ""))
    if not exe.is_file():
        sys.exit("Build first: cargo build --release")
    stage = DIST / NAME
    shutil.rmtree(stage, ignore_errors=True)
    stage.mkdir(parents=True)
    for file in (exe, ROOT / "README.md", ROOT / "LICENSE"):
        shutil.copy2(file, stage)
    if os.name == "nt":
        windows(stage, exe)
    else:
        linux(stage)


if __name__ == "__main__":
    main()
