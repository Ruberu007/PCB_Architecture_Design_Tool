import subprocess,time,json,os
from pathlib import Path
root=Path(__file__).resolve().parents[2];node='/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node'
checks=[('rust_fmt',['cargo','fmt','--all','--check'],root),('rust_check',['cargo','check','--workspace','--locked'],root),('rust_clippy',['cargo','clippy','--workspace','--all-targets','--all-features','--locked','--','-D','warnings'],root),('rust_tests',['cargo','test','--workspace','--locked'],root),('frontend_lint',[node,'node_modules/eslint/bin/eslint.js','.','--max-warnings','0'],root/'frontend'),('frontend_tests',[node,'node_modules/vitest/vitest.mjs','run'],root/'frontend'),('frontend_types',[node,'node_modules/typescript/bin/tsc','-b'],root/'frontend'),('frontend_build',[node,'node_modules/vite/bin/vite.js','build'],root/'frontend')]
results=[]
for name,cmd,cwd in checks:
 start=time.time();log=root/'QA/logs'/f'{name}.log'
 with log.open('w') as f: p=subprocess.run(cmd,cwd=cwd,stdout=f,stderr=subprocess.STDOUT)
 results.append(dict(name=name,command=cmd,exit_code=p.returncode,duration_seconds=round(time.time()-start,2),status='PASS' if p.returncode==0 else 'FAIL',log=str(log.relative_to(root))))
 (root/'QA/test_cases/automated_checks.json').write_text(json.dumps(results,indent=2))
 print(name,p.returncode,flush=True)
