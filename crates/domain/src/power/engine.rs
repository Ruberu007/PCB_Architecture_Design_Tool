use super::*;
use std::collections::HashMap;
fn active(r: &Record) -> bool {
    r.status == Review::Approved
}
fn issue(
    issues: &mut Vec<Issue>,
    category: &str,
    severity: &str,
    id: &str,
    message: impl Into<String>,
) {
    let description = message.into();
    let key = format!("{category}:{id}:{description}");
    if issues.iter().any(|i| i.id == key) {
        return;
    }
    issues.push(Issue {
        id: key,
        category: category.into(),
        severity: severity.into(),
        description,
        related_ids: vec![id.into()],
        requirement_ids: vec![],
        evidence_ids: vec![],
        origin: "RULE_DETECTED".into(),
        status: IssueStatus::Open,
        rationale: String::new(),
    });
}
pub fn graph_issues(records: &[Record]) -> Vec<Issue> {
    let mut issues = vec![];
    for kind in ["SOURCE", "RAIL", "LOAD"] {
        if !records.iter().any(|r| active(r) && r.entity.kind() == kind) {
            issue(
                &mut issues,
                "INVALID_MISSING_TOPOLOGY",
                "CRITICAL",
                kind,
                format!("No approved {kind} records"),
            );
        }
    }
    let mut pairs = HashSet::new();
    let mut edges = vec![];
    let mut sequences = vec![];
    for r in records
        .iter()
        .filter(|r| !matches!(r.status, Review::Rejected | Review::Superseded))
    {
        if r.status != Review::Approved {
            issue(
                &mut issues,
                "REVIEW",
                "HIGH",
                &r.id,
                "Record is not approved and cannot contribute to an authoritative calculated estimate",
            );
        }
        for (kind, id) in r.entity.references() {
            let valid = records.iter().any(|other| {
                other.id == id
                    && !matches!(other.status, Review::Rejected | Review::Superseded)
                    && match kind {
                        "input" => matches!(other.entity, Entity::Source(_) | Entity::Rail(_)),
                        "rail" => matches!(other.entity, Entity::Rail(_)),
                        "load" => matches!(other.entity, Entity::Load(_)),
                        "mode" => matches!(other.entity, Entity::Mode(_)),
                        "stage" => matches!(other.entity, Entity::Stage(_)),
                        "source" => matches!(other.entity, Entity::Source(_)),
                        "path" => matches!(other.entity, Entity::Path(_)),
                        "battery" => matches!(other.entity, Entity::Battery(_)),
                        _ => false,
                    }
            });
            if !valid {
                issue(
                    &mut issues,
                    "INVALID_REFERENCE",
                    "CRITICAL",
                    &r.id,
                    format!("Missing or invalid {kind} reference {id}"),
                );
            }
        }
        match &r.entity {
            Entity::Stage(v) => {
                if !pairs.insert(("stage", v.input_node_id.clone(), v.output_rail_id.clone())) {
                    issue(
                        &mut issues,
                        "INVALID_DUPLICATE",
                        "CRITICAL",
                        &r.id,
                        "Duplicate conversion edge",
                    );
                }
                edges.push((v.input_node_id.clone(), v.output_rail_id.clone()));
            }
            Entity::Profile(v) => {
                if !pairs.insert(("profile", v.load_id.clone(), v.mode_id.clone())) {
                    issue(
                        &mut issues,
                        "INVALID_DUPLICATE",
                        "CRITICAL",
                        &r.id,
                        "Duplicate load/mode profile",
                    );
                }
            }
            Entity::Scenario(v) => {
                let ids = v
                    .assignments
                    .iter()
                    .map(|a| &a.load_id)
                    .collect::<HashSet<_>>();
                if ids.len() != v.assignments.len() {
                    issue(
                        &mut issues,
                        "INVALID_ASSIGNMENT",
                        "CRITICAL",
                        &r.id,
                        "Scenario assigns a load more than once",
                    );
                }
                let mut groups = HashSet::new();
                let mut sources = HashSet::new();
                for path in &v.active_path_ids {
                    if let Some(Record {
                        entity: Entity::Path(p),
                        ..
                    }) = records.iter().find(|r| r.id == *path)
                        && (!groups.insert(&p.selection_group) || !sources.insert(&p.source_id))
                    {
                        issue(
                            &mut issues,
                            "INVALID_SOURCE_SELECTION",
                            "CRITICAL",
                            &r.id,
                            "Choose exactly one source path per selection group, with no duplicated source",
                        );
                    }
                }
                if v.active_stage_ids.iter().collect::<HashSet<_>>().len()
                    != v.active_stage_ids.len()
                    || v.active_path_ids.iter().collect::<HashSet<_>>().len()
                        != v.active_path_ids.len()
                {
                    issue(
                        &mut issues,
                        "INVALID_DUPLICATE",
                        "CRITICAL",
                        &r.id,
                        "Duplicate scenario stages or source paths",
                    );
                }
                if v.peak_policy == PeakPolicy::ExplicitGroups {
                    let assigned = v
                        .assignments
                        .iter()
                        .map(|a| a.load_id.as_str())
                        .collect::<HashSet<_>>();
                    let covered = v
                        .peak_groups
                        .iter()
                        .flatten()
                        .map(String::as_str)
                        .collect::<HashSet<_>>();
                    if assigned != covered
                        || v.peak_groups.iter().any(|g| {
                            g.is_empty() || g.iter().collect::<HashSet<_>>().len() != g.len()
                        })
                    {
                        issue(
                            &mut issues,
                            "INVALID_PEAK_GROUPS",
                            "CRITICAL",
                            &r.id,
                            "Explicit peak groups must cover exactly the assigned loads, without duplicate entries inside an event",
                        );
                    }
                }
            }
            Entity::Sequence(v) => {
                sequences.push((v.predecessor_rail_id.clone(), v.successor_rail_id.clone()));
                if v.delay.value.is_none() {
                    issue(
                        &mut issues,
                        "SEQUENCING",
                        "MEDIUM",
                        &r.id,
                        "Sequencing delay unknown; ordering is not a transient simulation",
                    );
                }
            }
            Entity::Path(v) => {
                if v.power_path_block_id.is_none()
                    || v.transition_time.value.is_none()
                    || v.hold_up_time.value.is_none()
                {
                    issue(
                        &mut issues,
                        "SOURCE_SELECTION",
                        "HIGH",
                        &r.id,
                        "Power-path function, transition/hold-up behavior or timing is unverified; no ideal diode behavior is assumed",
                    );
                }
            }
            Entity::Charging(v)
                if (v.charge_current.value.is_none()
                    || v.charge_voltage.value.is_none()
                    || v.termination_requirement.trim().is_empty()
                    || v.temperature_monitoring.trim().is_empty()) =>
            {
                issue(
                    &mut issues,
                    "CHARGING",
                    "HIGH",
                    &r.id,
                    "Charging current/voltage/termination or temperature monitoring unknown. Chemistry-specific safety and charging algorithm are not verified",
                );
            }
            _ => {}
        }
    }
    if !acyclic(&edges) {
        issue(
            &mut issues,
            "INVALID_CYCLE",
            "CRITICAL",
            "graph",
            "Circular power-conversion paths are not supported",
        );
    }
    if !acyclic(&sequences) {
        issue(
            &mut issues,
            "INVALID_SEQUENCE_CYCLE",
            "CRITICAL",
            "sequence",
            "Circular sequencing requirements",
        );
    }
    issues
}
struct Solver<'a> {
    records: &'a [Record],
    scenario: &'a Scenario,
    metric: usize,
    group: Option<&'a HashSet<String>>,
    cache: HashMap<String, Option<f64>>,
    visiting: HashSet<String>,
}
impl<'a> Solver<'a> {
    fn record(&self, id: &str) -> Option<&'a Record> {
        self.records.iter().find(|r| r.id == id && active(r))
    }
    fn voltage(&self, id: &str) -> Option<f64> {
        match &self.record(id)?.entity {
            Entity::Source(v) => v.voltage.nominal.si(Dimension::Voltage),
            Entity::Rail(v) => v.voltage.nominal.si(Dimension::Voltage),
            _ => None,
        }
    }
    fn source_selected(&self, id: &str) -> bool {
        self.scenario.active_path_ids.iter().any(
            |p| matches!(self.record(p).map(|r|&r.entity),Some(Entity::Path(v))if v.source_id==id),
        )
    }
    fn profile(&self, load: &str) -> Option<&'a Profile> {
        let assignment = self
            .scenario
            .assignments
            .iter()
            .find(|a| a.load_id == load)?;
        if !matches!(self.record(&assignment.mode_id)?.entity, Entity::Mode(_)) {
            return None;
        }
        self.records
            .iter()
            .filter(|r| active(r))
            .find_map(|r| match &r.entity {
                Entity::Profile(p) if p.load_id == load && p.mode_id == assignment.mode_id => {
                    Some(p)
                }
                _ => None,
            })
    }
    fn load_current(&self, id: &str) -> Option<f64> {
        let p = self.profile(id)?;
        match self.metric {
            0 => p.typical.si(Dimension::Current),
            1 => p.maximum.si(Dimension::Current),
            _ => {
                if self.scenario.peak_policy == PeakPolicy::Unknown {
                    return None;
                }
                if self.group.is_none_or(|group| group.contains(id)) {
                    let peak = p.peak.si(Dimension::Current);
                    let startup=self.scenario.assignments.iter().find(|a|a.load_id==id).and_then(|a|self.record(&a.mode_id)).is_some_and(|r|matches!(&r.entity,Entity::Mode(m)if m.mode_type==ModeType::Startup));
                    if startup {
                        peak.zip(p.inrush.si(Dimension::Current))
                            .map(|(p, i)| p.max(i))
                    } else {
                        peak
                    }
                } else {
                    p.maximum.si(Dimension::Current)
                }
            }
        }
    }
    fn stage_power(&mut self, id: &str, stage: &Stage) -> Option<f64> {
        let vi = self.voltage(&stage.input_node_id)?;
        if matches!(self.record(&stage.input_node_id)?.entity, Entity::Source(_))
            && !self.source_selected(&stage.input_node_id)
        {
            return None;
        }
        if !self.scenario.active_stage_ids.iter().any(|s| s == id) {
            return power(vi, stage.shutdown_current.si(Dimension::Current)?);
        }
        let output = self.rail_power(&stage.output_rail_id)?;
        let mut stage = stage.clone();
        if let Some(q) = self
            .scenario
            .stage_quiescent_overrides
            .iter()
            .find(|q| q.stage_id == id)
        {
            stage.quiescent_current = q.current.clone();
        }
        stage_input(
            &stage,
            Some(output),
            Some(vi),
            self.voltage(&stage.output_rail_id),
        )
    }
    fn rail_power(&mut self, id: &str) -> Option<f64> {
        if let Some(v) = self.cache.get(id) {
            return *v;
        }
        if !self.visiting.insert(id.into()) {
            return None;
        }
        let value = self.rail_inner(id);
        self.visiting.remove(id);
        self.cache.insert(id.into(), value);
        value
    }
    fn supplied(&self, id: &str, visited: &mut HashSet<String>) -> bool {
        if !visited.insert(id.into()) {
            return false;
        }
        match self.record(id).map(|r| &r.entity) {
            Some(Entity::Source(_)) => self.source_selected(id),
            Some(Entity::Rail(_)) => {
                let feeders = self
                    .records
                    .iter()
                    .filter(|r| active(r) && self.scenario.active_stage_ids.contains(&r.id))
                    .filter_map(|r| match &r.entity {
                        Entity::Stage(s) if s.output_rail_id == id => Some(s),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                feeders.len() == 1 && self.supplied(&feeders[0].input_node_id, visited)
            }
            _ => false,
        }
    }
    fn rail_inner(&mut self, id: &str) -> Option<f64> {
        let voltage = self.voltage(id)?;
        let loads = self
            .records
            .iter()
            .filter(|r| active(r))
            .filter_map(|r| match &r.entity {
                Entity::Load(v) if v.rail_id == id => Some(r.id.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let direct = sum(loads
            .iter()
            .map(|load| power(voltage, self.load_current(load)?)))?;
        let children = self
            .records
            .iter()
            .filter(|r| active(r))
            .filter_map(|r| match &r.entity {
                Entity::Stage(v) if v.input_node_id == id => Some((r.id.as_str(), v)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let downstream = sum(children.iter().map(|(id, s)| self.stage_power(id, s)))?;
        let total = direct + downstream;
        let feeders = self
            .records
            .iter()
            .filter(|r| active(r) && self.scenario.active_stage_ids.contains(&r.id))
            .filter(|r| matches!(&r.entity,Entity::Stage(s)if s.output_rail_id==id))
            .count();
        if feeders != 1 && total > 0. {
            return None;
        }
        if feeders > 1 {
            return None;
        }
        if total > 0. && !self.supplied(id, &mut HashSet::new()) {
            return None;
        }
        Some(total)
    }
    fn source_power(&mut self, id: &str) -> Option<f64> {
        if !self.source_selected(id) {
            return Some(0.);
        }
        let stages = self
            .records
            .iter()
            .filter(|r| active(r))
            .filter_map(|r| match &r.entity {
                Entity::Stage(s) if s.input_node_id == id => Some((r.id.as_str(), s)),
                _ => None,
            })
            .collect::<Vec<_>>();
        sum(stages.iter().map(|(id, s)| self.stage_power(id, s)))
    }
}
fn metric(
    values: &[Vec<NodeBudget>],
    id: &str,
    get: fn(&NodeBudget) -> Option<f64>,
) -> Option<f64> {
    let items = values
        .iter()
        .map(|v| v.iter().find(|r| r.id == id).and_then(get))
        .collect::<Option<Vec<_>>>()?;
    items.into_iter().reduce(f64::max)
}
// Explicit trace fields mirror the persisted audit record.
#[allow(clippy::too_many_arguments)]
fn trace(
    out: &mut Vec<Trace>,
    scenario: Option<&str>,
    id: &str,
    kind: &str,
    formula: &str,
    inputs: Vec<(&str, Option<f64>)>,
    result: Option<f64>,
    unit: &str,
) {
    out.push(Trace{id:format!("CALC-{:04}",out.len()+1),scenario_id:scenario.map(str::to_owned),entity_id:id.into(),calculation_type:kind.into(),formula:formula.into(),inputs:inputs.into_iter().map(|(k,v)|(k.into(),v)).collect(),result,unit:unit.into(),status:if result.is_some(){Check::PassWithAssumptions}else{Check::NotVerified},assumptions:vec!["Preliminary declared-input estimate, not a measured or guaranteed result; all cited entity revisions are frozen in the calculation inputs".into()],warnings:if result.is_some(){vec![]}else{vec!["Required input, unit-compatible path or characterized efficiency range is unknown".into()]}});
}
fn one_run(
    records: &[Record],
    scenario: &Scenario,
    metric: usize,
    group: Option<&HashSet<String>>,
    warning: f64,
) -> (Vec<NodeBudget>, Vec<NodeBudget>, Vec<NodeBudget>) {
    let mut solver = Solver {
        records,
        scenario,
        metric,
        group,
        cache: HashMap::new(),
        visiting: HashSet::new(),
    };
    let mut sources = vec![];
    let mut rails = vec![];
    let mut stages = vec![];
    for r in records.iter().filter(|r| active(r)) {
        let (p, v, loss, limit) = match &r.entity {
            Entity::Source(s) => (
                solver.source_power(&r.id),
                s.voltage.nominal.si(Dimension::Voltage),
                Some(0.),
                if metric == 2 {
                    s.peak_limit.si(Dimension::Current)
                } else {
                    s.current_limit.si(Dimension::Current)
                },
            ),
            Entity::Rail(rail) => (
                solver.rail_power(&r.id),
                rail.voltage.nominal.si(Dimension::Voltage),
                Some(0.),
                if metric == 2 {
                    rail.peak_limit.si(Dimension::Current)
                } else {
                    rail.current_limit.si(Dimension::Current)
                },
            ),
            Entity::Stage(stage) => {
                let output = if scenario.active_stage_ids.contains(&r.id) {
                    solver.rail_power(&stage.output_rail_id)
                } else {
                    Some(0.)
                };
                let input = solver.stage_power(&r.id, stage);
                (
                    output,
                    solver.voltage(&stage.output_rail_id),
                    input.zip(output).map(|(a, b)| a - b),
                    if metric == 2 {
                        stage.peak_limit.si(Dimension::Current)
                    } else {
                        stage.output_current_limit.si(Dimension::Current)
                    },
                )
            }
            _ => continue,
        };
        let i = p.zip(v).and_then(|(p, v)| current(p, v));
        let (m, percent, status) = margin(limit, i, warning);
        let d = Demand {
            typical: p,
            maximum: None,
            peak: None,
        };
        let node = NodeBudget {
            id: r.id.clone(),
            power: d,
            current: Demand {
                typical: i,
                ..Default::default()
            },
            loss: Demand {
                typical: loss,
                ..Default::default()
            },
            margin_w: None,
            power_margin_percent: None,
            power_margin_status: Check::NotVerified,
            margin_a: m,
            margin_percent: percent,
            margin_status: status,
        };
        match r.entity {
            Entity::Source(_) => sources.push(node),
            Entity::Rail(_) => rails.push(node),
            _ => stages.push(node),
        }
    }
    (sources, rails, stages)
}
fn combine(
    typ: &[NodeBudget],
    max: &[NodeBudget],
    peaks: &[Vec<NodeBudget>],
    warning: f64,
    records: &[Record],
) -> Vec<NodeBudget> {
    typ.iter()
        .map(|t| {
            let m = max.iter().find(|m| m.id == t.id);
            let p = metric(peaks, &t.id, |n| n.power.typical);
            let i = metric(peaks, &t.id, |n| n.current.typical);
            let loss = metric(peaks, &t.id, |n| n.loss.typical);
            let limit = records
                .iter()
                .find(|r| r.id == t.id)
                .and_then(|r| match &r.entity {
                    Entity::Source(v) => v.current_limit.si(Dimension::Current),
                    Entity::Rail(v) => v.current_limit.si(Dimension::Current),
                    Entity::Stage(v) => v.output_current_limit.si(Dimension::Current),
                    _ => None,
                });
            let (ma, mp, status) = margin(limit, m.and_then(|m| m.current.typical), warning);
            let available_power =
                records
                    .iter()
                    .find(|r| r.id == t.id)
                    .and_then(|r| match &r.entity {
                        Entity::Source(s) => s.power_limit.si(Dimension::Power),
                        Entity::Stage(s) => s.output_power_limit.si(Dimension::Power),
                        Entity::Rail(s) => s
                            .current_limit
                            .si(Dimension::Current)
                            .zip(s.voltage.nominal.si(Dimension::Voltage))
                            .and_then(|(i, v)| power(v, i)),
                        _ => None,
                    });
            let (mw, pwp, pws) = margin(available_power, m.and_then(|n| n.power.typical), warning);
            NodeBudget {
                id: t.id.clone(),
                power: Demand {
                    typical: t.power.typical,
                    maximum: m.and_then(|m| m.power.typical),
                    peak: p,
                },
                current: Demand {
                    typical: t.current.typical,
                    maximum: m.and_then(|m| m.current.typical),
                    peak: i,
                },
                loss: Demand {
                    typical: t.loss.typical,
                    maximum: m.and_then(|m| m.loss.typical),
                    peak: loss,
                },
                margin_w: mw,
                power_margin_percent: pwp,
                power_margin_status: pws,
                margin_a: ma,
                margin_percent: mp,
                margin_status: status,
            }
        })
        .collect()
}
pub struct PowerBudgetService;
impl PowerBudgetService {
    pub fn calculate(architecture_id: &str, records: &[Record], warning: f64) -> Calculation {
        let mut issues = graph_issues(records);
        let mut traces = vec![];
        let mut results = vec![];
        let scenarios = records
            .iter()
            .filter(|r| active(r))
            .filter_map(|r| match &r.entity {
                Entity::Scenario(s) => Some((r.id.as_str(), s)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let fatal = issues.iter().any(|i| i.category.starts_with("INVALID_"));
        for (id, s) in &scenarios {
            if fatal {
                continue;
            }
            let typ = one_run(records, s, 0, None, warning);
            let max = one_run(records, s, 1, None, warning);
            let groups = if s.peak_policy == PeakPolicy::ExplicitGroups {
                s.peak_groups
                    .iter()
                    .map(|g| g.iter().cloned().collect::<HashSet<_>>())
                    .collect::<Vec<_>>()
            } else {
                vec![s.assignments.iter().map(|a| a.load_id.clone()).collect()]
            };
            let peak = groups
                .iter()
                .map(|g| one_run(records, s, 2, Some(g), warning))
                .collect::<Vec<_>>();
            let sources = combine(
                &typ.0,
                &max.0,
                &peak.iter().map(|p| p.0.clone()).collect::<Vec<_>>(),
                warning,
                records,
            );
            let rails = combine(
                &typ.1,
                &max.1,
                &peak.iter().map(|p| p.1.clone()).collect::<Vec<_>>(),
                warning,
                records,
            );
            let stages = combine(
                &typ.2,
                &max.2,
                &peak.iter().map(|p| p.2.clone()).collect::<Vec<_>>(),
                warning,
                records,
            );
            let total = Demand {
                typical: if rails.iter().all(|n| n.power.typical.is_some()) {
                    sum(sources.iter().map(|n| n.power.typical))
                } else {
                    None
                },
                maximum: if rails.iter().all(|n| n.power.maximum.is_some()) {
                    sum(sources.iter().map(|n| n.power.maximum))
                } else {
                    None
                },
                peak: peak
                    .iter()
                    .map(|p| {
                        if p.1.iter().all(|n| n.power.typical.is_some()) {
                            sum(p.0.iter().map(|n| n.power.typical))
                        } else {
                            None
                        }
                    })
                    .collect::<Option<Vec<_>>>()
                    .and_then(|v| v.into_iter().reduce(f64::max)),
            };
            let losses = Demand {
                typical: sum(stages.iter().map(|n| n.loss.typical)),
                maximum: sum(stages.iter().map(|n| n.loss.maximum)),
                peak: peak
                    .iter()
                    .map(|p| sum(p.2.iter().map(|n| n.loss.typical)))
                    .collect::<Option<Vec<_>>>()
                    .and_then(|v| v.into_iter().reduce(f64::max)),
            };
            for n in sources.iter().chain(&rails).chain(&stages) {
                trace(
                    &mut traces,
                    Some(id),
                    &n.id,
                    "NODE_POWER",
                    "P_rail = sum(Vrail * Iload) + sum(Pchild_input); Psource = sum(root-stage input power)",
                    vec![
                        ("power_typical_w", n.power.typical),
                        ("current_typical_a", n.current.typical),
                    ],
                    n.power.typical,
                    "W",
                );
                trace(
                    &mut traces,
                    Some(id),
                    &n.id,
                    "CURRENT_MARGIN",
                    "Iavailable - Imaximum; percent = margin/Iavailable*100",
                    vec![
                        ("required_a", n.current.maximum),
                        ("margin_percent", n.margin_percent),
                    ],
                    n.margin_a,
                    "A",
                );
                if n.margin_status == Check::Fail {
                    issue(
                        &mut issues,
                        "FAIL_CURRENT",
                        "CRITICAL",
                        &n.id,
                        "Declared maximum current exceeds available current",
                    );
                }
                if n.power.typical.is_none() || n.power.maximum.is_none() || n.power.peak.is_none()
                {
                    issue(
                        &mut issues,
                        "MISSING_INFORMATION",
                        "HIGH",
                        &n.id,
                        "Power/current cannot be fully assessed: inspect scenario assignments, voltage, profiles, efficiency, operating/shutdown quiescent current and selected paths",
                    );
                }
            }
            for n in &stages {
                let stage = records
                    .iter()
                    .find_map(|r| {
                        if r.id == n.id {
                            if let Entity::Stage(s) = &r.entity {
                                Some(s)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .expect("stage");
                trace(
                    &mut traces,
                    Some(id),
                    &n.id,
                    "CONVERSION_LOSS",
                    if stage.conversion_type == ConversionType::Ldo {
                        "P_loss=(Vin-Vout)*Iout + Vin*Iq; only when Vin >= Vout + declared dropout"
                    } else {
                        "P_input=P_output/eta + Vin*Iq; P_loss=P_input-P_output"
                    },
                    vec![("output_w", n.power.typical)],
                    n.loss.typical,
                    "W",
                );
                if !stage.transient_characterized
                    || stage.pulse_duration.value.is_none()
                    || stage.peak_limit.value.is_none()
                {
                    issue(
                        &mut issues,
                        "PEAK_TRANSIENT",
                        "HIGH",
                        &n.id,
                        "Converter transient response, pulse current capability or pulse duration NOT_VERIFIED; acceptable average current is insufficient",
                    );
                }
                if n.power
                    .maximum
                    .zip(stage.output_power_limit.si(Dimension::Power))
                    .is_some_and(|(p, l)| p > l)
                {
                    issue(
                        &mut issues,
                        "FAIL_POWER",
                        "CRITICAL",
                        &n.id,
                        "Converter output power exceeds declared limit",
                    );
                }
            }
            for source in &sources {
                if let Some(Record {
                    entity: Entity::Source(s),
                    ..
                }) = records.iter().find(|r| r.id == source.id)
                {
                    let (_, _, check) = margin(
                        s.peak_limit.si(Dimension::Current),
                        source.current.peak,
                        warning,
                    );
                    if check == Check::Fail {
                        issue(
                            &mut issues,
                            "FAIL_PEAK_CURRENT",
                            "CRITICAL",
                            &source.id,
                            "Source peak-current limit exceeded",
                        );
                    }
                    if s.pulse_duration.value.is_none() || check == Check::NotVerified {
                        issue(
                            &mut issues,
                            "PEAK_TRANSIENT",
                            "HIGH",
                            &source.id,
                            "Source pulse-current/duration capability remains NOT_VERIFIED",
                        );
                    }
                    if source
                        .power
                        .maximum
                        .zip(s.power_limit.si(Dimension::Power))
                        .is_some_and(|(p, l)| p > l)
                    {
                        issue(
                            &mut issues,
                            "FAIL_POWER",
                            "CRITICAL",
                            &source.id,
                            "Source power limit exceeded",
                        );
                    }
                }
            }
            for rail in &rails {
                if let Some(Record {
                    entity: Entity::Rail(r),
                    ..
                }) = records.iter().find(|r| r.id == rail.id)
                    && margin(
                        r.peak_limit.si(Dimension::Current),
                        rail.current.peak,
                        warning,
                    )
                    .2 == Check::Fail
                {
                    issue(
                        &mut issues,
                        "FAIL_PEAK_CURRENT",
                        "CRITICAL",
                        &rail.id,
                        "Rail peak-current limit exceeded",
                    );
                }
            }
            for load in records.iter().filter(|r| active(r)) {
                if let Entity::Load(l) = &load.entity {
                    let check = records
                        .iter()
                        .find_map(|r| match &r.entity {
                            Entity::Rail(rail) if r.id == l.rail_id => {
                                Some(voltage_check(&rail.voltage, &l.voltage))
                            }
                            _ => None,
                        })
                        .unwrap_or(Check::NotVerified);
                    if check != Check::PassWithAssumptions {
                        issue(
                            &mut issues,
                            if check == Check::Fail {
                                "FAIL_VOLTAGE"
                            } else {
                                "VOLTAGE"
                            },
                            "HIGH",
                            &load.id,
                            "Declared rail/load voltage ranges fail containment or are unknown; this is a preliminary range check only",
                        );
                    }
                    trace(
                        &mut traces,
                        Some(id),
                        &load.id,
                        "LOAD_POWER",
                        "P = Vrail * Iprofile (SI volts and amps)",
                        vec![(
                            "rail_v",
                            records.iter().find_map(|r| match &r.entity {
                                Entity::Rail(v) if r.id == l.rail_id => {
                                    v.voltage.nominal.si(Dimension::Voltage)
                                }
                                _ => None,
                            }),
                        )],
                        {
                            let solver = Solver {
                                records,
                                scenario: s,
                                metric: 0,
                                group: None,
                                cache: HashMap::new(),
                                visiting: HashSet::new(),
                            };
                            solver
                                .voltage(&l.rail_id)
                                .zip(solver.load_current(&load.id))
                                .and_then(|(v, i)| power(v, i))
                        },
                        "W",
                    );
                }
            }
            let count = sources.iter().chain(&rails).chain(&stages).count() * 3;
            let known = sources
                .iter()
                .chain(&rails)
                .chain(&stages)
                .map(|n| {
                    [n.power.typical, n.power.maximum, n.power.peak]
                        .iter()
                        .filter(|v| v.is_some())
                        .count()
                })
                .sum::<usize>();
            results.push(ScenarioBudget {
                id: (*id).into(),
                name: s.name.clone(),
                duty_percent: s.duty_percent,
                sources,
                rails,
                stages,
                total_source_power: total,
                total_conversion_loss: losses,
                completeness_percent: if count > 0 {
                    known as f64 / count as f64 * 100.
                } else {
                    0.
                },
            });
        }
        let duty = duty_valid(&scenarios.iter().map(|(_, s)| *s).collect::<Vec<_>>());
        if !duty {
            issue(
                &mut issues,
                "DUTY_CYCLE",
                "CRITICAL",
                "scenarios",
                "Approved scenario duties must total 100% within 1e-6; no duty renormalization is performed",
            );
        }
        let average = if duty && !fatal {
            sum(results.iter().filter(|s| s.duty_percent > 0.).map(|s| {
                s.total_source_power
                    .typical
                    .map(|p| p * s.duty_percent / 100.)
            }))
        } else {
            None
        };
        let peak = if results.is_empty() {
            None
        } else {
            results
                .iter()
                .map(|s| s.total_source_power.peak)
                .collect::<Option<Vec<_>>>()
                .and_then(|v| v.into_iter().reduce(f64::max))
        };
        trace(
            &mut traces,
            None,
            architecture_id,
            "AVERAGE_POWER",
            "Pavg = sum(Pscenario_source * duty_percent/100); losses included once",
            results
                .iter()
                .map(|s| (s.id.as_str(), s.total_source_power.typical))
                .collect(),
            average,
            "W",
        );
        let mut runtimes = vec![];
        for r in records.iter().filter(|r| active(r)) {
            if let Entity::Battery(b) = &r.entity {
                let cap = b.rated_capacity.si(b.rated_capacity.unit.dimension());
                let v = b.voltage.nominal.si(Dimension::Voltage);
                let energy = b.energy.si(Dimension::Energy).or_else(|| {
                    if b.rated_capacity.unit.dimension() == Dimension::Energy {
                        cap
                    } else {
                        cap.zip(v).map(|(a, v)| a * v).filter(|v| v.is_finite())
                    }
                });
                let fraction = b.usable_fraction.si(Dimension::Fraction);
                let usable = energy
                    .zip(fraction)
                    .map(|(e, f)| e * f)
                    .filter(|v| v.is_finite());
                let power = if duty && !fatal && average.is_some() {
                    sum(results.iter().filter(|s| s.duty_percent > 0.).map(|s| {
                        s.sources
                            .iter()
                            .find(|n| n.id == b.source_id)
                            .and_then(|n| n.power.typical)
                            .map(|p| p * s.duty_percent / 100.)
                    }))
                } else {
                    None
                };
                let runtime = usable
                    .zip(power)
                    .and_then(|(e, p)| (p > 0.).then_some(e / p))
                    .filter(|v| v.is_finite());
                let target = b.target_runtime.si(Dimension::Time);
                let margin_h = runtime.zip(target).map(|(h, t)| h - t);
                let required = power
                    .zip(target)
                    .zip(fraction)
                    .and_then(|((p, t), f)| (f > 0.).then_some(p * t / f))
                    .filter(|v| v.is_finite());
                let required_ah = required
                    .zip(v)
                    .and_then(|(e, v)| (v > 0.).then_some(e / v))
                    .filter(|v| v.is_finite());
                let peak = results
                    .iter()
                    .map(|s| {
                        s.sources
                            .iter()
                            .find(|n| n.id == b.source_id)
                            .and_then(|n| n.current.peak)
                    })
                    .collect::<Option<Vec<_>>>()
                    .and_then(|v| v.into_iter().reduce(f64::max));
                let discharge = margin(b.peak_limit.si(Dimension::Current), peak, warning).2;
                let status = if margin_h.is_some_and(|m| m < 0.) {
                    Check::Fail
                } else if runtime.is_some() && target.is_some() {
                    Check::PassWithAssumptions
                } else {
                    Check::NotVerified
                };
                if status == Check::Fail {
                    issue(
                        &mut issues,
                        "FAIL_BATTERY_RUNTIME",
                        "HIGH",
                        &r.id,
                        "Estimated battery runtime is below the declared target",
                    );
                }
                if discharge == Check::Fail {
                    issue(
                        &mut issues,
                        "FAIL_BATTERY_PEAK",
                        "CRITICAL",
                        &r.id,
                        "Battery declared peak discharge limit is exceeded",
                    );
                }
                if runtime.is_none()
                    || b.pulse_duration.value.is_none()
                    || b.temperature_constraints.trim().is_empty()
                    || discharge == Check::NotVerified
                {
                    issue(
                        &mut issues,
                        "BATTERY",
                        "HIGH",
                        &r.id,
                        "Battery runtime or pulse/temperature capability NOT_VERIFIED. Nominal energy is not guaranteed usable capacity",
                    );
                }
                trace(
                    &mut traces,
                    None,
                    &r.id,
                    "BATTERY_RUNTIME",
                    "E_nominal ~= Vnom*Capacity_Ah (or declared Wh); Eusable=E*f; hours=Eusable/Pbattery_avg; conversion losses already included",
                    vec![
                        ("nominal_energy_wh", energy),
                        ("usable_fraction", fraction),
                        ("usable_energy_wh", usable),
                        ("average_battery_power_w", power),
                        ("target_h", target),
                    ],
                    runtime,
                    "h",
                );
                trace(
                    &mut traces,
                    None,
                    &r.id,
                    "CAPACITY_SIZING",
                    "Required nominal energy=Pavg*target_h/usable_fraction; required_Ah=energy/Vnom",
                    vec![("required_energy_wh", required), ("voltage_v", v)],
                    required_ah,
                    "Ah",
                );
                runtimes.push(Runtime{battery_id:r.id.clone(),energy_wh:energy,usable_energy_wh:usable,average_source_power_w:power,runtime_h:runtime,target_h:target,margin_h,required_energy_wh:required,required_capacity_ah:required_ah,status,peak_discharge_a:peak,discharge_status:discharge,assumptions:vec!["Nominal-energy estimate, not a discharge-curve integration; temperature, age, cutoff, rate, load scheduling and transition behavior require independent validation".into()]});
            }
        }
        for r in records.iter().filter(|r| active(r)) {
            if let Entity::Rail(_) = r.entity
                && !records.iter().any(|s| {
                    active(s) && matches!(&s.entity,Entity::Stage(v)if v.output_rail_id==r.id)
                })
            {
                issue(
                    &mut issues,
                    "DISCONNECTED_RAIL",
                    "CRITICAL",
                    &r.id,
                    "Rail has no conversion/source path",
                );
            }
        }
        // Range and pulse checks are separate from nominal energy arithmetic.
        for r in records.iter().filter(|r| active(r)) {
            let pulse = match &r.entity {
                Entity::Source(v) => Some(&v.pulse_duration),
                Entity::Stage(v) => Some(&v.pulse_duration),
                Entity::Battery(v) => Some(&v.pulse_duration),
                _ => None,
            };
            if let Some(q) = pulse {
                let root = match &r.entity {
                    Entity::Battery(b) => b.source_id.as_str(),
                    Entity::Stage(s) => s.output_rail_id.as_str(),
                    _ => r.id.as_str(),
                };
                let longest_pulse = profile_pulse_duration(records, root);
                match q.si(Dimension::Time).zip(longest_pulse) {
                    Some((capacity, required)) if capacity < required => issue(
                        &mut issues,
                        "FAIL_PULSE_DURATION",
                        "CRITICAL",
                        &r.id,
                        "Declared pulse capability is shorter than a load peak event; transient behavior requires verification",
                    ),
                    None => issue(
                        &mut issues,
                        "PULSE_DURATION",
                        "HIGH",
                        &r.id,
                        "Pulse duration compatibility NOT_VERIFIED; source/converter/battery capability or load duration is unknown",
                    ),
                    _ => {}
                }
            }
            match &r.entity {
                Entity::Stage(v) => {
                    let upstream = records.iter().find_map(|r| match &r.entity {
                        Entity::Source(s) if r.id == v.input_node_id => Some(&s.voltage),
                        Entity::Rail(s) if r.id == v.input_node_id => Some(&s.voltage),
                        _ => None,
                    });
                    let check = upstream
                        .map(|u| voltage_check(u, &v.input_voltage))
                        .unwrap_or(Check::NotVerified);
                    if check != Check::PassWithAssumptions {
                        issue(
                            &mut issues,
                            if check == Check::Fail {
                                "FAIL_CONVERTER_INPUT_VOLTAGE"
                            } else {
                                "CONVERTER_INPUT_VOLTAGE"
                            },
                            "HIGH",
                            &r.id,
                            "Converter input range fails containment or is UNKNOWN",
                        );
                    }
                }
                Entity::Profile(v) => {
                    if v.inrush.value.is_none() {
                        issue(
                            &mut issues,
                            "STARTUP_INRUSH",
                            "HIGH",
                            &r.id,
                            "Startup/inrush current UNKNOWN; nominal operation does not establish startup feasibility",
                        );
                    }
                }
                Entity::Sequence(v) => {
                    if v.delay.value.is_none() {
                        issue(
                            &mut issues,
                            "SEQUENCING",
                            "HIGH",
                            &r.id,
                            "Sequencing delay UNKNOWN; declared order is not a timing verification",
                        );
                    }
                }
                Entity::Battery(v) => {
                    let continuous = results
                        .iter()
                        .map(|s| {
                            s.sources
                                .iter()
                                .find(|n| n.id == v.source_id)
                                .and_then(|n| n.current.maximum)
                        })
                        .collect::<Option<Vec<_>>>()
                        .and_then(|v| v.into_iter().reduce(f64::max));
                    let status = margin(
                        v.continuous_limit.si(Dimension::Current),
                        continuous,
                        warning,
                    )
                    .2;
                    if status == Check::Fail || status == Check::NotVerified {
                        issue(
                            &mut issues,
                            if status == Check::Fail {
                                "FAIL_BATTERY_CONTINUOUS"
                            } else {
                                "BATTERY_CONTINUOUS"
                            },
                            "HIGH",
                            &r.id,
                            "Continuous battery discharge compatibility fails or is NOT_VERIFIED",
                        );
                    }
                }
                _ => {}
            }
        }
        for n in results
            .iter()
            .flat_map(|s| s.sources.iter().chain(&s.rails).chain(&s.stages))
        {
            if n.power_margin_status != Check::PassWithAssumptions {
                issue(
                    &mut issues,
                    if n.power_margin_status == Check::Fail {
                        "FAIL_POWER_MARGIN"
                    } else {
                        "POWER_MARGIN"
                    },
                    "HIGH",
                    &n.id,
                    "Power capacity exceeds declared limit, is UNKNOWN, or is below the configured warning margin",
                );
            }
            if matches!(n.margin_status, Check::NotVerified | Check::Warning) {
                issue(
                    &mut issues,
                    "CURRENT_MARGIN",
                    "HIGH",
                    &n.id,
                    "Current capacity is UNKNOWN or below the configured warning margin",
                );
            }
        }
        let feasibility = if issues.iter().any(|i| i.category.starts_with("FAIL_")) {
            "NOT_FEASIBLE_WITH_DECLARED_INPUTS"
        } else if fatal || average.is_none() || issues.iter().any(|i| i.severity == "CRITICAL") {
            "INSUFFICIENT_EVIDENCE"
        } else if !issues.is_empty() {
            "CONDITIONALLY_FEASIBLE"
        } else {
            "FEASIBLE_WITH_DECLARED_INPUTS"
        };
        Calculation {
            id: String::new(),
            architecture_id: architecture_id.into(),
            fingerprint: String::new(),
            status: "CURRENT".into(),
            calculated_at: String::new(),
            scenarios: results,
            average_power_w: average,
            peak_power_w: peak,
            runtimes,
            traces,
            issues,
            feasibility: feasibility.into(),
            inputs: records.to_vec(),
        }
    }
}

/// Only pulse profiles on active paths downstream of this node can constrain it.
fn profile_pulse_duration(records: &[Record], root: &str) -> Option<f64> {
    let mut values = vec![];
    for r in records.iter().filter(|r| active(r)) {
        let Entity::Scenario(s) = &r.entity else {
            continue;
        };
        let mut reachable = HashSet::from([root.to_owned()]);
        for _ in 0..records.len() {
            let before = reachable.len();
            for r in records.iter().filter(|r| active(r)) {
                if let Entity::Stage(stage) = &r.entity
                    && s.active_stage_ids.contains(&r.id)
                    && reachable.contains(&stage.input_node_id)
                {
                    reachable.insert(stage.output_rail_id.clone());
                }
            }
            if reachable.len() == before {
                break;
            }
        }
        for a in &s.assignments {
            let load = records.iter().find(|r| active(r) && r.id == a.load_id)?;
            let Entity::Load(l) = &load.entity else {
                return None;
            };
            if !reachable.contains(&l.rail_id) {
                continue;
            }
            let profile = records
                .iter()
                .filter(|r| active(r))
                .find_map(|r| match &r.entity {
                    Entity::Profile(p) if p.load_id == a.load_id && p.mode_id == a.mode_id => {
                        Some(p)
                    }
                    _ => None,
                });
            values.push(profile.and_then(|p| p.peak_duration.si(Dimension::Time)));
        }
    }
    values
        .into_iter()
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .reduce(f64::max)
}
