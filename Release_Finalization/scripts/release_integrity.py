from pathlib import Path
import argparse,json,hashlib,tomllib
p=argparse.ArgumentParser();p.add_argument('--check-version',action='store_true');p.add_argument('--native');p.add_argument('--documents',action='store_true');a=p.parse_args()
if a.check_version:
 versions=[json.loads(Path('frontend/package.json').read_text())['version'],json.loads(Path('desktop/tauri.conf.json').read_text())['version'],tomllib.loads(Path('desktop/Cargo.toml').read_text())['package']['version'],tomllib.loads(Path('Cargo.toml').read_text())['workspace']['package']['version']]
 assert len(set(versions))==1,versions
 print('Version consistency PASS:',versions[0])
if a.native:
 root=Path(a.native);files=[x for x in root.rglob('*') if x.is_file() and x.name not in ['SHA256SUMS.txt','Artifact_Manifest.json']];assert files,'No artifacts generated'
 (root/'SHA256SUMS.txt').write_text(''.join(hashlib.sha256(x.read_bytes()).hexdigest()+'  '+str(x.relative_to(root))+'\n' for x in sorted(files)))
 (root/'Artifact_Manifest.json').write_text(json.dumps({'files':[{'path':str(x.relative_to(root)),'bytes':x.stat().st_size,'sha256':hashlib.sha256(x.read_bytes()).hexdigest()} for x in sorted(files)]},indent=2))
 print('Hashed',len(files),'actual files')
if a.documents:
 from pypdf import PdfReader
 for name in ['PCB_Architect_AI_User_Guide','OpenAI_API_Key_Setup_Guide']:
  pdf=Path('PCB_Architect_AI_Release/Documentation')/(name+'.pdf');r=PdfReader(pdf);assert len(r.pages)>2 and any(p.images for p in r.pages);assert sum(len(p.extract_text()) for p in r.pages)>2000
  print(pdf.name,len(r.pages),'pages PASS')
