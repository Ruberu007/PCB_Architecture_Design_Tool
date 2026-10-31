import sqlite3,json,hashlib,sys
from qa_api import save,ROOT
c=sqlite3.connect('file:/private/tmp/pcb-e2e-qa-20261025.db?mode=ro',uri=True)
tables=['projects','engineering_requirements','requirement_revisions','system_architectures','functional_blocks','functional_baselines','power_records','power_calculations','component_selections','verification_results','completeness_findings','traceability_links','system_diagrams','diagram_review_records','final_architecture_baselines','engineering_design_packages','engineering_export_records']
names={r[0] for r in c.execute("SELECT name FROM sqlite_master WHERE type='table'")};r={}
for table in tables:
 if table not in names:r[table]={'present':False};continue
 rows=c.execute('SELECT * FROM "'+table+'" ORDER BY rowid').fetchall();r[table]={'rows':len(rows),'sha256':hashlib.sha256(json.dumps(rows,default=str,sort_keys=True).encode()).hexdigest()}
save('QA/artifacts/persistence_'+sys.argv[1]+'.json',{'tables':r,'integrity_check':c.execute('PRAGMA integrity_check').fetchall(),'foreign_key_violations':c.execute('PRAGMA foreign_key_check').fetchall()});print('Snapshot',sys.argv[1],len(r),'tables')
