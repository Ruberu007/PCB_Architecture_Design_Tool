//! Supplemental dependency regressions on copies of the finalized synthetic project.
use crate::infra::*;
use crate::flow::*;
use serde_json::{Value,json};
async fn marks(a:&Api)->Vec<Value>{
 let mut out=vec![];
 for path in ["verification/workspace","completeness/workspace","traceability/workspace","diagrams"] {
  let w=a.get(path).await;out.push(json!({"path":path,"fingerprint":w["fingerprint"],"ready":w["prerequisite_met"]}));
 }
 out
}
pub async fn run(out:&std::path::Path,rec:Recorder){
 let project=std::env::var("QA3_SCOPE_PROJECT").unwrap();
 let mut results=vec![];
 for name in ["unrelated","relevant_evidence","component_datasheet","selected_component","requirement","architecture"] {
  let url=format!("sqlite:///private/tmp/pcb-qa3-scope/{name}.db");let env=Env::open(&url,rec.clone()).await;let a=env.api(&project,"QA3 scoped dependency regression");let before=marks(&a).await;
  assert!(before.iter().all(|r|r["ready"]==true && r["fingerprint"].is_string()),"Finalized fixture required: {before:?}");
  if name=="unrelated" {
   env.set("ev-unrelated");let (status,body)=a.call("POST","sources/import",json!({"requirement_ids":["REQ-005"],"urls":["https://www.ti.com/qa3-unrelated-scope-probe.html"]})).await;assert!(status==202||status==200,"{body}");wait_research(&a).await;
   let imported=marks(&a).await;approve_research(&a).await;let approved=marks(&a).await;
   results.push(json!({"case":"unrelated import and approval","status":if before==imported && before==approved {"PASS"}else{"FAIL"},"before":before,"after_import":imported,"after_approval":approved}));
  } else {
   let pool=sqlx::SqlitePool::connect(&url).await.unwrap();
   let sql=match name {
    "relevant_evidence"=>"UPDATE engineering_evidence SET revision=revision+1,review_status='REJECTED' WHERE id='EVID-001'",
    "component_datasheet"=>"UPDATE component_sources SET content_hash='QA3-changed-selected-datasheet',revision=revision+1,snapshot=json_set(snapshot,'$.content_hash','QA3-changed-selected-datasheet','$.revision',json_extract(snapshot,'$.revision')+1) WHERE id=(SELECT id FROM component_sources ORDER BY rowid LIMIT 1)",
    "selected_component"=>"UPDATE component_selections SET revision=revision+1,snapshot=json_set(snapshot,'$.input.quantity',json_extract(snapshot,'$.input.quantity')+1,'$.revision',json_extract(snapshot,'$.revision')+1) WHERE id=(SELECT id FROM component_selections WHERE json_extract(snapshot,'$.input.status')='SELECTED' ORDER BY rowid LIMIT 1)",
    "requirement"=>"UPDATE engineering_requirements SET content_revision=content_revision+1,revision=revision+1,description=description||' QA3 changed requirement' WHERE id='REQ-001'",
    "architecture"=>"UPDATE system_architectures SET revision=revision+1,description=description||' QA3 changed architecture' WHERE id='SYSARCH-001'",
    _=>unreachable!()
   };
   let affected=sqlx::query(sql).execute(&pool).await.unwrap().rows_affected();pool.close().await;
   let after=marks(&a).await;let changed=before.iter().zip(&after).all(|(b,a)|b["fingerprint"]!=a["fingerprint"]||a["ready"]==false);
   results.push(json!({"case":name,"status":if affected>0&&changed {"PASS"}else{"FAIL"},"changed_rows":affected,"before":before,"after":after,"execution":"Direct persisted engineering mutation isolates fingerprint dependencies; endpoint validation is covered by repository API tests."}));
  }
 }
 std::fs::write(out.join("scoped_dependency_results.json"),serde_json::to_string_pretty(&results).unwrap()).unwrap();println!("{}",json!(results));
}
