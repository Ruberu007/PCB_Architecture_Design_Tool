from qa_api import *
import copy,math
p=load('QA/artifacts/project.json',{})['id'];pre='/api/projects/'+p
_,w=call('GET',pre+'/power-workspace',purpose='Inspect unknown power test inputs')
t=w['templates'];created=[]
def q(v,u):return {'value':v,'unit':u,'origin':'ENGINEER_ENTERED','evidence_ids':[],'rationale':'Controlled QA arithmetic test vector only; NOT a measured product specification'}
def voltage(v):return {k:q(v,'V') for k in ['minimum','nominal','maximum']}
def add(kind,changes):
 v=copy.deepcopy(t[kind]);v.update(changes);v['name']='QA arithmetic vector '+kind
 s,r=call('POST',pre+'/power-records',{'entity':{'kind':kind,'input':v},'expected_revision':None,'rationale':'Controlled deterministic arithmetic test, not device performance'},'Controlled power '+kind)
 if s!=200:raise RuntimeError(r)
 created.append(r['id']);return r['id']
s=add('SOURCE',{'voltage':voltage(5),'current_limit':q(2,'A'),'peak_limit':q(3,'A'),'power_limit':q(10,'W')})
r=add('RAIL',{'voltage':voltage(3.3),'current_limit':q(1,'A'),'peak_limit':q(2,'A')})
st=add('STAGE',{'input_node_id':s,'output_rail_id':r,'conversion_type':'BUCK','efficiency_model':'CONSTANT_EFFICIENCY','efficiency':q(90,'%'),'quiescent_current':q(1,'mA')})
l=add('LOAD',{'functional_block_id':'BLOCK-001','rail_id':r,'voltage':voltage(3.3)})
m=add('MODE',{})
add('PROFILE',{'load_id':l,'mode_id':m,'typical':q(100,'mA'),'maximum':q(200,'mA'),'peak':q(300,'mA')})
pa=add('PATH',{'source_id':s,'condition':'QA controlled external power path'})
add('SCENARIO',{'assignments':[{'load_id':l,'mode_id':m}],'active_stage_ids':[st],'active_path_ids':[pa],'duty_percent':100,'peak_policy':'SIMULTANEOUS','concurrency_reason':'One controlled QA load; not the full device budget'})
for id in created:call('POST',pre+'/power-records/'+id+'/review',{'status':'APPROVED','expected_revision':1,'rationale':'Accept QA vector input only; no manufacturer evidence claimed'},'Explicit arithmetic input review')
_,calc=call('POST',pre+'/power-architecture/calculate',purpose='Independent calculation oracle comparison')
expected=3.3*(100/1000)/.9+5*(1/1000);peak=3.3*(300/1000)/.9+5*.001
checks=[{'id':'ENG-POWER-AVG','expected':expected,'actual':calc.get('average_power_w'),'unit':'W','status':'PASS' if math.isclose(calc.get('average_power_w') or -1,expected,rel_tol=1e-9) else 'FAIL'},{'id':'ENG-POWER-PEAK','expected':peak,'actual':calc.get('peak_power_w'),'unit':'W','status':'PASS' if math.isclose(calc.get('peak_power_w') or -1,peak,rel_tol=1e-9) else 'FAIL'},{'id':'ENG-RUNTIME-UNKNOWN','status':'PASS' if not calc.get('runtimes') else 'NOT_RUN','actual':'No product battery capacity was invented'}]
save('QA/engineering/power_calculation_review.json',{'scope':'Controlled QA arithmetic vectors, not product specifications','formula':'Psource = Vrail * Iload / efficiency + Vsource * Iquiescent','checks':checks,'calculation':calc})
print(checks)
