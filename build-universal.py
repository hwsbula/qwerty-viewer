"""Build and package both Mac architectures. Run from either Apple Silicon or Intel."""
from pathlib import Path
import os, subprocess
ROOT = Path(__file__).resolve().parent
base = os.environ.copy()
local_cache = ROOT/'.cargo-home'
if local_cache.is_dir(): base['CARGO_HOME'] = str(local_cache)
base['MACOSX_DEPLOYMENT_TARGET'] = '11.0'
host = next(line.split(': ', 1)[1] for line in subprocess.check_output(['rustc', '-vV'], text=True).splitlines() if line.startswith('host: '))
binaries = []
for target, folder in [('aarch64-apple-darwin', 'target-arm64'), ('x86_64-apple-darwin', 'target-intel')]:
    env = base.copy()
    command = ['cargo', 'build', '--release', '--locked']
    if local_cache.is_dir(): command.append('--offline')
    if target == host:
        binary = ROOT/'target/release/qwerti-viewer'
    else:
        env['CARGO_TARGET_DIR'] = str(ROOT/folder)
        command.extend(['--target', target])
        binary = ROOT/folder/target/'release/qwerti-viewer'
        if target == 'x86_64-apple-darwin' and (ROOT/'.intel-sysroot').is_dir():
            # Encoded flags preserve spaces in the workspace path.
            env['CARGO_ENCODED_RUSTFLAGS'] = '--sysroot\x1f' + str(ROOT/'.intel-sysroot')
    subprocess.run(command, cwd=ROOT, env=env, check=True)
    binaries.append(binary)
engines = [ROOT/'engine-source/ffmpeg-9.1/ffmpeg', ROOT/'engine-source/intel/ffmpeg-9.1/ffmpeg']
for arch, path in zip(['arm64', 'x86_64'], engines):
    if not path.is_file(): subprocess.run(['sh', str(ROOT/'build-engine.sh'), arch], cwd=ROOT, check=True)
output = ROOT/'target/universal'
output.mkdir(parents=True, exist_ok=True)
(ROOT/'runtime').mkdir(exist_ok=True)
subprocess.run(['lipo', '-create', *map(str, binaries), '-output', str(output/'qwerti-viewer')], check=True)
subprocess.run(['lipo', '-create', *map(str, engines), '-output', str(ROOT/'runtime/ffmpeg')], check=True)
subprocess.run(['codesign', '--force', '--sign', '-', str(ROOT/'runtime/ffmpeg')], check=True)
subprocess.run(['python3', str(ROOT/'bundle.py')], cwd=ROOT, env=base, check=True)
