"""Hash and package QA outputs; never read process credentials or production data."""
from pathlib import Path
import json,hashlib,zipfile,datetime,re
from PIL import Image
from pypdf import PdfReader
R=Path(__file__).resolve().parents[2];Q=R/'QA';pdf=Q/'reports/PCB_Architect_AI_QA_Report.pdf';reader=PdfReader(pdf)
text='\n'.join(p.extract_text()or'' for p in reader.pages)
secret_pattern=re.compile(rb'sk-proj-[A-Za-z0-9_-]{40,}')
hits=[];verified_images=0
for p in Q.rglob('*'):
 if not p.is_file() or '__pycache__' in p.parts:continue
 if p.suffix=='.png':
  with Image.open(p)as im:im.verify()
  verified_images+=1
 elif p.suffix not in ['.pdf','.zip'] and secret_pattern.search(p.read_bytes()):hits.append(str(p.relative_to(R)))
if secret_pattern.search(text.encode()):hits.append('QA PDF extracted text')
scan={'status':'PASS' if not hits else 'FAIL','credential_pattern_matches':hits,'scope':'All QA text artifacts/scripts/logs plus PDF extracted text; browser storage and screenshots reviewed separately','pdf_pages':len(reader.pages),'valid_png_files':verified_images}
(Q/'test_cases/final_artifact_validation.json').write_text(json.dumps(scan,indent=2)+'\n')
if hits:raise SystemExit('Credential-pattern scan failed; handoff not published')
files=[p for p in Q.rglob('*')if p.is_file() and p.name!='manifest.json' and '__pycache__'not in p.parts]
manifest={'schema_version':'qa-handoff-v1','test_date':'2026-10-25 Asia/Colombo','created_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'tested_commit':json.loads((Q/'inventory/environment.json').read_text())['git_commit'],'assessment':'BLOCKED','notes':['Assessment artifacts only; no application code fixes.','111 indexed screenshots; additional initial/diagnostic images are retained and not counted twice.','No credentials included. No production database included.','Manifest does not recursively hash itself.'],'files':[{'path':str(p.relative_to(Q)),'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}for p in sorted(files)]}
(Q/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
archive=R/'PCB_Architect_AI_QA_Handoff.zip'
with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED,compresslevel=6)as z:
 for p in sorted(files+[Q/'manifest.json']):z.write(p,str(p.relative_to(R)))
with zipfile.ZipFile(archive)as z:
 assert z.testzip() is None
 saved=json.loads(z.read('QA/manifest.json'))
 for f in saved['files']:assert hashlib.sha256(z.read('QA/'+f['path'])).hexdigest()==f['sha256']
 assert len(z.namelist())==len(saved['files'])+1
validation={'zip':archive.name,'sha256':hashlib.sha256(archive.read_bytes()).hexdigest(),'bytes':archive.stat().st_size,'crc_check':'PASS','all_manifest_sha256_checks':'PASS','payloads_verified':len(files),'report_pdf_pages':len(reader.pages),'indexed_screenshots':len(json.loads((Q/'screenshots/index.json').read_text())),'png_files_in_package':verified_images,'credential_scan':'PASS'}
(R/'PCB_Architect_AI_QA_Handoff.validation.json').write_text(json.dumps(validation,indent=2)+'\n')
(R/'PCB_Architect_AI_QA_Handoff.zip.sha256').write_text(validation['sha256']+'  '+archive.name+'\n')
print(json.dumps({'pdf_pages':len(reader.pages),'png_files_verified':verified_images,'payload_checksums_verified':len(files),'zip_bytes':archive.stat().st_size,'zip_sha256':hashlib.sha256(archive.read_bytes()).hexdigest(),'credential_scan':'PASS'},indent=2))
