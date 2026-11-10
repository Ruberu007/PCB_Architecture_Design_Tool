"""Package only curated source and actual release files; never private QA databases."""
from pathlib import Path
import json,hashlib,zipfile,stat,subprocess,shutil,argparse
parser=argparse.ArgumentParser();parser.add_argument("--archive",default="PCB_Architect_AI_Release_0.1.0_Candidate.zip");parser.add_argument("--date",default="2026-11-09");args=parser.parse_args();assert Path(args.archive).name==args.archive and args.archive.endswith(".zip")
ROOT=Path(__file__).resolve().parents[2];R=ROOT/'PCB_Architect_AI_Release';E=ROOT/'Release_Finalization/evidence'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def archive(dest,items,prefix=''):
 with zipfile.ZipFile(dest,'w',zipfile.ZIP_DEFLATED,compresslevel=6,strict_timestamps=False) as z:
  for p,rel in sorted(items,key=lambda x:str(x[1])):
   name=prefix+str(rel)
   if p.is_symlink():
    info=zipfile.ZipInfo(name);info.create_system=3;info.external_attr=(stat.S_IFLNK|0o777)<<16;z.writestr(info,str(p.readlink()))
   else:z.write(p,name)
 with zipfile.ZipFile(dest) as z:assert z.testzip() is None
source=[]
roots=['Cargo.toml','Cargo.lock','LICENSE','README.md','docs','.gitattributes','.gitignore','.dockerignore','.github/workflows','crates','frontend','desktop','PCB_Architect_AI_Release/Web','PCB_Architect_AI_Release/Documentation/Third_Party_Notices','PCB_Architect_AI_Release/Build_Instructions.md']
for name in roots:
 p=ROOT/name
 for f in ([p] if p.is_file() else p.rglob('*')):
  if not f.is_file():continue
  rel=f.relative_to(ROOT)
  if rel.parts[0]=='docs' and (len(rel.parts)!=2 or f.suffix!='.md'):continue
  if any(x in rel.parts for x in ['node_modules','target','dist','.git','data','backups']):continue
  if f.suffix in ['.db','.db-wal','.db-shm','.log','.tsbuildinfo','.zip','.dmg','.exe','.msi','.AppImage','.deb','.rpm','.pyc'] or f.name in ['.env','.DS_Store']:continue
  if f.name.startswith('.env') and f.name not in ['.env.example','.env.desktop']:continue
  source.append((f,rel))
for name in ['native_build.py','native_smoke.py','collect_native_installers.py','download_ci_artifact.py','release_integrity.py','generate_icons.py']:
 p=ROOT/'Release_Finalization/scripts'/name;source.append((p,p.relative_to(ROOT)))
(R/'Source').mkdir(exist_ok=True)
archive(R/'Source/PCB_Architect_AI_0.1.0_Source.zip',source)
archive(R/'Web/PCB_Architect_AI_0.1.0_Web_Deployment_Source.zip',source)
# Evidence shipped is selected safe machine-readable release checks, not old QA exports.
validation=R/'Validation';validation.mkdir(exist_ok=True)
for name in ['protected_integrity_final.json','installed_release_acceptance.json','native_acceptance_results.json','native_transport.json','native_export_result.json','native_persistence_before_restart.json','browser_release_results.json','https_auth_validation.json','web_configuration_validation.json','caddy_binary_provenance.json','dependency_audit.json','security_patch_versions.json']:
 p=E/name
 if p.exists():shutil.copy2(p,validation/name)
for sub in ['m1-m12-patched','qa-regression-final']:
 p=E/sub/'harness_results.json'
 if p.exists():shutil.copy2(p,validation/(sub+'.json'))
shutil.copy2(E/'pdf/pdf_validation.json',validation/'pdf_validation.json')
from PIL import Image
shots=[]
for p in sorted((R/'Screenshots').glob('*.png')):
 im=Image.open(p);shots.append({'file':p.name,'width':im.width,'height':im.height,'sha256':sha(p),'context':'Synthetic local application; native macos captures from development acceptance; no real credentials'})
(R/'Screenshots/screenshot_inventory.json').write_text(json.dumps({'captures':shots,'unavailable':['Windows/Linux/Intel installer UI','Authenticated OpenAI Platform UI'],'installed_candidate_launch_verified':'2026-11-09; no new screenshot saved'},indent=2))
files=[p for p in R.rglob('*') if p.is_file() or p.is_symlink()]
files=[p for p in files if p.name not in ['Release_Manifest.json','Checksums_SHA256.txt']]
rows=[]
for p in sorted(files):
 rel=str(p.relative_to(R))
 if p.is_symlink():rows.append({'path':rel,'symlink':str(p.readlink())});continue
 rows.append({'path':rel,'bytes':p.stat().st_size,'sha256':sha(p)})
manifest={'application':'PCB Architect AI','version':'0.1.0','date':args.date,'readiness':'NOT_RELEASE_READY_FOR_PUBLIC_DISTRIBUTION','platforms':{'macOS_Apple_Silicon':'BUILT_INSTALLED_LAUNCH_AND_CLOSE_TESTED_ADHOC_UNNOTARIZED','macOS_Intel':'BLOCKED_NATIVE_RUNNER','Windows_x64':'BLOCKED_NATIVE_RUNNER','Linux_x64':'BLOCKED_NATIVE_RUNNER','Web':'DEPLOYMENT_SOURCE_PREPARED_HTTPS_AUTH_TESTED_DOCKER_BUILD_NOT_RUN'},'blockers':['SQLite driver security compatibility upgrade requires review','Developer signing/notarization','Unavailable native platform build and installation tests','Public multi-user authorization is not implemented'],'files':rows}
provenance=R/'Validation/native-build-provenance.json'
if provenance.exists():
 native=json.loads(provenance.read_text());assert native['status']=='BUILT_WITH_INSTALLED_NSIS_AND_DEB_LIFECYCLE_SMOKE_PASS'
 for item in native['artifacts']:
  assert sha(R/item['path'])==item['sha256'],item['path']
 assert {Path(x['path']).suffix for x in native['artifacts']}=={'.exe','.msi','.AppImage','.deb','.rpm'}
 manifest['platforms']['Windows_x64']='NSIS_INSTALLED_LIFECYCLE_SMOKE_PASS_MSI_BUILT_UNSIGNED'
 manifest['platforms']['Linux_x64']='DEB_INSTALLED_LIFECYCLE_SMOKE_PASS_APPIMAGE_RPM_BUILT'
 manifest['native_build_provenance']='Validation/native-build-provenance.json'
 manifest['blockers'][2]='macOS Intel and additional clean-machine/platform-format acceptance remain unvalidated'
(R/'Release_Manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
(R/'Checksums_SHA256.txt').write_text(''.join(sha(p)+'  '+str(p.relative_to(R))+'\n' for p in sorted(R.rglob('*')) if p.is_file() and not p.is_symlink() and p.name!='Checksums_SHA256.txt'))
outer=ROOT/args.archive;archive(outer,[(p,p.relative_to(R)) for p in R.rglob('*') if p.is_file() or p.is_symlink()],R.name+'/')
receipt={'archive':outer.name,'bytes':outer.stat().st_size,'sha256':sha(outer),'crc':'PASS','manifest_files':len(rows)}
(ROOT/(outer.name+'.sha256')).write_text(receipt['sha256']+'  '+outer.name+'\n');(E/'final_archive_validation.json').write_text(json.dumps(receipt,indent=2));print(json.dumps(receipt))
