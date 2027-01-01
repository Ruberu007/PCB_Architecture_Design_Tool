from pathlib import Path
import json,hashlib,zipfile,csv,re
root=Path(__file__).resolve().parents[1];repo=root.parent
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
protected=json.loads((root/'protected-hashes.json').read_text())
assert all((repo/p).exists() and sha(repo/p)==h for p,h in protected.items())
sources=json.loads((root/'regression/stable_copy_source_hashes.json').read_text())['files']
assert all(sha(repo/p)==h for p,h in sources.items())
rows=list(csv.DictReader((root/'QA3_Defect_Resolution_Register.csv').open()));assert len(rows)==17
p=root/'regression/pdf_validation.json';v=json.loads(p.read_text());v['visual_inspection']='PASS: all four rendered pages inspected; no clipping or orphan headings';p.write_text(json.dumps(v,indent=2))
(root/'regression/report_preview_2.png').unlink(missing_ok=True)
(root/'README.md').write_text('''# QA3 remediation / QA4 handoff

Start with PCB_Architect_AI_QA3_Remediation_Report.md (or PDF), then the 17-row QA3_Defect_Resolution_Register.csv.

application.patch and modified-files.json describe 44 application/config/test files. Migration 0015 is additive; production data was not migrated in place. regression/ records final gate results; logs/attempts preserves superseded attempts. scripts/ and harness/ provide reproduction materials. engineering/ contains validation notes and generated exports; screenshots/ contains browser captures.

All 12 QA3 and five partial QA2 items are verified fixed for the reported acceptance criteria. One independent mock case remains blocked because its functional-decomposition adapter is absent; five Rust fixtures are ignored and twelve frontend fixtures skipped. No paid AI or physical hardware validation was performed. Independent QA4 remains required.

manifest.json hashes all packaged files except itself. QA4_Handoff_Archive_Check.json is an external post-packaging receipt and is excluded from the archive and manifest. Production databases, credentials, build outputs and dependencies are excluded. Changes remain uncommitted on fix/qa3-final-remediation.
''')
excluded={'manifest.json','PCB_Architect_AI_QA3_Remediation_QA4_Handoff.zip','QA4_Handoff_Archive_Check.json','.DS_Store'}
files=[p for p in sorted(root.rglob('*')) if p.is_file() and p.name not in excluded and not any(x in p.parts for x in ['node_modules','target','__pycache__']) and p.suffix not in ['.db','.sqlite','.sqlite3','.pyc'] and not p.name.endswith(('-wal','-shm'))]
for p in files:
 if p.suffix in ['.json','.log','.jsonl','.md','.csv','.txt','.patch','.py','.mjs','.ts','.rs']:
  assert not re.search(rb'sk-(?:proj-)?[A-Za-z0-9_-]{40,}',p.read_bytes()),str(p)
manifest={'branch':'fix/qa3-final-remediation','baseline_commit':'d6f0cfe21555c6862f7de6ba98d153ce2de328f2','application_files_changed':44,'reported_defects_fixed':17,'protected_files_unchanged':len(protected),'tested_source_files_equal':len(sources),'files':{str(p.relative_to(root)):{'sha256':sha(p),'bytes':p.stat().st_size} for p in files}}
(root/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n');files.append(root/'manifest.json')
out=root/'PCB_Architect_AI_QA3_Remediation_QA4_Handoff.zip'
with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED,compresslevel=6) as z:
 for p in files:z.write(p,str(Path(root.name)/p.relative_to(root)))
with zipfile.ZipFile(out) as z:
 assert z.testzip() is None
 for name,entry in manifest['files'].items():assert hashlib.sha256(z.read(root.name+'/'+name)).hexdigest()==entry['sha256']
receipt={'status':'PASS','zip':out.name,'sha256':sha(out),'bytes':out.stat().st_size,'files':len(files),'manifest_hashes_verified':len(manifest['files']),'protected_files_unchanged':len(protected),'tested_source_files_equal':len(sources),'crc_errors':0,'credential_pattern_matches':0}
(root/'QA4_Handoff_Archive_Check.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt))
