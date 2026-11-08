from qa2_api import *
from pathlib import Path
import time
P=load('environment/main_project.json',{})['id'];pre=f'/api/projects/{P}'
# Wait for disposable research jobs to settle before fingerprinted design operations.
for _ in range(30):
 _,research=call('GET',pre+'/research',purpose='Wait for source processing to settle')
 if not any(s['status'] in ('QUEUED','PLANNING','SEARCHING','PROCESSING','RUNNING') for s in research['sessions']):break
 time.sleep(2)
_,before=call('GET',pre+'/functional-workspace',purpose='Record selection staleness and accessible blocks')
save('engineering/stale_functional_before_reselection.json',before)
_,cw=call('GET',pre+'/comparison-workspace',purpose='Current comparison context')
_,ev4=call('POST',pre+'/comparisons/CMP-001/evaluate',purpose='Re-evaluate after source processing')
_,cw=call('GET',pre+'/comparison-workspace',purpose='Fresh comparison fingerprint')
ids=[r['id'] for r in load('engineering/requirement_baseline.json',[])];arches=['SYSARCH-001','SYSARCH-002'];cid='CMP-001'
s,selection=call('POST',pre+'/system-architectures/SYSARCH-001/select',{'comparison_id':cid,'evaluation_id':ev4['evaluation_id'],'expected_fingerprint':cw['workspace']['fingerprint'],'rationale':'QA2 rerun re-confirms same conceptual architecture after independent research changed its fingerprint','acknowledged':True,'known_risks':['No device electrical evidence'],'unverified_requirements':ids},'Re-confirm same architecture (disposable project)')
_,after=call('GET',pre+'/functional-workspace',purpose='Compare accessible work after re-selection')
save('engineering/stale_functional_after_reselection.json',after)
# Earlier successful calls created BLOCK-001 and BLOCK-002; check retained lookup explicitly.
s1,b1=call('GET',pre+'/functional-blocks/BLOCK-001',purpose='Inspect prior-selection block after re-selection')
case('RECONFIRM-001',5,'Functional','Previously created blocks remain accessible after re-confirming same architecture','FAIL' if s==200 and s1==404 else 'NOT_RUN',last_api_id(),'Existing conceptual work can be reviewed/migrated',{'reselection':s,'old_block_lookup':s1,'new_workspace_blocks':len(after.get('blocks',[]))})
# Run the original QA harness M5 onwards; this modifies only the new disposable project.
text=(Q/'scripts/main_workflow.py').read_text();exec(compile(text[text.index('# ---------------- M5 functional architecture'):],str(Q/'scripts/main_workflow.py'),'exec'))
