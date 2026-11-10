from pathlib import Path
import json,shutil
root=Path(__file__).resolve().parents[2];out=root/'PCB_Architect_AI_Release/Documentation/Third_Party_Notices';out.mkdir(parents=True,exist_ok=True);inventory=[]
meta=json.loads(Path('/private/tmp/release-desktop-metadata.json').read_text())
for package in meta['packages']:
 if not package.get('source'):continue
 directory=Path(package['manifest_path']).parent;dest=out/'Rust'/(package['name']+'-'+package['version']);copied=[]
 for file in directory.iterdir():
  if file.is_file() and (file.name.upper().startswith(('LICENSE','LICENCE','COPYING','NOTICE')) or file.name==package.get('license_file')):
   dest.mkdir(parents=True,exist_ok=True);shutil.copy2(file,dest/file.name);copied.append(str((dest/file.name).relative_to(out)))
 inventory.append({'ecosystem':'Rust (desktop graph; includes target/build dependencies)','name':package['name'],'version':package['version'],'declared_license':package.get('license'),'repository':package.get('repository'),'notice_files':copied})
lock=json.loads((root/'frontend/package-lock.json').read_text())
for path,package in lock['packages'].items():
 if not path or (package.get('dev') and path.split('node_modules/')[-1] != 'tailwindcss'):continue
 directory=root/'frontend'/path
 name=package.get('name') or path.split('node_modules/')[-1]
 dest=out/'JavaScript'/(name.replace('/','_')+'-'+package.get('version','unknown'));copied=[]
 if directory.exists():
  for file in directory.iterdir():
   if file.is_file() and file.name.upper().startswith(('LICENSE','LICENCE','COPYING','NOTICE')):
    dest.mkdir(parents=True,exist_ok=True);shutil.copy2(file,dest/file.name);copied.append(str((dest/file.name).relative_to(out)))
 inventory.append({'ecosystem':'JavaScript production dependency graph','name':name,'version':package.get('version'),'declared_license':package.get('license'),'notice_files':copied})
(out/'Inventory.json').write_text(json.dumps(inventory,indent=2)+'\n')
(out/'README.md').write_text('''# Third-party notices

These are actual license/notice files copied from the locked Cargo desktop dependency graph and installed production JavaScript dependency graph. The Rust inventory includes platform-specific/build dependencies and therefore exceeds the code shipped on any one platform. This is a factual inventory, not a legal determination that every listed dependency is redistributed.

Review Inventory.json and any missing/dual-license entries, bundled transitive assets, fonts and installer/runtime notices before public distribution. Packages without a top-level notice file remain visible in the inventory; their absence is not a declaration that no notice is required. No third-party logo is used as the app icon. Project code uses the root MIT license consistent with its existing Cargo declaration.
''')
print(json.dumps({'packages':len(inventory),'notice_files':sum(len(x['notice_files']) for x in inventory),'entries_without_top_level_notice':sum(not x['notice_files'] for x in inventory)}))
