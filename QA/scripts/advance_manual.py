from qa_api import *
p=load('QA/artifacts/project.json',{})['id'];pre='/api/projects/'+p
_,w=call('GET',pre+'/requirements',purpose='Review existing manual records before approval')
for r in w['requirements']:
 if r['review_status']!='APPROVED':call('POST',pre+'/requirements/'+r['id']+'/approve',{'expected_revision':r['revision']},'Approve explicitly stated requirement intent; no physical verification')
ids=[r['id'] for r in w['requirements']]
arches=[]
for name in ['Integrated MCU and BLE concept','Separate MCU and BLE concept']:
 arch={'name':name,'description':'QA engineer-defined conceptual alternative. Parts and electrical implementation are unverified.','architecture_type':'ENGINEER_DEFINED','reference_ids':[],'capabilities':[{'kind':'BLE','name':'BLE monitoring','description':'Conceptual environmental monitoring and BLE functions; implementation unknown','requirement_ids':ids,'evidence_ids':[],'assumptions':[],'limitations':['No component or electrical verification']}],'assumptions':[],'limitations':['QA investigation only; missing manufacturer evidence']}
 s,a=call('POST',pre+'/system-architectures',arch,'Create conceptual comparison alternative, not a manufacturer design')
 if s in (200,201):arches.append(a['id'])
if len(arches)==2:
 _,c=call('POST',pre+'/comparisons',{'name':'QA conceptual alternatives','architecture_ids':arches},'Architecture comparison')
 _,e=call('POST',pre+'/comparisons/'+c['id']+'/evaluate',purpose='Mandatory eligibility and deterministic scoring with unknown evidence')
 _,cw=call('GET',pre+'/comparison-workspace',purpose='Read comparison context')
 s,v=call('POST',pre+'/system-architectures/'+arches[0]+'/select',{'comparison_id':c['id'],'evaluation_id':e['evaluation_id'],'expected_fingerprint':cw['workspace']['fingerprint'],'rationale':'QA test of explicit engineer choice with unknown evidence retained; not a verified architecture','acknowledged':True,'known_risks':[],'unverified_requirements':ids},'Explicit QA selection with all requirements unverified')
 if s in (200,201):
  for name,category,rid in [('Environmental measurement','SENSOR',ids[0]),('BLE communication','BLE',ids[1]),('Rechargeable battery','BATTERY',ids[2]),('USB-C charging','CHARGING',ids[3]),('Power regulation','POWER',ids[4]),('BLE antenna implementation','RF',ids[1]),('Battery protection','PROTECTION',ids[2]),('Programming/debug','DEBUG',ids[4])]:
   block={'name':name,'description':'User-requested function; implementation and electrical specifications remain unverified','category':category,'roles':['PRIMARY_FUNCTION'],'necessity':'REQUIRED','integration':'UNDECIDED','integrated_into':None,'parent_block_id':None,'reason':'Explicitly requested in QA product description','requirement_ids':[rid],'evidence_ids':[],'capability_ids':[],'assumptions':[],'limitations':['No selected physical component']}
   status,b=call('POST',pre+'/functional-blocks',block,'Create justified functional concept')
   if status in (200,201):call('POST',pre+'/functional-blocks/'+b['id']+'/review',{'expected_revision':1,'status':'APPROVED'},'Review user-requested function, not hardware implementation')
  call('POST',pre+'/functional-architecture/validate',purpose='Functional architecture validation with unresolved support functions')
  _,fw=call('GET',pre+'/functional-workspace',purpose='Current functional fingerprint')
  call('POST',pre+'/functional-architecture/approve',{'expected_fingerprint':fw['fingerprint'],'rationale':'QA conceptual functional baseline with unverified implementation retained','acknowledged':True},'Approve conceptual functions only')
  call('POST',pre+'/power-architecture',{'name':'QA power planning — unknown values','description':'No battery capacity, current, voltage regulator or runtime assumed','warning_margin_percent':20},'Power planning with intentionally unknown quantities')
  call('POST',pre+'/power-architecture/calculate',purpose='Unknown quantities must not become zero or PASS')
call('GET',pre+'/research',purpose='Actual manufacturer research workspace endpoint')
