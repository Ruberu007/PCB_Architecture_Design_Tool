from qa_api import *
p=load('QA/artifacts/project.json',{})['id'];prefix='/api/projects/'+p
items=[('SENSOR','Measure ambient temperature and relative humidity','Measure ambient temperature and relative humidity. No accuracy or resolution value is specified.'),('BLE','Communicate with smartphone through BLE','Communicate with a smartphone through Bluetooth Low Energy. No RF range or throughput is specified.'),('BATTERY','Rechargeable single-cell battery','Use a rechargeable single-cell Li-ion or Li-polymer battery. Capacity and runtime are not specified.'),('CHARGING','USB-C charging','Support charging through a USB-C connector. Charging current and power negotiation are unspecified.'),('POWER','Low-power operation','Support low-power operation. Duty cycle and current limits are unspecified.'),('MECHANICAL','Compact handheld enclosure','Be suitable for a compact handheld enclosure. Exact PCB dimensions are unspecified.')]
for category,title,description in items:
 content={'category':category,'title':title,'description':description,'requirement_type':'TEXT','target':{'kind':'TEXT','value':title},'unit':None,'tolerance':None,'minimum':None,'maximum':None,'priority':'MANDATORY'}
 s,w=call('POST',prefix+'/requirements',{'content':content},'Engineer-entered user-stated requirement; not AI output')
 if s!=200:continue
 req=w['requirements'][-1];rid=req['id'];revision=req['revision']
 call('POST',prefix+f'/requirements/{rid}/approve',{'expected_revision':revision},'Explicit QA engineer approval of source intent only')
call('GET',prefix+'/requirements/baseline',purpose='Approved manual baseline; no fabricated numeric constraints')
for endpoint in ['research-workspace','comparison-workspace','functional-workspace','power-workspace','component-workspace','component-selection/workspace','verification/workspace','completeness/workspace','traceability/workspace','diagrams']:
 call('GET',prefix+'/'+endpoint,purpose='Current engineering workspace and prerequisite state')
for path,body in [('functional-architecture/generate',{}),('power-architecture',{'name':'QA power','description':'Prerequisite guard test','warning_margin_percent':20}),('diagrams/generate',{'actor':'QA engineer','expected_fingerprint':'deliberately-invalid','expected_revision':None,'input':{'diagram_type':'SYSTEM_OVERVIEW','diagram_id':None}})]:
 call('POST',prefix+'/'+path,body,'Reject missing prerequisite or stale fingerprint; no AI call expected')
