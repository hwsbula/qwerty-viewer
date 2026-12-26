"""Create a read-only drag-to-Applications DMG and checksums, without Apple credentials."""
from pathlib import Path
import hashlib, shutil, subprocess
ROOT = Path(__file__).resolve().parent
app = ROOT/'Qwerti Viewer.app'
archive = ROOT/'Qwerti-Viewer-Mac.zip'
if not app.is_dir() or not archive.is_file(): raise SystemExit('Run build-universal.py first.')
subprocess.run(['codesign', '--verify', '--deep', '--strict', str(app)], check=True)
stage = ROOT/'target/installer'
if stage.exists(): shutil.rmtree(stage)
stage.mkdir(parents=True)
# ditto preserves bundle metadata, symlinks and executable modes.
subprocess.run(['ditto', str(app), str(stage/app.name)], check=True)
(stage/'Applications').symlink_to('/Applications', target_is_directory=True)
shutil.copy2(ROOT/'INSTALL.md', stage/'INSTALL.txt')
image = ROOT/'Qwerti-Viewer-Mac.dmg'
subprocess.run(['hdiutil', 'create', '-ov', '-volname', 'Qwerti Viewer', '-srcfolder', str(stage), '-format', 'UDZO', str(image)], check=True)
subprocess.run(['hdiutil', 'verify', str(image)], check=True)
source = ROOT/'ffmpeg-9.1-source.tar.xz'
shutil.copy2(ROOT/'engine-source/ffmpeg-9.1.tar.xz', source)
lines = []
for path in [image, archive, source]:
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    lines.append(f'{digest}  {path.name}\n')
(ROOT/'SHA256SUMS.txt').write_text(''.join(lines))
print('Prepared DMG, ZIP, corresponding FFmpeg source and SHA256SUMS.txt.')
