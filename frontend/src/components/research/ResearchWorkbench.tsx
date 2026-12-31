import { plain, readable, when } from '../../utils/format';
import { comparisonApi } from '../../api/comparison';
import { useWorkspace } from '../../hooks/workspace-context';
import { useEffect, useState } from 'react';
import { researchApi } from '../../api/research';
import { useResearchWorkspace } from '../../hooks/useResearchWorkspace';
import { useRequirementWorkspace } from '../../hooks/useRequirementWorkspace';
import { Button } from '../common/Button';
import { Panel } from '../common/Panel';
import { DetailPanel } from '../common/DetailPanel';
import {
  tierLabels,
  locatorLabel,
  sourceHref,
  type ResearchSource,
  type ResearchEvidence,
  type Locator,
} from '../../types/research';
type Selection = { kind: 'source' | 'evidence' | 'architecture'; id: string } | null;
function Label({ value }: { value: string }) {
  return <span className="research-label">{readable(value)}</span>;
}
function SourceAnchor({
  source,
  page,
}: {
  source: ResearchSource;
  page?: ResearchEvidence['locator'];
}) {
  const href = sourceHref(source.canonical_url, page);
  return href ? (
    <a href={href} target="_blank" rel="noreferrer noopener">
      {source.id} · {plain(source.domain)} ↗
    </a>
  ) : (
    <span>{source.id} · Source URL unavailable</span>
  );
}
function SourceExcerpts({ projectId, source }: { projectId: string; source: ResearchSource }) {
  const [chunks, setChunks] = useState<{ index: number; text: string; locator: Locator }[] | null>(
    null,
  );
  const [error, setError] = useState('');
  useEffect(() => {
    const controller = new AbortController();
    let active = true;
    void researchApi
      .source(projectId, source.id, controller.signal)
      .then((data) => {
        if (active) setChunks(data.chunks);
      })
      .catch(() => {
        if (active) setError('Source excerpts could not be loaded. Reopen these details to retry.');
      });
    return () => {
      active = false;
      controller.abort();
    };
  }, [projectId, source.id]);
  return (
    <section aria-label="Retained source excerpts">
      <h3>Retained technical excerpts</h3>
      <p>Selected chunks only; this library does not store the complete document.</p>
      {error && <p role="alert">{error}</p>}
      {chunks === null && !error && <p role="status">Loading excerpts…</p>}
      {chunks?.map((c) => (
        <details key={c.index}>
          <summary>{locatorLabel(c.locator)}</summary>
          <blockquote>{c.text}</blockquote>
          <SourceAnchor source={source} page={c.locator} />
        </details>
      ))}
      {chunks?.length === 0 && <p>No usable technical excerpts were retained.</p>}
    </section>
  );
}
export function LiveResearchWorkspace({ projectId }: { projectId: string }) {
  const session = useResearchWorkspace(projectId);
  const { notify } = useWorkspace();
  const baseline = useRequirementWorkspace();
  const approved = baseline.data.requirements.filter((r) => r.review_status === 'APPROVED');
  const [selected, setSelected] = useState<string[]>([]);
  const ids = selected.filter((id) => approved.some((r) => r.id === id));
  const [urls, setUrls] = useState('');
  const [tab, setTab] = useState('Sources');
  const [query, setQuery] = useState('');
  const [tier, setTier] = useState('');
  const [review, setReview] = useState('');
  const [detail, setDetail] = useState<Selection>(null);
  const [claim, setClaim] = useState('');
  const { data, busy } = session;
  const source =
    detail?.kind === 'source' ? data.sources.find((s) => s.id === detail.id) : undefined;
  const evidence =
    detail?.kind === 'evidence' ? data.evidence.find((e) => e.id === detail.id) : undefined;
  const architecture =
    detail?.kind === 'architecture'
      ? data.architectures.find((a) => a.id === detail.id)
      : undefined;
  const matches = (text: string) => text.toLowerCase().includes(query.toLowerCase());
  const reviewItem = (
    kind: 'sources' | 'evidence' | 'architectures',
    item: { id: string; revision: number },
    status: string,
    edit?: string,
  ) =>
    session.run('Saving review', () =>
      researchApi.review(projectId, kind, item.id, item.revision, status, edit),
    );
  const failed = session.error || baseline.error;
  return (
    <div className="research-workspace">
      <div className="page-heading">
        <div>
          <h2>Research workspace</h2>
          <p>
            Discover technical sources, review quoted evidence, and identify manufacturer reference
            architectures.
          </p>
        </div>
        <Button disabled={busy} onClick={session.refresh}>
          Refresh research
        </Button>
      </div>
      <p className="engineering-note">
        Research coverage is not engineering verification. Approved for comparison does not select
        an architecture. AI summaries require source review.
      </p>
      {failed && !detail && (
        <div role="alert" className="research-error">
          {failed}
          <Button onClick={session.refresh}>Retry</Button>
        </div>
      )}
      {session.loading && <p role="status">Loading project research…</p>}
      <Panel title="Research from the approved baseline">
        <p>
          {approved.length} approved requirements ·{' '}
          {plain(session.config?.search_provider || 'Loading search configuration')} · AI configured
          separately in Settings.
        </p>
        {session.config?.configuration_error && (
          <p role="alert">{session.config.configuration_error}</p>
        )}
        {!session.config?.automatic_search && (
          <p>
            Automatic search needs PCB_SEARCH_API_KEY for Brave Search on the server. Public
            document URL import is available below.
          </p>
        )}
        {!approved.length && !baseline.loading && (
          <p>Approve requirements in Engineering Requirements before starting research.</p>
        )}
        <div className="research-selection">
          <Button
            size="small"
            disabled={busy || !approved.length}
            onClick={() => setSelected(approved.map((r) => r.id))}
          >
            Select all approved
          </Button>
          <Button size="small" disabled={busy} onClick={() => setSelected([])}>
            Clear selection
          </Button>
          {approved.map((r) => (
            <label key={r.id}>
              <input
                type="checkbox"
                checked={ids.includes(r.id)}
                disabled={busy}
                onChange={(e) =>
                  setSelected(e.target.checked ? [...ids, r.id] : ids.filter((id) => id !== r.id))
                }
              />
              {r.id} · {r.content.title}
            </label>
          ))}
        </div>
        <div className="research-actions">
          <Button
            variant="primary"
            disabled={busy || !ids.length || !session.config?.automatic_search || session.loading}
            onClick={() =>
              void session.run('Starting research', () => researchApi.start(projectId, ids))
            }
          >
            Start research ({ids.length})
          </Button>
          <span>
            Up to {session.config?.max_queries ?? '—'} queries, {session.config?.max_sources ?? '—'}{' '}
            sources, {session.config?.max_extraction_calls ?? '—'} AI calls per session.
          </span>
        </div>
        <label className="research-field">
          Public source URLs, one per line
          <textarea
            value={urls}
            onChange={(e) => setUrls(e.target.value)}
            placeholder="https://manufacturer.example/document.pdf"
            rows={3}
            disabled={busy}
          />
        </label>
        <Button
          disabled={busy || !ids.length || !urls.trim() || session.loading}
          onClick={() =>
            void session.run('Importing sources', () =>
              researchApi.import(
                projectId,
                ids,
                urls
                  .split(/\n/)
                  .map((u) => u.trim())
                  .filter(Boolean),
              ),
            )
          }
        >
          Import and research URLs
        </Button>
        {busy && (
          <p role="status">
            {session.pending || 'Research is running. Progress and partial results appear below.'}
          </p>
        )}
      </Panel>
      <div className="research-tabs" role="tablist" aria-label="Research views">
        {['Sources', 'Evidence', 'Coverage', 'Architectures', 'History'].map((name) => (
          <button role="tab" aria-selected={tab === name} key={name} onClick={() => setTab(name)}>
            {name}{' '}
            {name === 'Sources'
              ? data.sources.length
              : name === 'Evidence'
                ? data.evidence.length
                : name === 'Architectures'
                  ? data.architectures.length
                  : ''}
          </button>
        ))}
      </div>
      <div className="research-filters">
        <label>
          Filter research
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="ID, claim, title or requirement"
          />
        </label>
        <label>
          Trust tier
          <select value={tier} onChange={(e) => setTier(e.target.value)}>
            <option value="">All tiers</option>
            {Object.entries(tierLabels).map(([value, label]) => (
              <option key={value} value={value}>
                {plain(label)}
              </option>
            ))}
          </select>
        </label>
        <label>
          Review status
          <select value={review} onChange={(e) => setReview(e.target.value)}>
            <option value="">All statuses</option>
            {[
              'DISCOVERED',
              'REVIEW_REQUIRED',
              'PENDING_REVIEW',
              'APPROVED',
              'REJECTED',
              'UNAVAILABLE',
              'STALE',
              'AI_IDENTIFIED',
              'ENGINEER_APPROVED',
              'ENGINEER_REJECTED',
              'NEEDS_CLARIFICATION',
            ].map((s) => (
              <option value={s} key={s}>
                {plain(s)}
              </option>
            ))}
          </select>
        </label>
      </div>
      <section aria-label={`${tab} results`} className="research-results">
        {tab === 'Sources' && (
          <>
            <h2>Source library</h2>
            {!data.sources.length && (
              <p>No sources yet. Start research or import a technical document URL.</p>
            )}
            {data.sources
              .filter(
                (s) =>
                  matches(`${s.id} ${s.title} ${s.domain} ${s.requirement_ids.join(' ')}`) &&
                  (!tier || s.trust_tier === tier) &&
                  (!review || s.status === review),
              )
              .map((s) => (
                <article className="research-card" key={s.id}>
                  <div>
                    <Button onClick={() => setDetail({ kind: 'source', id: s.id })}>
                      {s.id} · {s.title}
                    </Button>
                    <Label value={s.status} />
                  </div>
                  <p>
                    {tierLabels[s.trust_tier]} · {s.publisher || 'Publisher unknown'} ·{' '}
                    {readable(s.source_type)}
                  </p>
                  <SourceAnchor source={s} />
                  <p>{s.requirement_ids.join(', ')}</p>
                  {s.error_summary && <p role="note">{s.error_summary}</p>}
                </article>
              ))}
          </>
        )}
        {tab === 'Evidence' && (
          <>
            <h2>Grounded evidence</h2>
            {data.extraction_reports.map((r, i) => (
              <details key={`${r.source_id}-${i}`}>
                <summary>
                  {r.source_id} · {plain(r.status)} · Extraction notes, unsupported requirements and
                  conflicts
                </summary>
                <p>
                  {r.provider} / {r.model} · {r.prompt_version}
                </p>
                <p>{r.notes}</p>
                {r.unsupported.map((t, i) => (
                  <p key={`u${i}`}>Unsupported: {t}</p>
                ))}
                {r.conflicts.map((t, i) => (
                  <p key={`c${i}`}>Conflict: {t}</p>
                ))}
              </details>
            ))}
            {!data.evidence.length && (
              <p>
                No extracted evidence. A parsed source and a configured structured-output AI
                provider are required. Source failures remain visible in the library.
              </p>
            )}
            {data.evidence
              .filter((e) => {
                const s = data.sources.find((s) => s.id === e.source_id);
                return (
                  matches(
                    `${e.id} ${e.source_id} ${e.claim} ${e.requirement_links.map((l) => l.requirement_id).join(' ')}`,
                  ) &&
                  (!tier || s?.trust_tier === tier) &&
                  (!review || e.review_status === review)
                );
              })
              .map((e) => {
                const s = data.sources.find((s) => s.id === e.source_id);
                return (
                  <article className="research-card" key={e.id}>
                    <Button
                      onClick={() => {
                        setDetail({ kind: 'evidence', id: e.id });
                        setClaim(e.claim);
                      }}
                    >
                      {e.id} · {e.claim}
                    </Button>
                    <div>
                      <Label value={e.support_level} />
                      <Label value={e.review_status} />
                      <Label value={e.confidence} />
                    </div>
                    <blockquote>{e.evidence_text}</blockquote>
                    <p>{locatorLabel(e.locator)}</p>
                    {s && (
                      <>
                        <SourceAnchor source={s} page={e.locator} />
                        <p>
                          {tierLabels[s.trust_tier]} · Source {readable(s.status)}
                        </p>
                      </>
                    )}
                    <p>
                      {e.requirement_links
                        .map((l) => `${l.requirement_id} (baseline r${l.content_revision})`)
                        .join(', ')}
                    </p>
                  </article>
                );
              })}
          </>
        )}
        {tab === 'Coverage' && (
          <>
            <h2>Evidence coverage</h2>
            <p>
              Current approved baseline only. Conflicting evidence stays visible. Evidence counts do
              not measure design suitability or compliance.
            </p>
            <div className="table-scroll">
              <table>
                <thead>
                  <tr>
                    <th>Requirement</th>
                    <th>Coverage</th>
                    <th>Tier 1 full support</th>
                    <th>Lower / partial</th>
                    <th>Approved support</th>
                    <th>Conflicts</th>
                  </tr>
                </thead>
                <tbody>
                  {data.coverage
                    .filter(
                      (c) =>
                        approved.some((r) => r.id === c.requirement_id) &&
                        matches(c.requirement_id),
                    )
                    .map((c) => (
                      <tr key={c.requirement_id}>
                        <td>
                          {c.requirement_id}
                          <br />
                          {approved.find((r) => r.id === c.requirement_id)?.content.title}
                        </td>
                        <td>
                          <Label value={c.status} />
                        </td>
                        <td>{c.tier_1_evidence}</td>
                        <td>{c.lower_tier_evidence}</td>
                        <td>{c.approved_evidence}</td>
                        <td>{c.conflicting_evidence}</td>
                      </tr>
                    ))}
                </tbody>
              </table>
            </div>
            {!approved.length && <p>No approved baseline requirements to assess.</p>}
          </>
        )}
        {tab === 'Architectures' && (
          <>
            <h2>Manufacturer reference architecture candidates</h2>
            <p>
              Human approval permits future comparison. Final selection and component selection
              belong to later milestones.
            </p>
            {!data.architectures.length && (
              <p>
                No source-grounded architecture candidates found. Import a manufacturer reference
                design, hardware guide, or evaluation board document.
              </p>
            )}
            {data.architectures
              .filter(
                (a) =>
                  matches(`${a.id} ${a.name} ${a.manufacturer}`) &&
                  (!review || a.status === review) &&
                  (!tier ||
                    a.source_ids.some((id) =>
                      data.sources.some((s) => s.id === id && s.trust_tier === tier),
                    )),
              )
              .map((a) => (
                <article className="research-card" key={a.id}>
                  <Button onClick={() => setDetail({ kind: 'architecture', id: a.id })}>
                    {a.id} · {a.name}
                  </Button>
                  <Label
                    value={a.status === 'ENGINEER_APPROVED' ? 'APPROVED FOR COMPARISON' : a.status}
                  />
                  <p>
                    {a.manufacturer} · {readable(a.architecture_type)}
                  </p>
                  <p>{a.description}</p>
                  <p>Blocks: {a.functional_blocks.join(', ') || 'Not extracted'}</p>
                  <p>
                    Sources: {a.source_ids.join(', ')} · Evidence: {a.evidence_ids.join(', ')} ·
                    Requirements: {a.related_requirement_ids.join(', ')}
                  </p>
                </article>
              ))}
          </>
        )}
        {tab === 'History' && (
          <>
            <h2>Research history and query plans</h2>
            <p>Query concepts are search aids; they never change the approved requirements.</p>
            {!data.sessions.length && <p>No research sessions yet.</p>}
            {[...data.sessions].reverse().map((s) => (
              <article className="research-card" key={s.id}>
                <h3>
                  {s.id} · {readable(s.status)}
                </h3>
                <p>
                  {when(s.started_at)} · {plain(s.search_provider)} · AI:{' '}
                  {s.provider || 'not configured'} / {s.model || '—'}
                </p>
                <p>
                  {s.query_count} queries · {s.sources_discovered} discovered · {s.sources_accepted}{' '}
                  parsed · {s.extraction_calls} extraction calls
                </p>
                <p>Requirements: {s.requirement_ids.join(', ')}</p>
                {s.error_summary && <p>{s.error_summary}</p>}
                {s.queries.map((q) => (
                  <details key={q.id}>
                    <summary>
                      {q.id} · {q.topic} · {plain(q.status)} · {q.result_count} results
                    </summary>
                    <p>{q.query}</p>
                    <p>Preferred domains: {q.preferred_domains.join(', ')}</p>
                    <p>{q.error_summary}</p>
                  </details>
                ))}
              </article>
            ))}
          </>
        )}
      </section>
      <DetailPanel
        open={detail !== null}
        onOpenChange={(open) => {
          if (!open) setDetail(null);
        }}
        title={source?.title || evidence?.id || architecture?.name || 'Research details'}
        description="Review provenance and supporting excerpts before approval."
      >
        {failed && (
          <div role="alert" className="research-error">
            {failed}
          </div>
        )}
        {source && (
          <>
            <p>
              {source.id} · {tierLabels[source.trust_tier]}
            </p>
            <SourceAnchor source={source} />
            <dl>
              {Object.entries({
                Publisher: source.publisher,
                Manufacturer: source.manufacturer,
                Type: source.source_type,
                'Document number': source.document_number,
                Revision: source.document_revision,
                Published: source.publication_date,
                Retrieved: source.retrieved_at,
                'SHA-256': source.content_hash,
                Status: source.status,
              }).map(([k, v]) => (
                <div key={k}>
                  <dt>{k}</dt>
                  <dd>{v || 'Unknown'}</dd>
                </div>
              ))}
            </dl>
            <p>Requirements: {source.requirement_ids.join(', ')}</p>
            {source.error_summary && <p>{source.error_summary}</p>}
            <div className="research-actions">
              <Button
                disabled={busy || !source.content_hash || source.status === 'APPROVED'}
                onClick={() => void reviewItem('sources', source, 'APPROVED')}
              >
                Approve source
              </Button>
              <Button
                disabled={busy || source.status === 'REJECTED'}
                variant="danger"
                onClick={() => void reviewItem('sources', source, 'REJECTED')}
              >
                Reject source
              </Button>
              <Button
                disabled={busy || source.status === 'STALE'}
                onClick={() => void reviewItem('sources', source, 'STALE')}
              >
                Mark stale
              </Button>
            </div>
            <SourceExcerpts key={source.id} projectId={projectId} source={source} />
          </>
        )}
        {evidence && (
          <>
            <p>{evidence.claim}</p>
            <Label value={evidence.support_level} />
            <Label value={evidence.claim_type} />
            <Label value={evidence.review_status} />
            <blockquote>{evidence.evidence_text}</blockquote>
            <p>{locatorLabel(evidence.locator)}</p>
            <p>
              Value:{' '}
              {evidence.extracted_value
                ? JSON.stringify(evidence.extracted_value)
                : 'Not extracted'}{' '}
              · Unit: {evidence.unit || 'Unknown'}
            </p>
            <p>
              Extraction: {plain(evidence.extraction_method)} · {evidence.confidence} confidence
            </p>
            <p>Source SHA-256: {evidence.source_hash}</p>
            {data.sources
              .filter((s) => s.id === evidence.source_id)
              .map((s) => (
                <div key={s.id}>
                  <SourceAnchor source={s} page={evidence.locator} />
                  <p>
                    {tierLabels[s.trust_tier]} · {plain(s.status)}
                  </p>
                  <Button onClick={() => setDetail({ kind: 'source', id: s.id })}>
                    Review source {s.id}
                  </Button>
                </div>
              ))}
            <p>
              {evidence.requirement_links
                .map((l) => `${l.requirement_id} revision ${l.content_revision}`)
                .join(', ')}
            </p>
            <label className="research-field">
              Engineer claim wording
              <textarea
                value={claim}
                maxLength={1000}
                onChange={(e) => setClaim(e.target.value)}
                rows={4}
              />
            </label>
            <Button
              disabled={busy || !claim.trim() || claim === evidence.claim}
              onClick={() => void reviewItem('evidence', evidence, 'PENDING_REVIEW', claim)}
            >
              Save wording for review
            </Button>
            <div className="research-actions">
              <Button
                disabled={busy || evidence.review_status === 'APPROVED'}
                onClick={() => void reviewItem('evidence', evidence, 'APPROVED')}
              >
                Approve evidence
              </Button>
              <Button
                disabled={busy || evidence.review_status === 'REJECTED'}
                variant="danger"
                onClick={() => void reviewItem('evidence', evidence, 'REJECTED')}
              >
                Reject evidence
              </Button>
              <Button
                disabled={busy}
                onClick={() => void reviewItem('evidence', evidence, 'NEEDS_CLARIFICATION')}
              >
                Needs clarification
              </Button>
            </div>
            <p>
              Approval requires an approved source, current approved requirement revision, and
              sufficient source authority for this claim.
            </p>
          </>
        )}
        {architecture && (
          <>
            <p>{architecture.description}</p>
            <p>
              {architecture.manufacturer} · {plain(architecture.architecture_type)}
            </p>
            <Label
              value={
                architecture.status === 'ENGINEER_APPROVED'
                  ? 'APPROVED FOR COMPARISON'
                  : architecture.status
              }
            />
            <p>Blocks: {architecture.functional_blocks.join(', ')}</p>
            {architecture.source_ids.map((id) => (
              <Button key={id} onClick={() => setDetail({ kind: 'source', id })}>
                Review {id}
              </Button>
            ))}
            {architecture.evidence_ids.map((id) => (
              <Button
                key={id}
                onClick={() => {
                  const e = data.evidence.find((e) => e.id === id);
                  if (e) {
                    setClaim(e.claim);
                    setDetail({ kind: 'evidence', id });
                  }
                }}
              >
                Review {id}
              </Button>
            ))}
            <p>Linked requirements: {architecture.related_requirement_ids.join(', ')}</p>
            <h3>Baseline evidence and gaps</h3>
            {approved.map((r) => {
              const linked = data.evidence.filter(
                (e) =>
                  architecture.evidence_ids.includes(e.id) &&
                  e.review_status !== 'REJECTED' &&
                  e.requirement_links.some(
                    (l) => l.requirement_id === r.id && l.content_revision === r.content_revision,
                  ) &&
                  data.sources.some(
                    (s) =>
                      s.id === e.source_id &&
                      s.content_hash === e.source_hash &&
                      !['REJECTED', 'STALE', 'UNAVAILABLE', 'ERROR'].includes(s.status),
                  ),
              );
              return (
                <p key={r.id}>
                  {r.id} · {r.content.title}:{' '}
                  {linked.length
                    ? linked
                        .map(
                          (e) =>
                            `${e.id}: ${readable(e.support_level)} (${readable(e.review_status)})`,
                        )
                        .join('; ')
                    : 'No current evidence linked to this candidate'}
                </p>
              );
            })}
            <div className="research-actions">
              <Button
                disabled={busy || architecture.status === 'ENGINEER_APPROVED'}
                onClick={() => void reviewItem('architectures', architecture, 'ENGINEER_APPROVED')}
              >
                Approve for comparison
              </Button>
              {architecture.status === 'ENGINEER_APPROVED' && (
                <Button
                  disabled={busy}
                  onClick={() =>
                    void session.run('Creating system candidate', async () => {
                      await comparisonApi.fromReferences(
                        projectId,
                        `Proposed ${architecture.name}`,
                        [architecture.id],
                      );
                      notify(
                        'System candidate created. Open Architecture Comparison to review and compare.',
                      );
                    })
                  }
                >
                  Add to Architecture Comparison
                </Button>
              )}
              <Button
                variant="danger"
                disabled={busy || architecture.status === 'ENGINEER_REJECTED'}
                onClick={() => void reviewItem('architectures', architecture, 'ENGINEER_REJECTED')}
              >
                Reject candidate
              </Button>
            </div>
            <p>
              All linked sources and supporting evidence must be approved and current. This decision
              does not select a final architecture.
            </p>
          </>
        )}
      </DetailPanel>
    </div>
  );
}
