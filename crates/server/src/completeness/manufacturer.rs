//! Extract investigation candidates only from exact, currently reviewed manufacturer
//! excerpts. Obligation/applicability still require explicit engineer classification.
use super::*;
use pcb_domain::{components as c, research as r, selection};
pub fn candidates(
    cb: Option<&selection::Baseline>,
    parameters: &[c::Parameter],
    fingerprint: &str,
) -> Vec<Dependency> {
    let Some(cb) = cb else { return vec![] };
    let mut out = vec![];
    for p in parameters.iter().filter(|p| {
        p.review_status == c::Review::Reviewed
            && p.evidence.review_status == r::EvidenceReview::Approved
            && p.source_authority == r::TrustTier::Tier1Manufacturer
    }) {
        let text = p.evidence.evidence_text.to_ascii_lowercase();
        if ![
            "required",
            "requires",
            "must",
            "recommended",
            "optional",
            "reference design",
            "external",
        ]
        .iter()
        .any(|s| text.contains(s))
        {
            continue;
        }
        let category = if ["oscillator", "crystal", "clock"]
            .iter()
            .any(|s| text.contains(s))
        {
            "CLOCK"
        } else if ["antenna", "rf match", "lna", "saw filter"]
            .iter()
            .any(|s| text.contains(s))
        {
            "RF"
        } else if [
            "transceiver",
            "phy",
            "pull-up",
            "termination",
            "level shift",
        ]
        .iter()
        .any(|s| text.contains(s))
        {
            "INTERFACE"
        } else if text.contains("reset") {
            "RESET"
        } else if ["programming", "debug", "jtag", "swd"]
            .iter()
            .any(|s| text.contains(s))
        {
            "PROGRAMMING"
        } else if ["charger", "regulator", "power sequenc", "power path"]
            .iter()
            .any(|s| text.contains(s))
        {
            "POWER"
        } else if ["protection", "esd", "surge"]
            .iter()
            .any(|s| text.contains(s))
        {
            "PROTECTION"
        } else if [
            "voltage reference",
            "input driver",
            "decoupling",
            "anti-alias",
        ]
        .iter()
        .any(|s| text.contains(s))
        {
            "ANALOG"
        } else {
            continue;
        };
        for selection in cb.selections.iter().filter(|s| {
            s.input.component_id == p.component_id
                && s.input.status == selection::SelectionStatus::Selected
                && !s.deleted
        }) {
            out.push(Dependency{id:format!("DERIVED:{}:{}",selection.id,p.evidence.id),input:DependencyInput{name:p.evidence.claim.chars().take(300).collect(),target_function_id:None,category:category.into(),selection_id:selection.id.clone(),classification:Classification::Unknown,applicability:Applicability::Unknown,condition:"Obligation, configuration and integrated implementation require engineer classification of the original excerpt".into(),implementation_status:ImplementationStatus::NotVerified,implementation_type:ImplementationType::Unknown,implementation_selection_ids:vec![],requirement_ids:p.evidence.requirement_links.iter().map(|l|l.requirement_id.clone()).collect(),block_ids:vec![],interface_ids:vec![],power_rail_ids:vec![],evidence_ids:vec![p.evidence.id.clone()],rationale:"Manufacturer excerpt contains a supporting-circuit statement. Keyword extraction is an investigation aid, not proof that external hardware is mandatory or absent".into()},revision:p.revision,fingerprint:fingerprint.into(),actor:"RULE_EXTRACTED_REQUIRES_CLASSIFICATION".into(),created_at:p.evidence.created_at.clone(),evidence_valid:true});
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out.dedup_by(|a, b| a.id == b.id);
    out
}
