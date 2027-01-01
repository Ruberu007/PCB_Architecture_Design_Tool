import { StepHint } from '../engineering/StepHint';
import { componentsHint } from '../../progress/step-hints';
import { plain, readable, when } from '../../utils/format';
import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { useComponentsWorkspace } from '../../hooks/useComponentsWorkspace';
import { componentsApi } from '../../api/components';
import { Panel, Metric } from '../common/Panel';
import { Button } from '../common/Button';
import { DetailPanel } from '../common/DetailPanel';
import { ParameterForm, ConditionsEditor } from './ParameterForm';
import { ParameterValueEditor } from './ParameterValueEditor';
import {
  units,
  emptyConditions,
  parameterText,
  type ComponentParameter,
  type Constraint,
  type Ranked,
} from '../../types/components';
const activeStatuses = ['QUEUED', 'SEARCHING', 'FETCHING', 'EXTRACTING', 'EVALUATING'];
export function ComponentWorkbench({ projectId }: { projectId: string }) {
  const session = useComponentsWorkspace(projectId);
  const w = session.data;
  const [blockId, setBlock] = useState('');
  const selectedBlock = w.blocks.find((b) => b.id === blockId) || w.blocks[0];
  const bid = selectedBlock?.id || '';
  const [selected, setSelected] = useState<string | null>(null);
  const [compare, setCompare] = useState<string[]>([]);
  const [ranking, setRanking] = useState<Ranked[]>([]);
  const [rankingFingerprint, setRankingFingerprint] = useState('');
  const [dialog, setDialog] = useState<'import' | 'criteria' | 'baseline' | 'ranking' | null>(null);
  const [parameter, setParameter] = useState<{
    component: string;
    existing?: ComponentParameter;
  } | null>(null);
  const [extra, setExtra] = useState<Constraint[]>([]);
  const [weights, setWeights] = useState([
    { parameter: 'SUPPLY_VOLTAGE', weight: 1 },
    { parameter: 'CURRENT_PEAK', weight: 1 },
    { parameter: 'OPERATING_TEMPERATURE', weight: 1 },
  ]);
  const busy = session.busy;
  const editable = w.prerequisite_met && !busy;
  const running = w.sessions.some((s) => activeStatuses.includes(s.status));
  useEffect(() => {
    if (!running) return;
    const timer = setInterval(session.refresh, 2000);
    return () => clearInterval(timer);
  }, [running, projectId, session.refresh]);
  const mutate = (path: string, body?: unknown, method = 'POST') =>
    session.run(() => componentsApi.mutate(projectId, path, body, method));
  const plan = w.plans.filter((p) => p.functional_block_id === bid).at(-1);
  const candidates = w.candidates.filter((c) => c.functional_block_id === bid);
  const part = w.components.find((c) => c.id === selected);
  const currentEvaluation = (id: string) =>
    w.evaluations.filter((e) => e.component_id === id && e.functional_block_id === bid).at(-1);
  const evaluateAll = () =>
    session.run(async () => {
      for (const c of candidates.filter((c) => c.status !== 'REJECTED'))
        await componentsApi.mutate(projectId, `components/${c.component_id}/evaluate`, {
          functional_block_id: bid,
        });
      setRanking(await componentsApi.comparison(projectId));
      setRankingFingerprint(w.fingerprint);
    });
  if (session.loading) return <p role="status">Loading component research…</p>;
  return (
    <>
      <StepHint path="/components">{componentsHint(w)}</StepHint>
      {session.error && (
        <div role="alert" className="engineering-note">
          {session.error}
          <Button onClick={session.refresh}>Retry</Button>
        </div>
      )}
      {!w.prerequisite_met && (
        <p className="engineering-note">
          {w.prerequisite_message}. <Link to="/functional-blocks">Functional Blocks</Link> ·{' '}
          <Link to="/power-architecture">Power Architecture</Link> ·{' '}
          <Link to="/architecture-comparison">Architecture Comparison</Link>
        </p>
      )}
      <div className="metrics-row">
        <Metric
          label="Candidate components"
          value={String(w.candidates.length)}
          detail="Research candidates; no final selection"
        />
        <Metric
          label="Confirmed identities"
          value={String(
            w.components.filter((c) => c.identity_status === 'IDENTITY_CONFIRMED').length,
          )}
          detail="Existence does not establish suitability"
        />
        <Metric
          label="Reviewed candidates"
          value={String(w.candidates.filter((c) => c.status === 'REVIEWED').length)}
          detail="Human candidate review"
        />
        <Metric
          label="Compatibility failures"
          value={String(
            w.evaluations
              .filter((e) => e.status === 'CURRENT')
              .flatMap((e) => e.results)
              .filter((r) => r.status === 'FAIL').length,
          )}
          detail="Mandatory failures remain visible"
        />
      </div>
      <div className="engineering-note">
        An AI recommendation is not your selection. “Unknown” does not mean “passed”. An absolute
        maximum rating is not a recommended operating value.
      </div>
      <Panel
        children={null}
        title="Candidate parts"
        description={`Search: ${plain(w.search_provider)} · Distributor availability: ${plain(w.distributor_provider)} · Functional ${w.functional_baseline_id || 'Unknown'} · Power ${w.power_baseline_id || 'Unknown'}`}
        actions={
          <>
            <Button
              disabled={!editable || !bid}
              onClick={() => {
                setExtra([]);
                setDialog('criteria');
              }}
            >
              Search Components
            </Button>
            <Button disabled={!editable || !bid} onClick={() => setDialog('import')}>
              Manual Import
            </Button>
            <Button
              disabled={!editable || !plan || !candidates.length}
              onClick={() => void evaluateAll()}
            >
              Compare Candidates
            </Button>
          </>
        }
      />
      <Panel
        title="Functional blocks"
        description="Research applies to the current approved functional baseline. Integrated/support functions may need a host component rather than an additional IC."
      >
        <div className="component-block-list">
          {w.blocks.map((b) => (
            <article
              className={`research-card ${bid === b.id ? 'component-block-current' : ''}`}
              key={b.id}
            >
              <button
                onClick={() => {
                  setBlock(b.id);
                  setSelected(null);
                  setCompare([]);
                  setRanking([]);
                }}
              >
                {b.id} · {b.name}
              </button>
              <p>
                {plain(b.category)} · {plain(b.integration)} · {plain(b.necessity)}
              </p>
              <Button
                disabled={!editable}
                onClick={() => {
                  setBlock(b.id);
                  setExtra([]);
                  setDialog('criteria');
                }}
              >
                Search {b.name}
              </Button>
              <small>
                {w.candidates.filter((c) => c.functional_block_id === b.id).length} candidates
              </small>
            </article>
          ))}
        </div>
      </Panel>
      {selectedBlock && (
        <Panel
          title={`Selected block: ${selectedBlock.name}`}
          description={`${bid} · ${selectedBlock.description}`}
        >
          <p>{selectedBlock.reason}</p>
          <ul>
            {w.requirements
              .filter((r) => selectedBlock.requirement_ids.includes(r.id))
              .map((r) => (
                <li key={r.id}>
                  {r.id} · {r.content.title} · {plain(r.content.priority)}
                </li>
              ))}
          </ul>
          {plan ? (
            <>
              <p>
                {plan.id} · {plan.constraints.length} constraints · up to {plan.maximum_candidates}{' '}
                candidates
              </p>
              <Button
                disabled={!editable || running}
                onClick={() => void mutate('component-research', { plan_id: plan.id })}
              >
                Start component research
              </Button>
              <details>
                <summary>Search criteria and unresolved constraints</summary>
                {plan.queries.map((q) => (
                  <p key={q}>{q}</p>
                ))}
                <ul>
                  {plan.constraints.map((c) => (
                    <li key={c.id}>
                      {plain(c.parameter)} · {c.operation} · {parameterText(c.required)} {c.unit} ·{' '}
                      {plain(c.mandatory ? 'MANDATORY' : 'PREFERRED')} · {plain(c.origin)}
                      <p>{c.rationale}</p>
                    </li>
                  ))}
                </ul>
                {plan.unknown_constraints.map((s) => (
                  <p key={s}>{s}</p>
                ))}
              </details>
            </>
          ) : (
            <p>Generate search criteria from approved engineering data before research.</p>
          )}
        </Panel>
      )}
      <Panel
        title="Research progress"
        description="Live backend session state. Fetch, parsing or provider errors retain successful work and remain visible."
      >
        {w.sessions
          .filter((s) => s.functional_block_id === bid)
          .slice()
          .reverse()
          .map((s) => (
            <article className="research-card" key={s.id}>
              <strong>
                {s.id} · {plain(s.status)} · {plain(s.search_provider)}
              </strong>
              <p>
                {s.sources_discovered} discovered sources · {s.candidates_found} candidates ·{' '}
                {s.candidates_verified} confirmed identities · {s.ai_calls} extraction calls
              </p>
              <p>
                {when(s.started_at)} · {s.completed_at ? when(s.completed_at) : 'In progress'}
              </p>
              {s.errors.map((e, i) => (
                <p key={i}>{e}</p>
              ))}
              {activeStatuses.includes(s.status) && (
                <Button onClick={() => void mutate(`component-research/${s.id}/cancel`)}>
                  Cancel research
                </Button>
              )}
            </article>
          ))}
      </Panel>
      <Panel
        title="Component candidates"
        description="Exact manufacturer orderable MPNs retain package, temperature and ordering suffixes. A candidate is not a selected component."
      >
        <div className="component-candidate-grid">
          {candidates.map((candidate) => {
            const c = w.components.find((c) => c.id === candidate.component_id)!;
            const e = currentEvaluation(c.id);
            const offers = w.distributor_offers.filter((o) => o.component_id === c.id);
            return (
              <article className="research-card" key={candidate.id}>
                <h3>{c.manufacturer_part_number}</h3>
                <p>
                  {c.id} · {candidate.id} · {c.manufacturer}
                </p>
                <p>{c.description}</p>
                <p>
                  Identity: {plain(c.identity_status)} · Review: {plain(candidate.status)}
                </p>
                <p>
                  Suitability: {plain(e?.suitability || 'NOT_EVALUATED')} ·{' '}
                  {plain(e?.status || 'NOT_VERIFIED')}
                </p>
                <p>
                  Category: {plain(c.category)} · Declared package: {c.package || 'Unknown'} ·
                  Lifecycle: {plain(c.lifecycle)}
                </p>
                <p>
                  Evidence: {w.parameters.filter((p) => p.component_id === c.id).length} parameters
                  · Availability:{' '}
                  {offers.length
                    ? offers
                        .map(
                          (o) =>
                            `${o.distributor} ${o.stock_quantity ?? 'Unknown'} observed ${when(o.observed_at)}`,
                        )
                        .join('; ')
                    : 'Unknown. No distributor offer was found.'}
                </p>
                {[
                  'SUPPLY_VOLTAGE',
                  'INTERFACES',
                  'CURRENT_PEAK',
                  'OPERATING_TEMPERATURE',
                  'PACKAGE_DIMENSIONS',
                ].map((key) => {
                  const checks = e?.results.filter((r) => r.parameter === key) || [];
                  return (
                    <p key={key}>
                      {plain(key)}:{' '}
                      {e?.status === 'STALE'
                        ? 'Stale'
                        : checks.length
                          ? checks.map((r) => plain(r.status)).join(', ')
                          : 'Not verified'}
                    </p>
                  );
                })}
                <div className="graph-toolbar">
                  <Button onClick={() => setSelected(c.id)}>Datasheet / Evidence / Review</Button>
                  <Button
                    aria-pressed={compare.includes(c.id)}
                    onClick={() =>
                      setCompare(
                        compare.includes(c.id)
                          ? compare.filter((id) => id !== c.id)
                          : [...compare, c.id],
                      )
                    }
                  >
                    Compare {c.id}
                  </Button>
                  <Button
                    disabled={!editable || !plan || candidate.status === 'REJECTED'}
                    onClick={() =>
                      void mutate(`components/${c.id}/evaluate`, { functional_block_id: bid })
                    }
                  >
                    Evaluate {c.id}
                  </Button>
                </div>
              </article>
            );
          })}
        </div>
        {!candidates.length && (
          <p>
            No real candidate found yet. Import a known exact MPN or configure component search.
          </p>
        )}
      </Panel>
      <Panel
        title="Compatibility matrix"
        description="Independent checks preserve missing evidence, operating conditions and mandatory failures."
      >
        {candidates
          .filter((c) => !compare.length || compare.includes(c.component_id))
          .map((c) => {
            const e = currentEvaluation(c.component_id);
            return (
              <details key={c.id} open={compare.includes(c.component_id)}>
                <summary>
                  {c.component_id} · {plain(e?.suitability || 'NOT_EVALUATED')} ·{' '}
                  {plain(e?.status || 'NOT_VERIFIED')}
                </summary>
                {e && (
                  <>
                    <div className="table-scroll">
                      <table>
                        <caption>{c.component_id} compatibility</caption>
                        <thead>
                          <tr>
                            {[
                              'Parameter',
                              'Requirement',
                              'Candidate',
                              'Result',
                              'Evidence / explanation',
                            ].map((s) => (
                              <th key={s}>{s}</th>
                            ))}
                          </tr>
                        </thead>
                        <tbody>
                          {e.results.map((r) => (
                            <tr key={r.id}>
                              <td>
                                {plain(r.parameter)} ·{' '}
                                {plain(r.mandatory ? 'MANDATORY' : 'PREFERRED')}
                              </td>
                              <td>
                                {r.requirement_ids.join(', ')} · {parameterText(r.required)}{' '}
                                {r.unit}
                              </td>
                              <td>{parameterText(r.component_value)}</td>
                              <td>{plain(e.status === 'STALE' ? 'STALE' : r.status)}</td>
                              <td>
                                {r.explanation}
                                <p>{r.evidence_ids.join(', ')}</p>
                                <p>{r.missing_information.join('; ')}</p>
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                    {e.warnings.map((v, i) => (
                      <p key={i}>{v}</p>
                    ))}
                  </>
                )}
              </details>
            );
          })}
      </Panel>
      <Panel
        title="Component comparison"
        description="Weighted ranking never overrides mandatory failures. Unknown weighted criteria produce an unknown score."
      >
        <Button disabled={!editable || !bid} onClick={() => setDialog('ranking')}>
          Configure ranking weights
        </Button>
        <Button
          disabled={!editable || !candidates.length || !plan}
          onClick={() => void evaluateAll()}
        >
          Evaluate and rank candidates
        </Button>
        <div className="table-scroll">
          <table>
            <caption>Candidate comparison</caption>
            <thead>
              <tr>
                <th>Criterion</th>
                {candidates
                  .filter((c) => !compare.length || compare.includes(c.component_id))
                  .map((c) => (
                    <th key={c.id}>{c.component_id}</th>
                  ))}
              </tr>
            </thead>
            <tbody>
              {Array.from(
                new Set(
                  candidates.flatMap(
                    (c) => currentEvaluation(c.component_id)?.results.map((r) => r.parameter) || [],
                  ),
                ),
              ).map((key) => (
                <tr key={key}>
                  <th>{plain(key)}</th>
                  {candidates
                    .filter((c) => !compare.length || compare.includes(c.component_id))
                    .map((c) => {
                      const e = currentEvaluation(c.component_id);
                      return (
                        <td key={c.id}>
                          {e?.status === 'STALE'
                            ? 'Stale'
                            : e?.results
                                .filter((r) => r.parameter === key)
                                .map((r) => plain(r.status))
                                .join(', ') || 'Not verified'}
                        </td>
                      );
                    })}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {ranking.map((r) => (
          <p key={r.component_id}>
            {r.component_id}:{' '}
            {plain(rankingFingerprint === w.fingerprint ? r.suitability : 'STALE')} · Score{' '}
            {rankingFingerprint === w.fingerprint ? (r.score ?? 'Unknown') : 'Stale'} · Evidence
            completeness {r.completeness_percent}% · Rank {r.rank ?? 'NOT_RANKED'}
          </p>
        ))}
      </Panel>
      <Panel
        title="AI recommendation"
        description="Evidence-backed analysis is distinct from engineer review and final selection."
      >
        <Button
          disabled={
            !editable ||
            !w.evaluations.some((e) => e.functional_block_id === bid && e.status === 'CURRENT')
          }
          onClick={() =>
            void mutate('component-recommendations/generate', { functional_block_id: bid })
          }
        >
          Generate AI recommendation
        </Button>
        {w.recommendations
          .filter((r) => r.functional_block_id === bid)
          .slice()
          .reverse()
          .map((r) => (
            <article className="research-card" key={r.id}>
              <strong>
                {r.id} · AI RECOMMENDATION · {plain(r.status)}
              </strong>
              <p>
                Recommended:{' '}
                {r.recommended_component_ids.join(', ') || 'None supported by current evidence'}
              </p>
              <p>{r.rationale}</p>
              {(['strengths', 'weaknesses', 'risks', 'missing_information'] as const).map((k) => (
                <div key={k}>
                  <h4>{readable(k)}</h4>
                  <ul>
                    {r[k].map((v, i) => (
                      <li key={i}>{v}</li>
                    ))}
                  </ul>
                </div>
              ))}
              <p>Evidence: {r.evidence_ids.join(', ') || 'None cited'}</p>
            </article>
          ))}
      </Panel>
      <Panel
        title="Human review and candidate baseline"
        description="Record reviewed alternatives for the next milestone. This does not select a final MPN."
      >
        <Button
          disabled={!editable || !w.candidates.some((c) => c.status !== 'PENDING_REVIEW')}
          onClick={() => setDialog('baseline')}
        >
          Record reviewed candidate list
        </Button>
        {w.baselines
          .slice()
          .reverse()
          .map((b) => (
            <details key={b.id}>
              <summary>
                {b.id} · {plain(b.status)} · {when(b.created_at)}
              </summary>
              <p>{b.rationale}</p>
              <p>{b.candidates.length} reviewed/rejected/investigation candidates</p>
              {b.unresolved_issues.map((v) => (
                <p key={v}>{v}</p>
              ))}
            </details>
          ))}
        {w.proposed_power_updates.map((p) => (
          <details key={p.id}>
            <summary>
              {p.id} · Proposed power evidence update · {plain(p.status)}
            </summary>
            <p>
              {p.component_id} · {p.parameter_id} · {p.evidence_id} · {p.power_baseline_id}
            </p>
            <p>{p.rationale}</p>
          </details>
        ))}
      </Panel>
      <DetailPanel
        error={session.error}
        open={!!part}
        onOpenChange={(v) => {
          if (!v) setSelected(null);
        }}
        title={part ? `${part.id} · ${part.manufacturer_part_number}` : 'Component details'}
        description="Inspect retrieved sources, exact-part identity evidence, parameters and review decisions."
      >
        {part && (
          <>
            <p>
              {part.manufacturer} · {plain(part.identity_status)} · {plain(part.lifecycle)}
            </p>
            {w.sources
              .filter((s) => part.source_ids.includes(s.id))
              .map((source) => (
                <details key={source.id}>
                  <summary>
                    {source.id} · {source.title} · {source.trust_tier}
                  </summary>
                  <p>
                    <a href={source.canonical_url} target="_blank" rel="noreferrer">
                      Open retrieved source
                    </a>
                  </p>
                  <p>
                    Document {source.document_number || 'Unknown'} · Revision{' '}
                    {source.document_revision || 'Unknown'} · Published{' '}
                    {source.publication_date || 'Unknown'}
                  </p>
                  <p>
                    Retrieved {when(source.retrieved_at)} · Hash {source.content_hash}
                  </p>
                  {w.identity_evidence
                    .filter(
                      (e) => part.identity_evidence_ids.includes(e.id) && e.source_id === source.id,
                    )
                    .map((e) => (
                      <blockquote key={e.id}>
                        {e.id} · Page {e.locator.page ?? 'Unknown'} · {e.evidence_text}
                      </blockquote>
                    ))}
                </details>
              ))}
            <Button
              disabled={!editable || !part.source_ids.length}
              onClick={() => {
                setParameter({ component: part.id });
                setSelected(null);
              }}
            >
              Add grounded parameter
            </Button>
            <div className="table-scroll">
              <table>
                <caption>Datasheet parameters</caption>
                <thead>
                  <tr>
                    {[
                      'Parameter',
                      'Minimum / Typical / Maximum',
                      'Unit',
                      'Conditions',
                      'Evidence',
                      'Review',
                    ].map((v) => (
                      <th key={v}>{v}</th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {w.parameters
                    .filter((p) => p.component_id === part.id)
                    .map((p) => (
                      <tr key={p.id}>
                        <td>
                          {p.id} · {plain(p.parameter)}
                        </td>
                        <td>{parameterText(p.value)}</td>
                        <td>{p.unit}</td>
                        <td>
                          {p.conditions.basis} ·{' '}
                          {plain(p.conditions.operating_mode || 'Mode unknown')} ·{' '}
                          {p.conditions.supply_domain || 'Domain unknown'} · {p.conditions.sampling}
                          <p>{p.conditions.notes}</p>
                        </td>
                        <td>
                          <details>
                            <summary>
                              {p.evidence.id} · {p.source_id} · Page {p.locator.page ?? 'Unknown'}
                            </summary>
                            <blockquote>{p.excerpt}</blockquote>
                            <p>
                              {p.source_authority} · {plain(p.extraction_method)}
                            </p>
                          </details>
                        </td>
                        <td>
                          {plain(p.review_status)} · revision {p.revision}
                          <Button
                            disabled={!editable}
                            onClick={() => {
                              setParameter({ component: part.id, existing: p });
                              setSelected(null);
                            }}
                          >
                            Correct {p.id}
                          </Button>
                          <form
                            onSubmit={(e) => {
                              e.preventDefault();
                              const f = new FormData(e.currentTarget);
                              void mutate(`component-parameters/${p.id}/review`, {
                                expected_revision: p.revision,
                                status: f.get('status'),
                                rationale: f.get('rationale'),
                              });
                            }}
                          >
                            <label>
                              Parameter review
                              <select name="status">
                                <option value="REVIEWED">Reviewed</option>
                                <option value="NEEDS_INVESTIGATION">Needs investigation</option>
                                <option value="REJECTED">Rejected</option>
                              </select>
                            </label>
                            <label>
                              Parameter rationale
                              <input name="rationale" required maxLength={2000} />
                            </label>
                            <Button type="submit" disabled={!editable}>
                              Save parameter review
                            </Button>
                          </form>
                        </td>
                      </tr>
                    ))}
                </tbody>
              </table>
            </div>
            {candidates
              .filter((c) => c.component_id === part.id)
              .map((c) => (
                <form
                  className="comparison-form"
                  key={c.id}
                  onSubmit={(e) => {
                    e.preventDefault();
                    const f = new FormData(e.currentTarget);
                    void mutate(`component-candidates/${c.id}/review`, {
                      expected_revision: c.revision,
                      status: f.get('status'),
                      rationale: f.get('rationale'),
                    }).then((ok) => {
                      if (ok) setSelected(null);
                    });
                  }}
                >
                  <h3>Candidate review · {c.id}</h3>
                  <p>
                    Current {plain(c.status)} · {c.rationale}
                  </p>
                  <label>
                    Decision
                    <select name="status">
                      <option value="REVIEWED">Reviewed</option>
                      <option value="NEEDS_INVESTIGATION">Needs investigation</option>
                      <option value="REJECTED">Rejected</option>
                    </select>
                  </label>
                  <label>
                    Review rationale
                    <textarea name="rationale" required maxLength={2000} />
                  </label>
                  <Button type="submit" disabled={!editable}>
                    Save candidate review
                  </Button>
                </form>
              ))}
          </>
        )}
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={!!parameter}
        onOpenChange={(v) => {
          if (!v) setParameter(null);
        }}
        title={parameter?.existing ? 'Correct extracted parameter' : 'Add grounded parameter'}
        description="Use an actual fetched excerpt and preserve all conditions; saving requires a separate review."
      >
        {parameter && (
          <ParameterForm
            key={parameter.existing?.id || parameter.component}
            projectId={projectId}
            componentId={parameter.component}
            workspace={w}
            existing={parameter.existing}
            busy={busy}
            onSave={(input) =>
              void mutate(
                `components/${parameter.component}/parameters${parameter.existing ? `/${parameter.existing.id}` : ''}`,
                { input, expected_revision: parameter.existing?.revision ?? null },
                parameter.existing ? 'PATCH' : 'POST',
              ).then((ok) => {
                if (ok) setParameter(null);
              })
            }
          />
        )}
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={dialog === 'import'}
        onOpenChange={(v) => {
          if (!v) setDialog(null);
        }}
        title="Manual component import"
        description="The backend will attempt real identity/document retrieval. Unconfirmed identity remains explicit."
      >
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            const f = new FormData(e.currentTarget);
            void mutate('components/import', {
              functional_block_id: bid,
              component: {
                manufacturer: f.get('manufacturer'),
                manufacturer_part_number: f.get('mpn'),
                description: f.get('description'),
                category: f.get('category'),
                package: null,
                mounting_type: null,
                product_url: f.get('url') || null,
                datasheet_url: f.get('datasheet') || null,
              },
            }).then((ok) => {
              if (ok) setDialog(null);
            });
          }}
        >
          <label>
            Manufacturer
            <input name="manufacturer" required maxLength={160} />
          </label>
          <label>
            Exact manufacturer part number
            <input name="mpn" required maxLength={100} />
          </label>
          <label>
            Description
            <input name="description" maxLength={8000} />
          </label>
          <label>
            Category
            <input name="category" defaultValue="OTHER" required maxLength={80} />
          </label>
          <label>
            Official product URL
            <input name="url" type="url" placeholder="https://" />
          </label>
          <label>
            Official datasheet URL
            <input name="datasheet" type="url" placeholder="https://" />
          </label>
          <Button type="submit" disabled={!editable}>
            Import and verify component
          </Button>
        </form>
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={dialog === 'criteria'}
        onOpenChange={(v) => {
          if (!v) setDialog(null);
        }}
        title="Component search criteria"
        description={`${bid} · Approved requirements and power constraints are preserved. Additional engineer criteria cannot rewrite them.`}
      >
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            const f = new FormData(e.currentTarget);
            const lines = (v: FormDataEntryValue | null) =>
              String(v || '')
                .split('\n')
                .map((s) => s.trim())
                .filter(Boolean);
            void mutate('component-search-plans', {
              functional_block_id: bid,
              preferred_manufacturers: lines(f.get('preferred')),
              excluded_manufacturers: lines(f.get('excluded')),
              maximum_candidates: Number(f.get('maximum')),
              extra_constraints: extra,
            }).then((ok) => {
              if (ok) setDialog(null);
            });
          }}
        >
          <label>
            Preferred manufacturers (one per line)
            <textarea name="preferred" defaultValue={plan?.preferred_manufacturers.join('\n')} />
          </label>
          <label>
            Excluded manufacturers (one per line)
            <textarea name="excluded" defaultValue={plan?.excluded_manufacturers.join('\n')} />
          </label>
          <label>
            Maximum candidates
            <input
              name="maximum"
              type="number"
              min="1"
              max="20"
              defaultValue={plan?.maximum_candidates || 8}
              required
            />
          </label>
          {extra.map((c, i) => (
            <fieldset className="power-fieldset" key={i}>
              <legend>Engineer criterion {i + 1}</legend>
              <label>
                Parameter key
                <input
                  required
                  value={c.parameter}
                  onChange={(e) =>
                    setExtra(
                      extra.map((v, j) => (j === i ? { ...v, parameter: e.target.value } : v)),
                    )
                  }
                />
              </label>
              <label>
                Operation
                <select
                  value={c.operation}
                  onChange={(e) =>
                    setExtra(
                      extra.map((v, j) => (j === i ? { ...v, operation: e.target.value } : v)),
                    )
                  }
                >
                  {[
                    'UNRESOLVED',
                    'CONTAINS_RANGE',
                    'AT_LEAST',
                    'AT_MOST',
                    'INCLUDES',
                    'EQUALS',
                    'DIMENSIONS_FIT',
                  ].map((v) => (
                    <option value={v} key={v}>
                      {plain(v)}
                    </option>
                  ))}
                </select>
              </label>
              <ParameterValueEditor
                value={c.required}
                onChange={(required) =>
                  setExtra(extra.map((v, j) => (j === i ? { ...v, required } : v)))
                }
              />
              <label>
                Unit
                <select
                  value={c.unit}
                  onChange={(e) =>
                    setExtra(extra.map((v, j) => (j === i ? { ...v, unit: e.target.value } : v)))
                  }
                >
                  {units.map((u) => (
                    <option value={u} key={u}>
                      {plain(u)}
                    </option>
                  ))}
                </select>
              </label>
              <ConditionsEditor
                value={c.conditions}
                onChange={(conditions) =>
                  setExtra(extra.map((v, j) => (j === i ? { ...v, conditions } : v)))
                }
              />
              <label>
                <input
                  type="checkbox"
                  checked={c.mandatory}
                  onChange={(e) =>
                    setExtra(
                      extra.map((v, j) => (j === i ? { ...v, mandatory: e.target.checked } : v)),
                    )
                  }
                />
                Mandatory
              </label>
              <label>
                Engineer criterion rationale
                <input
                  required
                  value={c.rationale}
                  onChange={(e) =>
                    setExtra(
                      extra.map((v, j) => (j === i ? { ...v, rationale: e.target.value } : v)),
                    )
                  }
                />
              </label>
              <Button onClick={() => setExtra(extra.filter((_, j) => j !== i))}>
                Remove criterion
              </Button>
            </fieldset>
          ))}
          <Button
            onClick={() =>
              setExtra([
                ...extra,
                {
                  id: '',
                  parameter: '',
                  operation: 'UNRESOLVED',
                  required: { kind: 'UNKNOWN' },
                  unit: 'none',
                  conditions: { ...emptyConditions },
                  mandatory: false,
                  requirement_ids: [],
                  origin: 'ENGINEER_CRITERION',
                  rationale: '',
                },
              ])
            }
          >
            Add engineer criterion
          </Button>
          <Button type="submit" disabled={!editable}>
            Generate search criteria
          </Button>
        </form>
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={dialog === 'ranking'}
        onOpenChange={(v) => {
          if (!v) setDialog(null);
        }}
        title="Ranking weights"
        description="Unknown weighted checks stay unknown; a score cannot override mandatory failures."
      >
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            void mutate('component-ranking', { block_id: bid, weights }, 'PUT').then((ok) => {
              if (ok) {
                setRanking([]);
                setDialog(null);
              }
            });
          }}
        >
          {weights.map((v, i) => (
            <fieldset className="power-fieldset" key={i}>
              <label>
                Ranking parameter
                <input
                  required
                  value={v.parameter}
                  onChange={(e) =>
                    setWeights(
                      weights.map((w, j) => (i === j ? { ...w, parameter: e.target.value } : w)),
                    )
                  }
                />
              </label>
              <label>
                Weight
                <input
                  type="number"
                  min="0"
                  step="any"
                  required
                  value={v.weight}
                  onChange={(e) =>
                    setWeights(
                      weights.map((w, j) =>
                        i === j ? { ...w, weight: Number(e.target.value) } : w,
                      ),
                    )
                  }
                />
              </label>
              <Button onClick={() => setWeights(weights.filter((_, j) => i !== j))}>
                Remove weight
              </Button>
            </fieldset>
          ))}
          <Button onClick={() => setWeights([...weights, { parameter: '', weight: 1 }])}>
            Add weight
          </Button>
          <Button type="submit" disabled={!editable}>
            Save ranking weights
          </Button>
        </form>
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={dialog === 'baseline'}
        onOpenChange={(v) => {
          if (!v) setDialog(null);
        }}
        title="Record reviewed candidate list"
        description="Preserve evidence, evaluations and unresolved questions for part selection. No final component selection occurs."
        modal
      >
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            const f = new FormData(e.currentTarget);
            void mutate('component-candidate-baselines', {
              expected_fingerprint: w.fingerprint,
              rationale: f.get('rationale'),
            }).then((ok) => {
              if (ok) setDialog(null);
            });
          }}
        >
          <label>
            Candidate baseline rationale
            <textarea name="rationale" required maxLength={4000} />
          </label>
          <Button type="submit" disabled={!editable}>
            Confirm candidate baseline
          </Button>
        </form>
      </DetailPanel>
    </>
  );
}
