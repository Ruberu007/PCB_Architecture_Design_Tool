"""Native CI packaging. Never publishes. Signing is explicit and secrets are never printed."""
from pathlib import Path
import argparse,os,subprocess,sys,json,tempfile
root=Path(__file__).resolve().parents[2]
p=argparse.ArgumentParser();p.add_argument('--target',required=True);p.add_argument('--bundles',required=True);p.add_argument('--sign-macos',action='store_true');p.add_argument('--sign-windows',action='store_true');p.add_argument('--dry-run',action='store_true');a=p.parse_args();env=os.environ.copy()
apple=['APPLE_CERTIFICATE','APPLE_CERTIFICATE_PASSWORD','APPLE_SIGNING_IDENTITY','APPLE_ID','APPLE_PASSWORD','APPLE_TEAM_ID']
if a.sign_macos:
 if sys.platform!='darwin' or not all(env.get(k) for k in apple):raise SystemExit('macOS signing requires a native Mac and all protected Apple signing/notarization secrets')
else:
 for k in apple:env.pop(k,None)
overlay=root/'desktop/tauri.ci.conf.json';temporary=None
if a.sign_macos:
 f=tempfile.NamedTemporaryFile(mode='w',suffix='.json',delete=False);json.dump({'build':{'beforeBuildCommand':''},'bundle':{'macOS':{'signingIdentity':env['APPLE_SIGNING_IDENTITY']}}},f);f.close();temporary=Path(f.name);overlay=temporary
if a.sign_windows:
 if sys.platform!='win32' or not env.get('PCB_WINDOWS_SIGN_COMMAND'):raise SystemExit('Windows signing requires a native Windows runner and a reviewed protected signing command')
 # The command must reference a credential store/service; never embed a plaintext password.
 f=tempfile.NamedTemporaryFile(mode='w',suffix='.json',delete=False);json.dump({'build':{'beforeBuildCommand':''},'bundle':{'windows':{'signCommand':env['PCB_WINDOWS_SIGN_COMMAND']}}},f);f.close();temporary=Path(f.name);overlay=temporary
command=['node',str(root/'frontend/node_modules/@tauri-apps/cli/tauri.js'),'build','--target',a.target,'--bundles',a.bundles,'--config',str(overlay),'--','--locked']
try:
 if a.dry_run:print('Native packaging command prepared; signing requested:',bool(a.sign_macos or a.sign_windows))
 else:raise SystemExit(subprocess.run(command,cwd=root/'desktop',env=env).returncode)
finally:
 if temporary:temporary.unlink(missing_ok=True)
