"""QA2 automated regression. Non-modifying: build outputs, caches and temp files go to scratch."""
import subprocess, time, json, os, sys
from pathlib import Path
R = Path(__file__).resolve().parents[4]; S = Path(os.environ['QA2_SCRATCH'])
NODE = '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node'
F = R / 'frontend'; CFG = R / 'QA2/runs/2026-11-08/scripts/config'
env = dict(os.environ, CARGO_TARGET_DIR=str(S / 'target'), TMPDIR=str(S / 'tmp') + '/', QA2_VITE_CACHE=str(S / 'vite-cache'), QA2_DIST=str(S / 'dist'), CARGO_TERM_COLOR='never', NO_COLOR='1', FORCE_COLOR='0')
env.pop('PCB_AI_API_KEY', None)
checks = [
    ('rust_fmt', ['cargo', 'fmt', '--all', '--', '--check'], R),
    ('rust_check', ['cargo', 'check', '--workspace', '--locked', '--offline'], R),
    ('rust_clippy', ['cargo', 'clippy', '--workspace', '--all-targets', '--all-features', '--locked', '--offline', '--', '-D', 'warnings'], R),
    ('rust_tests', ['cargo', 'test', '--workspace', '--locked', '--offline'], R),
    ('frontend_types', [NODE, 'node_modules/typescript/bin/tsc', '-p', 'tsconfig.json', '--noEmit'], F),
    ('frontend_lint', [NODE, 'node_modules/eslint/bin/eslint.js', '.', '--max-warnings', '0'], F),
    ('frontend_tests', [NODE, 'node_modules/vitest/vitest.mjs', 'run', '--config', str(CFG / 'qa2.vitest.config.mjs')], F),
    ('frontend_build', [NODE, 'node_modules/vite/bin/vite.js', 'build', '--config', str(CFG / 'qa2.vite.config.mjs')], F),
]
only = set(sys.argv[1:])
out = R / 'QA2/runs/2026-11-08/test_cases' / ('automated_' + os.environ.get('QA2_CHECK_GROUP', 'checks') + '.json')
results = json.loads(out.read_text()) if out.exists() else []
for name, cmd, cwd in checks:
    if only and name not in only: continue
    start = time.time(); log = R / 'QA2/runs/2026-11-08/logs' / f'{name}.log'
    with log.open('w') as f:
        f.write('$ ' + ' '.join(cmd) + f'\n# cwd={cwd}\n'); f.flush()
        p = subprocess.run(cmd, cwd=cwd, env=env, stdout=f, stderr=subprocess.STDOUT)
    results = [r for r in results if r['name'] != name]
    results.append(dict(name=name, command=' '.join(c.replace(str(R), '<repo>').replace(str(S), '<scratch>') for c in cmd), cwd=str(cwd.relative_to(R)) or '.', exit_code=p.returncode, duration_seconds=round(time.time() - start, 2), result='PASS' if p.returncode == 0 else 'FAIL', log=str(log.relative_to(R))))
    out.write_text(json.dumps(results, indent=2) + '\n')
    print(name, p.returncode, round(time.time() - start, 1), flush=True)
