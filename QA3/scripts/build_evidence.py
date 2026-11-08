"""Assemble QA3 structured evidence from raw run outputs (read-only inputs; writes only under QA3/).

Usage: python3 -I build_evidence.py <scratch_dir>
"""
import csv, json, os, sys, hashlib, shutil, re

S = sys.argv[1]
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
Q = os.path.join(ROOT, 'QA3')
J = lambda p: json.load(open(p))
def W(rel, obj):
    p = os.path.join(Q, rel); os.makedirs(os.path.dirname(p), exist_ok=True)
    json.dump(obj, open(p, 'w'), indent=1)

# ---------------- Adjudication overrides (documented, evidence-based) ----------------
OVERRIDE = {
    'QA3-DEF009-16': ('INFO', 'Conservative: a rechargeable NiMH requirement also derives the generic protection investigation. Not harmful (investigation, not a missing-hardware claim); out of DEF-009 lithium scope.'),
    'QA3-DEF003-04': ('FAIL', 'Harness assertion was lenient. Manual inspection of data/architecture.json: rejected/identity-unconfirmed COMP-003 is labelled only lifecycle STALE (no REJECTED/not-selected marker); never-selected COMP-004 is CURRENT/IDENTITY_CONFIRMED; the rejected selection SEL-004 is absent. Only COMPONENT_SELECTION.input.status distinguishes selections. Residual ambiguity -> QA3-DEF-007.'),
}

# ---------------- Harness (in-process API) ----------------
H = J(f'{S}/hfinal/harness_results.json') + J(f'{S}/hprep/harness_results.json')
for r in H:
    if r['test_id'] in OVERRIDE:
        r['status'], note = OVERRIDE[r['test_id']]; r['notes'] = (r.get('notes') or '') + ' QA3 ADJUDICATION: ' + note
harness_requests = J(f'{S}/hfinal/harness_requests.json') + J(f'{S}/hprep/harness_requests.json')

# ---------------- Live binary ----------------
LIVE = J(f'{S}/live/live_results.json')
for r in LIVE['results']:
    r.setdefault('notes', '')

# ---------------- Browser ----------------
BF = J(os.path.join(Q, 'frontend/browser_final.json'))
BM = J(os.path.join(Q, 'frontend/browser_main.json'))
D7 = J(os.path.join(Q, 'frontend/def007_browser_results.json'))

def browser_cases(b, label, note):
    out = []
    for r in b['results']:
        st = r['status']
        if label == 'main' and 'DIAG' in r['id']:
            st = 'NOT_APPLICABLE'
        out.append({'test_id': r['id'], 'category': 'Browser', 'milestone': None, 'related_qa2_defect': {'DEF004': 'DEF-004', 'DEF005': 'DEF-005', 'DEF008': 'DEF-008'}.get(next((k for k in ('DEF004', 'DEF005', 'DEF008') if k in r['id']), ''), ''),
                    'title': f"{r.get('title') or r['id']} ({label})", 'expected_result': 'Loads; no page/console errors; no 5xx; no document overflow or clipped controls',
                    'actual_result': {k: r.get(k) for k in ('route', 'viewport', 'metrics', 'page_errors', 'server_errors', 'http_4xx', 'tabs', 'open_button', 'nodes_rendered', 'edges_rendered', 'unallocated_metric', 'note_present', 'saved', 'local', 'session', 'dom', 'error') if r.get(k) not in (None, [], {})},
                    'status': 'PASS' if st == 'INFO' and 'DEF005' in r['id'] and label == 'final' else st,
                    'execution_type': 'BROWSER (Chromium 151, real pcb-server, disposable DB)', 'evidence': f'QA3/frontend/browser_{label}.json; QA3/screenshots/*_{label}_*',
                    'notes': note + (' Diagram canvases not applicable in this state: every diagram STALE after the unrelated-source import (QA3-DEF-001).' if label == 'main' and 'DIAG' in r['id'] else '')
                            + (' UI shows "Missing capability mappings: REQ-007" on Architecture B (verified by direct page-text read).' if 'DEF005' in r['id'] else '')})
    return out
B_CASES = browser_cases(BF, 'final', 'Approved-state DB (fresh copy of the final harness main DB).') + browser_cases(BM, 'main', 'State after importing two real manufacturer datasheets (TI TPS6274x, Microchip MCP73831).')
for r in D7:
    r['evidence'] = 'QA3/frontend/def007_browser_results.json; screenshots *_def007r2_*'
RESP = [dict(x, label='final') for x in BF['responsive']] + [dict(x, label='main') for x in BM['responsive']]

