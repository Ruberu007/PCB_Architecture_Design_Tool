from qa2_api import *
import copy,math
history=load('api/api_requests.json',[])
def prior(suffix,method='POST'):
 return copy.deepcopy(next(a['request_body'] for a in history if a['route'].endswith(suffix) and a['method']==method and a['http_status'] in (200,201)))
_,project=call('POST','/api/projects',{'name':'QA2 — SYNTHETIC arithmetic vectors (not device specifications)','description':'Isolated software arithmetic oracle only. Numbers are controlled test data, not product requirements or measured values.','natural_language_requirements':'SYNTHETIC SOFTWARE TEST: exercise a single processing load and supply path.'},'Create separate arithmetic fixture project')
pre='/api/projects/'+project['id'];save('environment/arithmetic_project.json',project)
req=prior('/requirements');req['content']['title']='SYNTHETIC test load';req['content']['description']='Controlled arithmetic software test only';req['content']['target']={'kind':'TEXT','value':'SYNTHETIC test load'}
_,wr=call('POST',pre+'/requirements',req,'Synthetic load fixture requirement');rr=wr['requirements'][0]
call('POST',pre+'/requirements/'+rr['id']+'/approve',{'expected_revision':rr['revision']},'Explicit fixture intent review')
arches=[]
for i in range(2):
 a=prior('/system-architectures');a['name']='SYNTHETIC calculation concept '+str(i);a['capabilities'][0]['requirement_ids']=[rr['id']]
 _,x=call('POST',pre+'/system-architectures',a,'Synthetic concept');arches.append(x['id'])
_,cmp=call('POST',pre+'/comparisons',{'name':'Synthetic arithmetic concepts','architecture_ids':arches},'Synthetic comparison')
_,ev=call('POST',pre+'/comparisons/'+cmp['id']+'/evaluate',purpose='Evaluate synthetic concepts');_,cw=call('GET',pre+'/comparison-workspace',purpose='Synthetic comparison fingerprint')
call('POST',pre+'/system-architectures/'+arches[0]+'/select',{'comparison_id':cmp['id'],'evaluation_id':ev['evaluation_id'],'expected_fingerprint':cw['workspace']['fingerprint'],'rationale':'QA2 explicitly selects synthetic software-test concept only','acknowledged':True,'known_risks':['No physical design qualification'],'unverified_requirements':[rr['id']]},'Synthetic concept selection')
f=prior('/functional-blocks');f.update(name='SYNTHETIC load',category='PROCESSING',requirement_ids=[rr['id']]);_,block=call('POST',pre+'/functional-blocks',f,'Synthetic load block')
call('POST',pre+'/functional-blocks/'+block['id']+'/review',{'expected_revision':1,'status':'APPROVED'},'Explicit fixture function review')
call('POST',pre+'/functional-architecture/validate',purpose='Validate synthetic fixture');_,fw=call('GET',pre+'/functional-workspace',purpose='Synthetic fixture fingerprint')
s,b=call('POST',pre+'/functional-architecture/approve',{'expected_fingerprint':fw['fingerprint'],'rationale':'Synthetic arithmetic fixture only; no production validation','acknowledged':True},'Fixture baseline')
assert s==200,b
call('POST',pre+'/power-architecture',{'name':'SYNTHETIC single-load arithmetic','description':'Not device specifications','warning_margin_percent':20},'Create isolated arithmetic power model')
_,w=call('GET',pre+'/power-workspace',purpose='Read current power templates');T=w['templates'];created=[]
def q(v,u):return {'value':v,'unit':u,'origin':'ENGINEER_ENTERED','evidence_ids':[],'rationale':'SYNTHETIC arithmetic vector only; not a product specification or measurement'}
def voltage(v):return {k:q(v,'V') for k in ['minimum','nominal','maximum']}
def add(kind,updates):
 inp=copy.deepcopy(T[kind]);inp.update(updates);inp['name']='SYNTHETIC '+kind
 s,r=call('POST',pre+'/power-records',{'entity':{'kind':kind,'input':inp},'expected_revision':None,'rationale':'Controlled software arithmetic oracle only'},'Add synthetic '+kind)
 assert s==200,r
 created.append(r['id']);return r['id']
src=add('SOURCE',{'voltage':voltage(3.7),'current_limit':q(2,'A'),'peak_limit':q(3,'A'),'power_limit':q(10,'W')})
rail=add('RAIL',{'voltage':voltage(3.3),'current_limit':q(1,'A'),'peak_limit':q(2,'A')})
stage=add('STAGE',{'input_node_id':src,'output_rail_id':rail,'conversion_type':'BUCK','efficiency_model':'CONSTANT_EFFICIENCY','efficiency':q(90,'%'),'quiescent_current':q(1,'mA')})
load=add('LOAD',{'functional_block_id':block['id'],'rail_id':rail,'voltage':voltage(3.3)})
mode=add('MODE',{});add('PROFILE',{'load_id':load,'mode_id':mode,'typical':q(100,'mA'),'maximum':q(200,'mA'),'peak':q(300,'mA')})
path=add('PATH',{'source_id':src,'condition':'Synthetic single active source'})
add('SCENARIO',{'assignments':[{'load_id':load,'mode_id':mode}],'active_stage_ids':[stage],'active_path_ids':[path],'duty_percent':100,'peak_policy':'SIMULTANEOUS','concurrency_reason':'One synthetic load'})
add('BATTERY',{'source_id':src,'voltage':voltage(3.7),'rated_capacity':q(2,'Ah'),'usable_fraction':q(.8,'ratio'),'continuous_limit':q(2,'A'),'peak_limit':q(3,'A')})
for rid in created:call('POST',pre+'/power-records/'+rid+'/review',{'status':'APPROVED','expected_revision':1,'rationale':'Explicit acceptance of test-vector input only'},'Review synthetic input')
s,calc=call('POST',pre+'/power-architecture/calculate',purpose='Independent oracle comparison')
expected=.33/.9+.0037;peak=.99/.9+.0037;runtime=(3.7*2*.8)/expected
values=[('ENG-AVG',expected,calc.get('average_power_w'),'W'),('ENG-PEAK',peak,calc.get('peak_power_w'),'W'),('ENG-RUNTIME',runtime,calc.get('runtimes',[{}])[0].get('runtime_h'),'h')]
for cid,oracle,actual,unit in values:check(cid,6,'Arithmetic','Independent '+cid,actual is not None and math.isclose(actual,oracle,rel_tol=1e-9),'Independent oracle '+str(oracle),{'actual':actual,'unit':unit},category='Engineering calculation')
save('engineering/arithmetic_oracle.json',{'scope':'Separate synthetic project; not BLE product specifications','formulas':['Psource=Vrail*Iload/efficiency+Vsource*Iq','Usable energy=Vnom*Ah*usable_fraction','Runtime=usable_energy/Pavg'],'checks':[{'id':cid,'expected':ex,'actual':ac,'unit':u} for cid,ex,ac,u in values],'calculation':calc})
