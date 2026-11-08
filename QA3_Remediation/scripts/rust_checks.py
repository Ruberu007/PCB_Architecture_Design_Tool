import subprocess,json,re,time,pathlib
out=pathlib.Path('QA3_Remediation');results=[]
for name,cmd in [('fmt',['cargo','fmt','--all','--check']),('check',['cargo','check','--workspace','--locked','--offline']),('clippy',['cargo','clippy','--workspace','--all-targets','--all-features','--locked','--offline','--','-D','warnings']),('test',['cargo','test','--workspace','--locked','--offline'])]:
 start=time.time()
 with (out/'logs'/f'rust_{name}.log').open('w') as f:result=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT)
 row={'name':name,'command':cmd,'exit_code':result.returncode,'seconds':round(time.time()-start,2),'status':'PASS' if result.returncode==0 else 'FAIL'}
 if name=='test':
  text=(out/'logs'/f'rust_{name}.log').read_text();matches=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
  row.update(dict(zip(['passed','failed','ignored'],[sum(int(x[i]) for x in matches) for i in range(3)])))
 results.append(row);(out/'regression/rust_test_results.json').write_text(json.dumps(results,indent=2));print(json.dumps(row),flush=True)
