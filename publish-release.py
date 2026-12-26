"""Upload the verified assets to a separate public downloads repository.
Requires an existing `gh auth login`; never stores a token or exposes private source.
"""
from pathlib import Path
import argparse, hashlib, json, plistlib, re, subprocess
ROOT = Path(__file__).resolve().parent
REPO = 'hwsbula/qwerty-viewer-releases'
args = argparse.ArgumentParser()
args.add_argument('--publish', action='store_true', help='Publish after asset validation; otherwise leave a draft.')
options = args.parse_args()
def output(command):
    return subprocess.check_output(command, cwd=ROOT, text=True).strip()
def run(command):
    subprocess.run(command, cwd=ROOT, check=True)
version = re.search(r'^version\s*=\s*"([0-9.]+)"', (ROOT/'Cargo.toml').read_text(), re.M).group(1)
tag = 'v' + version
if output(['git', 'status', '--porcelain']): raise SystemExit('Commit all source changes before publishing.')
head = output(['git', 'rev-parse', 'HEAD'])
if output(['git', 'rev-parse', tag + '^{commit}']) != head: raise SystemExit('Tag the current commit before publishing.')
info = plistlib.loads((ROOT/'Qwerti Viewer.app/Contents/Info.plist').read_bytes())
if info['CFBundleShortVersionString'] != version: raise SystemExit('Rebuild the package for the current version.')
assets = ['Qwerti-Viewer-Mac.dmg', 'Qwerti-Viewer-Mac.zip', 'ffmpeg-9.1-source.tar.xz', 'SHA256SUMS.txt']
expected = {}
for line in (ROOT/'SHA256SUMS.txt').read_text().splitlines():
    digest, name = line.split('  ', 1)
    if name not in assets[:-1]: raise SystemExit('Unexpected file in checksum manifest.')
    expected[name] = digest
if set(expected) != set(assets[:-1]): raise SystemExit('Missing download checksums.')
for name, digest in expected.items():
    if hashlib.sha256((ROOT/name).read_bytes()).hexdigest() != digest: raise SystemExit('Checksum mismatch: ' + name)
repo = json.loads(output(['gh', 'repo', 'view', REPO, '--json', 'nameWithOwner,isPrivate']))
if repo['isPrivate'] or repo['nameWithOwner'] != REPO: raise SystemExit('Expected the separate public downloads repository.')
existing = subprocess.run(['gh', 'release', 'view', tag, '--repo', REPO], cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
if existing.returncode == 0: raise SystemExit('Release already exists; inspect it before making any changes.')
run(['gh', 'release', 'create', tag, '--repo', REPO, '--target', 'main', '--draft', '--title', 'Qwerti Viewer ' + version, '--notes-file', str(ROOT/'distribution/release-notes.md'), *[str(ROOT/name) for name in assets]])
release = json.loads(output(['gh', 'release', 'view', tag, '--repo', REPO, '--json', 'assets,isDraft']))
remote = {item['name']: item['size'] for item in release['assets']}
local = {name: (ROOT/name).stat().st_size for name in assets}
if remote != local or not release['isDraft']: raise SystemExit('Draft asset validation failed; inspect the draft before publishing.')
if options.publish: run(['gh', 'release', 'edit', tag, '--repo', REPO, '--draft=false', '--latest'])
print(output(['gh', 'release', 'view', tag, '--repo', REPO, '--json', 'url', '--jq', '.url']))
