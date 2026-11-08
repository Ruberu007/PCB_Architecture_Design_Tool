from qa2_api import *
text=(Q/'scripts/m8_selection.py').read_text()
exec(compile(text[:text.index("s, d = mut('selections'")],str(Q/'scripts/m8_selection.py'),'exec'))
w=sw();choices={item['input']['component_id']:item['id'] for item in w['selections']}
sa=choices['COMP-001'];sb=choices['COMP-002']
exec(compile(text[text.index("r = [mut('allocations'"):],str(Q/'scripts/m8_selection.py'),'exec'))
for filename in ['m9_verification.py','m10_completeness.py','m11_traceability.py','m12_diagrams_package.py']:
 content=(Q/'scripts'/filename).read_text()
 if filename=='m11_traceability.py':content=content.replace('BLOCK-010',load('environment/main_ids.json',{})['blocks']['PROCESSING']).replace('SEL-004',sa)
 exec(compile(content,str(Q/'scripts'/filename),'exec'))