# ---------------- Automated gates ----------------
steps = [json.loads(l) for l in open(f'{S}/logs/rust_steps.jsonl')] + [json.loads(l) for l in open(f'{S}/logs/fe_steps.jsonl')]
rust_log = open(os.path.join(Q, 'logs/sanitized_test_logs/rust_test.log')).read()
suites = re.findall(r'Running (\S+) \(.*?\)\ntest result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored', rust_log)
tot = [sum(int(m.group(i)) for m in re.finditer(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', rust_log)) for i in (1, 2, 3)]
ignored = ['completeness.rs::serve_completeness_fixture', 'research.rs::live_public_html_and_pdf_fetch_parse', 'traceability.rs::diagram_tests::serve_diagram_fixture', 'traceability.rs::serve_traceability_fixture', 'verification.rs::serve_verification_fixture']
W('backend/rust_test_results.json', {
    'commands': [s for s in steps if s['step'].startswith('rust')],
    'totals': {'passed': tot[0], 'failed': tot[1], 'ignored': tot[2]},
    'suites': [{'suite': a, 'passed': int(b), 'failed': int(c), 'ignored': int(d)} for a, b, c, d in suites],
    'opt_in_ignored_inventory': [
        {'test': ignored[0], 'reason': 'Starts an M10 fixture server on 3140 for frontend completeness integration', 'qa3_status': 'NOT_RUN', 'coverage_note': 'M10 API flow exercised end-to-end by QA3 harness (main workflow, DEF-004/DEF-009)'},
        {'test': ignored[1], 'reason': 'Public HTTPS fetch smoke (network)', 'qa3_status': 'PASS', 'evidence': 'QA3/logs/sanitized_test_logs/rust_optin_live_public_fetch.log'},
        {'test': ignored[2], 'reason': 'In-memory M12 fixture on 3142 for frontend acceptance (DEF-014 subject)', 'qa3_status': 'PASS (served >32 min + fresh instance 11.5 min idle)', 'evidence': 'QA3/engineering/def014_idle_probe_results.json; diagram_package_integration_after_11min_idle.log'},
        {'test': ignored[3], 'reason': 'M11 fixture server for frontend traceability integration', 'qa3_status': 'NOT_RUN', 'coverage_note': 'M11 flow covered by harness main workflow'},
        {'test': ignored[4], 'reason': 'M9 fixture server for frontend verification integration', 'qa3_status': 'NOT_RUN', 'coverage_note': 'M9 flow covered by harness main workflow'}],
    'remediation_baseline_comparison': '197 reported before final legacy-reuse refinement; QA3 measured 198 passed / 0 failed / 5 ignored'})
vt = J(f'{S}/logs/vitest.json')
skipped = [{'file': f['name'].split('/src/')[1], 'test': t['title']} for f in vt['testResults'] for t in f['assertionResults'] if t['status'] != 'passed']
W('frontend/frontend_test_results.json', {
    'commands': [s for s in steps if s['step'].startswith('frontend')],
    'vitest': {'total': vt['numTotalTests'], 'passed': vt['numPassedTests'], 'skipped': vt['numPendingTests'], 'failed': vt['numFailedTests'], 'files_passed': vt['numPassedTestSuites'], 'files_skipped': vt['numPendingTestSuites']},
    'skipped_opt_in': skipped,
    'opt_in_executed': [{'test': 'diagrams.integration.test.tsx', 'result': 'PASS (1/1) against a fresh opt-in M12 fixture after an 11.5-minute idle', 'evidence': 'QA3/logs/sanitized_test_logs/diagram_package_integration_after_11min_idle.log',
                         'prior_attempt': 'Attempt 1 failed its precondition (fixture already had 8 diagrams generated by the QA3 idle probe) — QA3 harness sequencing, not an application defect; log retained.'}],
    'opt_in_not_run_reason': 'Other integration tests need dedicated synthetic fixture servers (milestone6/7/8 smoke examples, M9/M10/M11 fixtures); equivalent API flows are covered by the QA3 harness. Recorded NOT_RUN, not FAIL.'})
W('frontend/browser_test_results.json', {'chromium': '151.0.7922.34', 'runs': {'final': {'results': BF['results'], 'console_errors': [c for c in BF['console'] if c['type'] in ('error', 'pageerror')], 'network_failures': [n for n in BF['network'] if n.get('status', 0) >= 500 or (n.get('failure') and not n.get('expected_cancellation'))]},
                                                                             'main': {'results': BM['results'], 'console_errors': [c for c in BM['console'] if c['type'] in ('error', 'pageerror')], 'network_failures': [n for n in BM['network'] if n.get('status', 0) >= 500 or (n.get('failure') and not n.get('expected_cancellation'))]}},
                                         'def007': D7, 'harness_errors_disclosed': ['First audit attempt used the Vite dev server from a QA3-located config: react-refresh resolution failed (error overlay) and the route regex skipped numbered routes. 19 invalid captures were discarded and the audit re-run against a production build.',
                                                                                  'DEF-007 attempt 1: page.goto to the same hash URL did not reload the SPA; results retained in def007_browser_results_attempt1_no_reload.json and superseded.']})
W('frontend/responsive_test_results.json', {'viewports': ['390x844', '768x1024', '1280x800', '1440x900', '1920x1080'], 'results': RESP,
                                            'summary': {lbl: {'checked': len([r for r in RESP if r['label'] == lbl]), 'fail': [r['id'] for r in RESP if r['label'] == lbl and r['status'] != 'PASS']} for lbl in ('final', 'main')}})

# ---------------- API results ----------------
inv = J(os.path.join(Q, 'backend/api_route_inventory.json'))
W('backend/api_test_results.json', {'route_inventory_count': len(inv), 'route_inventory': 'QA3/backend/api_route_inventory.json',
                                    'in_process_requests': len(harness_requests), 'live_binary_requests': len(LIVE['requests']),
                                    'live_any_response_contained_dummy_key': LIVE['any_response_contained_dummy_key'],
                                    'live_results': LIVE['results'], 'in_process_request_log': harness_requests, 'live_request_log': LIVE['requests']})

# ---------------- Test case register ----------------
cases = []
def add(r, default_type):
    cases.append({'Test ID': r['test_id'], 'Category': r.get('category', ''), 'Milestone': r.get('milestone', ''), 'Related QA2 defect': r.get('related_qa2_defect', ''),
                  'Preconditions': 'Disposable QA3 database; ' + r.get('execution_type', default_type), 'Test steps': r.get('test_steps') or r.get('title', ''),
                  'Expected result': r.get('expected_result', ''), 'Actual result': json.dumps(r.get('actual_result'), ensure_ascii=False)[:1500],
                  'Status': r['status'], 'Evidence': r.get('evidence', ''), 'Execution time': f"{r.get('execution_ms', '')} ms" if r.get('execution_ms') is not None else '', 'Notes': r.get('notes', '')})
for r in H: add(r, 'IN_PROCESS_API')
for r in LIVE['results']: add(r, 'LIVE_BINARY')
for r in D7: add(r, 'BROWSER')
for r in B_CASES: add(r, 'BROWSER')
gate = {'rust_fmt': 'Rust formatting check', 'rust_check': 'cargo check', 'rust_clippy': 'clippy -D warnings', 'rust_test': 'Rust workspace tests', 'rust_test_list_ignored': 'Inventory of ignored tests',
        'frontend_tsc': 'TypeScript type check', 'frontend_eslint': 'ESLint', 'frontend_vitest': 'Vitest', 'frontend_build': 'Production build'}
for s in steps:
    cases.append({'Test ID': f"QA3-AUTO-{s['step']}", 'Category': 'Automated gate', 'Milestone': '', 'Related QA2 defect': '', 'Preconditions': 'Existing repository command; outputs redirected outside repo',
                  'Test steps': s['command'], 'Expected result': 'exit 0', 'Actual result': f"exit {s['exit']}", 'Status': 'PASS' if s['exit'] == 0 else 'FAIL', 'Evidence': f"QA3/logs/sanitized_test_logs/{s['step']}.log", 'Execution time': f"{s['seconds']} s", 'Notes': ''})
mig = open(os.path.join(Q, 'logs/sanitized_test_logs/migration_0014_run.log')).read()
extra = [
    ('QA3-MIG-01', 'Database', 12, 'DEF-013', 'Migration 0014 applies to a populated pre-remediation (0013) DB without data loss', 'requirement rows identical; counts equal; integrity ok', 'requirement rows identical: YES' in mig and 'integrity_check: ok / ok' in mig),
    ('QA3-MIG-02', 'Database', 2, 'DEF-013', 'Legacy analysis (no fingerprint row) is reused after upgrade and fingerprint back-filled', 'drafts unchanged (5); 1 fingerprint row', 'post-upgrade identical analyze drafts: 5' in mig and 'requirement_analysis_fingerprints=1' in mig),
    ('QA3-MIG-03', 'Database', 2, 'DEF-013', 'Upgraded data persists across restart', 'counts unchanged after restart', 'restart workspace drafts: 5 analyses: 1' in mig),
    ('QA3-MIG-04', 'Database', 1, '', 'Copy of production DB (migration 0004, 0 projects) upgrades to 0014; original untouched', 'migrations 1..14; integrity ok', 'prod copy after: migrations=1,2,3,4,5,6,7,8,9,10,11,12,13,14' in mig),
    ('QA3-DEF014-01', 'Defect', 12, 'DEF-014', 'In-memory M12 fixture usable immediately, under repeated requests and after 11 min and >32 min idle', 'no DATABASE_ERROR; all 200', all(p['all_ok'] and not p['database_error_seen'] for p in J(os.path.join(Q, 'engineering/def014_idle_probe_results.json'))['probes'])),
    ('QA3-DEF014-02', 'Defect', 12, 'DEF-014', 'Fresh fixture after 11.5 min idle: React/Rust diagram generation, review, finalize and package export', 'integration test 1/1 PASS', '1 passed' in open(os.path.join(Q, 'logs/sanitized_test_logs/diagram_package_integration_after_11min_idle.log')).read()),
    ('QA3-STALE-01', 'Defect', 9, 'DEF-002', 'Importing one unrelated manufacturer datasheet must not invalidate approved downstream baselines', 'M9–M12 remain current', False),
]
for tid, cat, ms, d, title, exp, ok in extra:
    cases.append({'Test ID': tid, 'Category': cat, 'Milestone': ms, 'Related QA2 defect': d, 'Preconditions': 'Disposable DB; real pcb-server binary', 'Test steps': title, 'Expected result': exp,
                  'Actual result': 'see evidence' if tid != 'QA3-STALE-01' else 'M5 selection_current stays true, but M9 run, M10 runs, M11 baseline, all 5 M12 diagrams and the final architecture baseline become STALE',
                  'Status': 'PASS' if ok else 'FAIL', 'Evidence': {'QA3-STALE-01': 'QA3/engineering/engineering_validation.md §Unrelated research cascade; screenshots *_main_*'}.get(tid, 'QA3/logs/sanitized_test_logs/migration_0014_run.log' if 'MIG' in tid else 'QA3/engineering/def014_idle_probe_results.json'), 'Execution time': '', 'Notes': ''})
cases.append({'Test ID': 'QA3-RESP-COMP-1280', 'Category': 'Responsive', 'Milestone': 7, 'Related QA2 defect': '', 'Preconditions': 'Populated components page', 'Test steps': 'Open Component Recommendations at 1280x800',
              'Expected result': 'No document overflow', 'Actual result': 'document width 1320 px; "Evaluate COMP-003" button clipped outside candidate card (both runs)', 'Status': 'FAIL', 'Evidence': 'QA3/screenshots/*responsive_components_1280x800.png', 'Execution time': '', 'Notes': 'QA3-DEF-010'})
cases.append({'Test ID': 'QA3-AI-LIVE-01', 'Category': 'AI provider', 'Milestone': 2, 'Related QA2 defect': '', 'Preconditions': 'Paid/live provider', 'Test steps': 'Live external AI extraction',
              'Expected result': 'n/a', 'Actual result': 'Not authorised; no credential provided; mocks used instead', 'Status': 'BLOCKED', 'Evidence': '', 'Execution time': '', 'Notes': 'Mocked tests are not evidence of live-provider quality'})
os.makedirs(os.path.join(Q, 'test_cases'), exist_ok=True)
with open(os.path.join(Q, 'test_cases/QA3_Test_Cases.csv'), 'w', newline='') as f:
    w = csv.DictWriter(f, fieldnames=list(cases[0].keys())); w.writeheader(); w.writerows(cases)
from collections import Counter
W('test_cases/QA3_Test_Results.json', {'summary': dict(Counter(c['Status'] for c in cases)), 'total': len(cases), 'cases': cases})

# ---------------- Screenshot manifest ----------------
shots = J(os.path.join(Q, 'screenshots/screenshot_index.json'))
with open(os.path.join(Q, 'screenshots/screenshot_manifest.csv'), 'w', newline='') as f:
    w = csv.writer(f); w.writerow(['Screenshot ID', 'Filename', 'Page', 'Route', 'Viewport', 'Test case', 'Result', 'Description'])
    for s in shots: w.writerow([s['id'], s['file'].replace('screenshots/', ''), s['page'], s['route'], s['viewport'], s['test_case'], s['result'], s['description']])

# ---------------- Exports evidence ----------------
ex = os.path.join(Q, 'engineering/exports'); os.makedirs(ex, exist_ok=True)
for fn in os.listdir(f'{S}/export-final'):
    shutil.copy(os.path.join(f'{S}/export-final', fn), os.path.join(ex, fn))
for src, dst in [(f'{S}/live/server.log', 'live_server.log'), (f'{S}/b3/server.log', 'browser_final_server.log'), (f'{S}/browser/server.log', 'browser_main_server.log'), (f'{S}/live/mock_requests.jsonl', 'mock_provider_requests.jsonl'), (f'{S}/hfinal/run.log', 'harness_final_run.log')]:
    if os.path.exists(src):
        t = re.sub(r'\x1b\[[0-9;]*m', '', open(src, errors='replace').read())
        open(os.path.join(Q, 'logs/sanitized_test_logs', dst), 'w').write(t)
W('engineering/power_calculation_main.json', J(f'{S}/calc.json'))
print('cases', len(cases), dict(Counter(c['Status'] for c in cases)), 'shots', len(shots))
