"""Package the Universal Mac release, including its Universal video engine."""
from pathlib import Path
import subprocess, shutil, plistlib, os, re
version = re.search(r'^version\s*=\s*"([0-9.]+)"', (Path(__file__).resolve().parent/"Cargo.toml").read_text(), re.M).group(1)
ROOT = Path(__file__).resolve().parent
binary = ROOT/'target/universal/qwerti-viewer'
engine = ROOT/'runtime/ffmpeg'
for path in [binary, engine]:
    if not path.is_file(): raise SystemExit('Run python3 build-universal.py first.')
    for arch in ['arm64', 'x86_64']:
        subprocess.run(['lipo', '-verify_arch', arch, str(path)], check=True)
licenses = ROOT/'licenses'
if licenses.exists(): shutil.rmtree(licenses)
licenses.mkdir()
source = ROOT/'engine-source/ffmpeg-9.1'
for item in source.iterdir():
    if item.is_file() and (item.name.startswith('COPYING') or item.name in ['LICENSE.md', 'CREDITS']): shutil.copy2(item, licenses/item.name)
cargo_home = ROOT/'.cargo-home'
if not cargo_home.is_dir(): cargo_home = Path(os.environ.get('CARGO_HOME', Path.home()/'.cargo'))
registry = cargo_home/'registry/src'
if registry.exists():
    for item in registry.glob('*/*/*'):
        if item.is_file() and any(item.name.upper().startswith(prefix) for prefix in ['LICENSE', 'COPYING', 'NOTICE']):
            target = licenses/'rust'/item.parent.name
            target.mkdir(parents=True, exist_ok=True)
            shutil.copy2(item, target/item.name)
bundle = ROOT/'Qwerti Viewer.app/Contents'
if bundle.parent.exists(): shutil.rmtree(bundle.parent)
macos = bundle/'MacOS'
macos.mkdir(parents=True)
shutil.copy2(binary, macos/'Qwerti Viewer')
shutil.copy2(engine, macos/'ffmpeg')
info = {'CFBundleName':'Qwerti Viewer', 'CFBundleDisplayName':'Qwerti Viewer', 'CFBundleIdentifier':'com.luma.monitor', 'CFBundleVersion':version, 'CFBundleShortVersionString':version, 'CFBundleExecutable':'Qwerti Viewer', 'CFBundlePackageType':'APPL', 'CFBundleIconFile':'AppIcon.icns', 'LSMinimumSystemVersion':'11.0', 'NSHighResolutionCapable':True, 'NSLocalNetworkUsageDescription':'Qwerti Viewer connects to the camera addresses you add.', 'NSAppTransportSecurity':{'NSAllowsArbitraryLoads':True}}
(bundle/'Info.plist').write_bytes(plistlib.dumps(info))
resources = bundle/'Resources'
resources.mkdir()
# Convert the supplied PNG into standard Mac icon sizes without changing its artwork.
icon_source = ROOT/'assets/app-icon.png'
iconset = ROOT/'target/AppIcon.iconset'
if iconset.exists(): shutil.rmtree(iconset)
iconset.mkdir(parents=True)
for points in [16, 32, 128, 256, 512]:
    for scale in [1, 2]:
        pixels = points * scale
        suffix = '@2x' if scale == 2 else ''
        destination = iconset/f'icon_{points}x{points}{suffix}.png'
        # Generate each required size from the original, including larger representations
        # when a supplied icon is smaller than 1024 pixels. Preserve the source PNG itself.
        subprocess.run(['sips', '-z', str(pixels), str(pixels), str(icon_source), '--out', str(destination)], check=True, stdout=subprocess.DEVNULL)
subprocess.run(['iconutil', '-c', 'icns', str(iconset), '-o', str(resources/'AppIcon.icns')], check=True)

shutil.copytree(licenses, resources/'licenses')
for name in ['INSTALL.md', 'THIRD_PARTY.md', 'build-engine.sh']:
    shutil.copy2(ROOT/name, resources/name)
shutil.copy2(ROOT/'engine-source/ffmpeg-9.1.tar.xz', resources/'ffmpeg-9.1.tar.xz')
subprocess.run(['codesign', '--force', '--options', 'runtime', '--sign', '-', str(macos/'ffmpeg')], check=True)
subprocess.run(['codesign', '--force', '--deep', '--options', 'runtime', '--sign', '-', str(bundle.parent)], check=True)
subprocess.run(['codesign', '--verify', '--deep', '--strict', str(bundle.parent)], check=True)
archive = ROOT/'Qwerti-Viewer-Mac.zip'
archive.unlink(missing_ok=True)
subprocess.run(['ditto', '-c', '-k', '--sequesterRsrc', '--keepParent', str(bundle.parent), str(archive)], check=True)
print('Created Universal Qwerti Viewer.app and Qwerti-Viewer-Mac.zip for Apple Silicon and Intel Macs.')

subprocess.run(['python3', str(ROOT/'package-download.py')], cwd=ROOT, check=True)
