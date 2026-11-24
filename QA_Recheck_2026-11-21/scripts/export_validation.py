import json,zipfile,hashlib,csv,io,pathlib,xml.etree.ElementTree as ET
from pypdf import PdfReader
from PIL import Image
root=pathlib.Path('/private/tmp/pcb-recheck-20261121/exports');checks=[]
def check(name,ok,detail=None):checks.append({'name':name,'status':'PASS' if ok else 'FAIL','detail':detail})
with zipfile.ZipFile(root/'engineering_package.zip') as z:
 check('ZIP CRC integrity',z.testzip() is None)
 files={n.split('/',1)[1]:z.read(n) for n in z.namelist()}
 manifest=json.loads(files['manifest.json'])
 mismatches=[r['path'] for r in manifest['files'] if hashlib.sha256(files.get(r['path'],b'')).hexdigest()!=r['sha256']]
 check('Manifest file SHA-256 hashes',not mismatches,{'files':len(manifest['files']),'mismatches':mismatches})
 arch=json.loads(files['data/architecture.json']);nodes=arch['assessment']['graph']['nodes']
 selected=list(csv.DictReader(io.StringIO(files['data/selected_components.csv'].decode())))
 ids={r['id'] for r in selected}; authoritative={r['id'] for r in arch['selected_component_baseline']['selections']}
 check('Authoritative JSON and selected-component CSV agree',ids==authoritative and len(ids)==2,{'selection_ids':sorted(ids),'schema':arch['export_schema_version']})
 allocations=list(csv.DictReader(io.StringIO(files['data/functional_allocations.csv'].decode())))
 check('Allocations reference active selections only',all(json.loads(r['source_record_json'])['input']['selection_id'] in ids for r in allocations),{'allocations':len(allocations)})
 identities=[n for n in nodes if n['artifact_type']=='COMPONENT_IDENTITY']
 check('Every identity has explicit selection and baseline status',all('selection_context' in n['data'] for n in identities),{n['artifact_id']:n['data'].get('selection_context') for n in identities})
 fake=[n for n in identities if 'QA3FAKE' in n['title']]
 check('Rejected/unconfirmed identity cannot appear selected',len(fake)==1 and not fake[0]['data']['selection_context']['currently_selected'] and fake[0]['data']['selection_context']['status']=='REJECTED')
 metrics=arch['hardware_completeness_metrics'];check('Completeness coverage metrics exported authoritatively',metrics['unallocated_required_blocks']==3 and metrics['required_functional_blocks']==6 and metrics['implemented_required_blocks']==3,metrics)
 pdf=files['reports/engineering_architecture.pdf'];standalone=(root/'final_architecture_report.pdf').read_bytes()
 check('Standalone and ZIP PDF byte identity',pdf==standalone)
 text='\n'.join(p.extract_text() or '' for p in PdfReader(io.BytesIO(pdf)).pages)
 summary=text.split('SELECTED COMPONENT SUMMARY',1)[1].split('POWER ARCHITECTURE',1)[0]
 check('PDF selected summary excludes rejected candidates','QA3FAKE' not in summary and 'QA3-THS-R1' not in summary and 'QA3-BLESOC-R1' in summary and 'QA3-CHG-R1' in summary)
 trace=list(csv.DictReader(io.StringIO(files['data/requirements_traceability.csv'].decode())))
 check('Traceability CSV contains approved requirement coverage',len(trace)==8,{'rows':len(trace)})
 ET.parse(root/'system_overview.svg');check('Diagram SVG parses',True)
 with Image.open(root/'system_overview.png') as img:check('Diagram PNG is readable',img.width>0 and img.height>0,{'size':img.size});img.verify()
 check('No fixture credential in exports',all(b'qa3-dummy-credential-NOT-A-SECRET-9X3' not in v for v in files.values()))
result={'checks':checks,'passed':sum(r['status']=='PASS' for r in checks),'failed':sum(r['status']=='FAIL' for r in checks)}
pathlib.Path('/private/tmp/pcb-recheck-20261121/export-validation.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))
