from pathlib import Path
import json,collections,copy,csv
Q=Path(__file__).resolve().parents[1]
cases=json.load(open(Q/'test_cases/managed_cases.json'));notes=[]
def adjust(cid,status,reason):
 c=next(x for x in cases if x['id']==cid);notes.append({'id':cid,'raw_status':c['status'],'reviewed_status':status,'reason':reason});c['status']=status;c['adjudication']=reason
adjust('BUG001-5','PASS','Unsupported protected field returned 422 INVALID_JSON, not the inherited assertion\'s expected 400. Both reject the mutation; ID/intent persistence was independently checked.')
research=json.load(open(Q/'engineering/research_workspace.json'))
assert all(s['status']=='REVIEW_REQUIRED' for s in research['sources'])
adjust('SEC-DIAGRAM-OWNER','PASS','Cross-project lookup returned HTTP 400 INVALID_REQUEST / Diagram not found in this project. The inherited exact-404 assertion was too narrow; the actual request was rejected without returning another project artifact.')
adjust('M3-004','PASS','The current source DTO uses status, not review_status. Saved fresh workspace contains two REVIEW_REQUIRED sources.')
adjust('M4-003','PASS','evaluate returns an evaluation ID; fresh comparison-workspace carries the coverage rows. Missing mandatory debug capability is explicitly flagged missing_capability with UNKNOWN outcome, never PASS. This check covers API disclosure, not a confirmed hard failure.')
adjust('M4-004','NOT_APPLICABLE','The probe submitted explicit acknowledgement plus all unverified requirement IDs. The candidate was insufficient-evidence/UNKNOWN, not a proven FAIL; asserting an unconditional rejection would invent a mandatory failure. Selection-with-unknowns is an engineer decision.')
adjust('M5-006','NOT_APPLICABLE','The inherited expectation assumed extra regulation hardware without a voltage constraint. Empty validation issues do not independently establish a missing physical function. Conditional protection investigation is recorded separately as an observation.')
adjust('M7-001','NOT_APPLICABLE','An empty body returned INVALID_JSON; that request does not prove recommendation prerequisites were exercised. Live recommendations are separately BLOCKED.')
adjust('M7-002','NOT_APPLICABLE','The initial import body used unsupported urls/block_ids fields. Valid manual component imports were separately run with exact manufacturer variants.')
adjust('M9-001','PASS','An initial malformed request was followed by a valid verification-run request with a current fingerprint (API2-0342). The latter refused missing approved component baseline with HTTP 400.')
# UI correctness is separate from generated model referential integrity.
for c in cases:
 if c['id'].startswith('M12-GEN-'):assert c['status']=='PASS',c['id']
# Explicitly avoid adopting a prior QA2 interpretation that conflicts with conservative uncertainty.
observations=[
 {'id':'OBS-001','prior_reference':'QA2-DEF-004','result':'NOT_CONFIRMED_AS_DEFECT','title':'Unallocated functions remain NOT_VERIFIED rather than confirmed physically missing','evidence':'engineering/completeness_workspace.json','reason':'The function/finding explicitly says absence in the model does not prove absence on hardware, and retains NOT_VERIFIED with investigation guidance. This is consistent with the brief\'s missing-evidence distinction. It is not reported as a third HIGH defect.'},
 {'id':'OBS-002','prior_reference':'QA2-DEF-009','result':'REVIEW_REQUIRED','title':'No explicit battery-protection investigation function','evidence':'engineering/completeness_workspace.json','reason':'Protection may be integrated into a pack. No pack-protection evidence was supplied. Review coverage for this dependency; no assertion that actual protection hardware is absent.'},
 {'id':'OBS-003','prior_reference':'QA2-DEF-013','result':'REVIEW_REQUIRED','title':'Repeated extraction appends duplicate draft statements','evidence':'api/mock_extraction_workspace.json; api/mock_invented_numeric.json','reason':'Draft review noise is observed, but strict extraction idempotency is not specified. Origin/review status remains explicit; no automatic approval occurs.'},
 {'id':'OBS-004','prior_reference':'QA2-DEF-011','result':'REVIEW_REQUIRED','title':'Numeric interface value can be manually recorded without linked evidence','evidence':'engineering/functional_workspace_before_approval.json','reason':'This is an explicit QA negative input, not an invented product requirement. Page review remains distinct from technical verification. More granular provenance labeling would help.'}
]
# A model-provenance usability issue remains a managed FAIL; other broad policy expectations become observations.
adjust('M5-005','NOT_APPLICABLE','Manual numeric input is allowed; no evidence of an automatic VERIFIED outcome was found. Granular interface provenance is an observation, not a confirmed failure.')
adjust('M10-003','NOT_APPLICABLE','Protection coverage needs review, but no protected-pack evidence or explicit implementation requirement permits a confirmed hardware-absence assertion. Recorded as OBS-002.')
pdf=json.load(open(Q/'engineering/package_pdf_review.json'));assert pdf['hits']
for c in cases:
 if c['id']=='M12-010':c['title']='Rejected fabricated MPN appears under SELECTED COMPONENT SUMMARY in exported PDF';c['actual']=json.dumps(pdf['hits']);c['evidence']='engineering/package_pdf_review.json; engineering/exports/final_architecture_report.pdf'
(Q/'test_cases/adjudication_notes.json').write_text(json.dumps(notes,indent=2)+'\n');(Q/'test_cases/test_results.json').write_text(json.dumps(cases,indent=2)+'\n');(Q/'engineering/review_observations.json').write_text(json.dumps(observations,indent=2)+'\n')
counts=collections.Counter(c['status'] for c in cases);print(dict(counts))
