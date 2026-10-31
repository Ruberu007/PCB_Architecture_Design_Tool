"""QA-only launcher: credential read without echo and passed only through child env."""
import os,getpass,subprocess
from pathlib import Path
root=Path(__file__).resolve().parents[2]
key=getpass.getpass('OpenAI QA credential (hidden input): ')
if not key.strip(): raise SystemExit('Credential unavailable')
env=os.environ.copy();env.update(OPENAI_API_KEY=key,PCB_AI_API_KEY=key,PCB_CONFIG=str(root/'QA/artifacts/provider.toml'),PCB_PORT='3150',PCB_DATABASE_URL='sqlite:///private/tmp/pcb-e2e-qa-20261025.db',RUST_LOG='pcb_server=info,tower_http=warn')
with (root/'QA/logs/sanitized_backend.log').open('a') as log:
 child=subprocess.Popen([str(root/'target/debug/pcb-server')],cwd=root,env=env,stdout=log,stderr=log)
 print('QA backend process started on 127.0.0.1:3150; isolated DB; credential not persisted.',flush=True)
 try:child.wait()
 except KeyboardInterrupt:child.terminate();child.wait(timeout=10)
