from qa2_api import *
import copy,hashlib
P=load('environment/main_project.json',{})['id'];pre=f'/api/projects/{P}';ids=load('environment/m12_ids.json',{})
for kind,did in ids['diagrams'].items():
 s,detail=call('GET',pre+'/diagrams/'+did,purpose='Independent diagram endpoint integrity check')
 d=detail['diagram'];nodes={n['id'] for n in d['nodes']};bad=[e['id'] for e in d['edges'] if e['source_node_id'] not in nodes or e['target_node_id'] not in nodes]
 check('M12-GEN-'+kind,12,'Diagrams',kind+' actual source/target endpoint integrity',s==200 and len(nodes)>0 and not bad,'No dangling source_node_id/target_node_id',{'nodes':len(nodes),'edges':len(d['edges']),'dangling':bad},category='Engineering integrity')
 save('engineering/rechecked_'+kind+'.json',detail)
# Unsupported premature finalize and ownership checks use a separate empty-state project.
empty=load('environment/browser_projects.json',{})['empty'];e='/api/projects/'+empty
_,ew=call('GET',e+'/diagrams',purpose='Empty project prerequisite context')
s,b=call('POST',e+'/architecture/finalize',{'actor':'QA2 negative test','expected_fingerprint':ew['fingerprint'],'expected_revision':None,'input':{'decision':'ACCEPT_WITH_EXCEPTIONS','rationale':'QA2 negative test only','acknowledge_boundaries':True}},'Valid contract: premature finalization blocked')
check('M12-002',12,'Package','Final architecture refuses missing prerequisites with valid request',400<=s<500,'4xx prerequisite refusal',b)
s,b=call('GET',e+'/diagrams/'+ids['diagrams']['SYSTEM_OVERVIEW'],purpose='Cross-project diagram ownership')
check('SEC-DIAGRAM-OWNER',0,'Security','Cross-project diagram reference rejected',s==404,'404',b,category='Security')
# Presentation-only mutation on the disposable main project; prior frozen package remains evidence.
did=ids['diagrams']['SYSTEM_OVERVIEW'];_,detail=call('GET',pre+'/diagrams/'+did,purpose='Real layout DTO');d=detail['diagram'];layout=copy.deepcopy(d['layout']);first=next(iter(layout['positions']));oldx=layout['positions'][first]['x'];layout['positions'][first]['x']=oldx+32
_,w=call('GET',pre+'/diagrams',purpose='Current layout fingerprint')
s,b=call('PATCH',pre+'/diagrams/'+did+'/layout',{'actor':'QA2 presentation-only test','expected_fingerprint':w['fingerprint'],'expected_revision':d['revision'],'input':layout},'Save actual presentation layout as new revision')
_,new=call('GET',pre+'/diagrams/'+did,purpose='Reload presentation layout');nd=new['diagram']
check('M12-005',12,'Diagrams','Layout edit persists as new immutable revision',s==200 and nd['revision']==d['revision']+1 and nd['layout']['positions'][first]['x']==oldx+32,'Revision increments and x+32 persists',{'http':s,'revision':nd['revision'],'x':nd['layout']['positions'][first]['x']})
_,h=call('GET',pre+'/diagrams/'+did+'/history',purpose='Immutable layout history');check('M12-006',12,'Diagrams','History retains prior presentation revision',len(h)>=2,'At least two immutable revisions',len(h))
s,z=call('GET',pre+'/engineering-package/'+ids['package']+'/download?format=zip',purpose='Frozen package unchanged after current layout changes',raw=True)
old=(Q/'engineering/exports/engineering_package.zip').read_bytes();check('PKG-IMMUTABLE',12,'Package','Frozen package bytes preserved after presentation revision',s==200 and hashlib.sha256(z).digest()==hashlib.sha256(old).digest(),'Same SHA256',{'http':s,'sha256':hashlib.sha256(z).hexdigest()})
_,w=call('GET',pre+'/diagrams',purpose='Current final-baseline status after presentation change');save('engineering/after_layout_workspace.json',w)
