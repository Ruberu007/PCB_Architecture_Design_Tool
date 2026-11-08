from qa2_api import *
import re
B=load('environment/main_ids.json',{})['blocks']
# Adapt earlier QA harness expectations to IDs generated in this fresh isolated run.
p=Q/'scripts/m8_selection.py';s=p.read_text()
for old,new in [('BLOCK-010',B['PROCESSING']),('BLOCK-011',B['BATTERY']),('BLOCK-012',B['CHARGING'])]:s=s.replace(old,new)
p.write_text(s)
exec(compile(s,str(p),'exec'))
# Subsequent copied scripts use the same isolated project.
for filename in ['m9_verification.py','m10_completeness.py','m11_traceability.py','m12_diagrams_package.py']:
 text=(Q/'scripts'/filename).read_text()
 if filename=='m11_traceability.py':
  text=text.replace('BLOCK-010',B['PROCESSING'])
 exec(compile(text,str(Q/'scripts'/filename),'exec'))
