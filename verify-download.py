"""Smoke-test installation from the DMG without changing Applications or system settings."""
from pathlib import Path
import plistlib, shutil, subprocess
ROOT = Path(__file__).resolve().parent
volume = ROOT/'target/install-check-volume'
volume.mkdir(parents=True, exist_ok=True)
destination = ROOT/'target/install-check/Qwerti Viewer.app'
subprocess.run(['hdiutil', 'attach', '-readonly', '-nobrowse', '-noautoopen', '-mountpoint', str(volume), str(ROOT/'Qwerti-Viewer-Mac.dmg')], check=True, stdout=subprocess.DEVNULL)
try:
    assert (volume/'Applications').is_symlink()
    assert (volume/'Applications').readlink() == Path('/Applications')
    assert (volume/'INSTALL.txt').is_file()
    if destination.exists(): shutil.rmtree(destination)
    destination.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(['ditto', str(volume/'Qwerti Viewer.app'), str(destination)], check=True)
finally:
    subprocess.run(['hdiutil', 'detach', str(volume)], check=True, stdout=subprocess.DEVNULL)
subprocess.run(['codesign', '--verify', '--deep', '--strict', str(destination)], check=True)
for executable in ['Qwerti Viewer', 'ffmpeg']:
    for architecture in ['arm64', 'x86_64']:
        subprocess.run(['lipo', '-verify_arch', architecture, str(destination/'Contents/MacOS'/executable)], check=True)
info = plistlib.loads((destination/'Contents/Info.plist').read_bytes())
print('Copied installer version:', info['CFBundleShortVersionString'], flush=True)
shot = ROOT/'shots/installed-app.png'
subprocess.run([str(destination/'Contents/MacOS/Qwerti Viewer'), '--screenshot', str(shot), '--compact'], cwd=ROOT, check=True, timeout=45)
if not shot.is_file(): raise SystemExit('Installed app did not save its screenshot.')
print('DMG copy, signatures, both architectures and installed-app launch passed.')
