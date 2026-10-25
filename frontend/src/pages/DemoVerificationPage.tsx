import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Search, MessageSquareText, ShieldCheck, ArrowRight } from 'lucide-react';
import { demoBlocks, demoMissing, demoVerification } from '../data/demo/workspace';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { EvidenceList, SourceLink } from '../components/engineering/Evidence';
import { findDemoSource } from '../data/demo/selectors';
import { Panel, Metric } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { StatusBadge } from '../components/common/StatusBadge';
import { FilterBar, FilterSelect } from '../components/common/FilterBar';
import { DetailPanel } from '../components/common/DetailPanel';
import { useWorkspace } from '../hooks/workspace-context';
import type { MissingComponent } from '../types/domain';
export function DemoVerificationPage() {
  return (
    <DemoBoundary feature="Engineering verification">
      <VerificationWorkspace />
    </DemoBoundary>
  );
}
function VerificationWorkspace() {
  const { notify } = useWorkspace();
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState('');
  const [result, setResult] = useState('');
  const [review, setReview] = useState<MissingComponent | null>(null);
  const [exception, setException] = useState<MissingComponent | null>(null);
  const [reason, setReason] = useState('');
  const [exceptions, setExceptions] = useState<Record<string, string>>({});
  const rows = demoVerification.filter(
    (v) =>
      (!category || v.category === category) &&
      (!result || v.result === result) &&
      `${v.id} ${v.requirementId} ${v.reason}`.toLowerCase().includes(search.toLowerCase()),
  );
  return (
    <>
      <div className="metrics-row">
        {(['PASS', 'FAIL', 'WARNING', 'NOT_VERIFIED'] as const).map((value) => (
          <Metric
            key={value}
            label={value.replace('_', ' ')}
            value={demoVerification.filter((v) => v.result === value).length}
            detail="Sample outcomes · no verifier run"
            tone={
              value === 'PASS'
                ? 'metric-green'
                : value === 'FAIL'
                  ? 'metric-red'
                  : value === 'WARNING'
                    ? 'metric-amber'
                    : ''
            }
          />
        ))}
      </div>
      <Panel
        title="Verification register"
        description="Every result needs a reason and evidence. These rows illustrate the future contract."
        actions={<StatusBadge status="NOT_STARTED" label="Verifier not implemented" />}
      >
        <FilterBar
          search={search}
          onSearch={setSearch}
          placeholder="Search verification items…"
          count={rows.length}
        >
          <FilterSelect
            label="Category"
            value={category}
            onChange={setCategory}
            options={[...new Set(demoVerification.map((v) => v.category))]}
          />
          <FilterSelect
            label="Result"
            value={result}
            onChange={setResult}
            options={['PASS', 'FAIL', 'WARNING', 'NOT_VERIFIED']}
          />
        </FilterBar>
        <div className="table-scroll">
          <table>
            <caption className="sr-only">Demo verification results</caption>
            <thead>
              <tr>
                {[
                  'Verification / Category',
                  'Requirement',
                  'Expected value',
                  'Actual value',
                  'Result',
                  'Reason / Evidence',
                ].map((label) => (
                  <th key={label} scope="col">
                    {label}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((v) => (
                <tr key={v.id}>
                  <td>
                    <span className="mono">{v.id}</span>
                    <small>{v.category}</small>
                  </td>
                  <td className="mono">{v.requirementId}</td>
                  <td>{v.expected || 'Not available'}</td>
                  <td>{v.actual || <span className="not-available">Not available</span>}</td>
                  <td>
                    <StatusBadge status={v.result} />
                    <small>DEMO result</small>
                  </td>
                  <td className="cell-wide">
                    <details className="verification-details">
                      <summary>{v.reason}</summary>
                      <div>
                        <h3>Verification reasoning</h3>
                        <p>{v.reason}</p>
                        <StatusBadge status="NOT_VERIFIED" label="No deterministic engine run" />
                        <EvidenceList ids={v.evidenceIds} />
                        <SourceLink source={findDemoSource(v.sourceId)} />
                      </div>
                    </details>
                  </td>
                </tr>
              ))}
              {!rows.length && (
                <tr>
                  <td colSpan={6} className="table-empty">
                    No verification items match.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </Panel>
      <Panel
        title="Missing component detection"
        description="Demo rule findings and AI suggestions. Neither detection engine has run."
        actions={<ShieldCheck size={17} />}
      >
        <div className="missing-list">
          {demoMissing.map((item) => (
            <article className="missing-item" key={item.id}>
              <div className="missing-heading">
                <StatusBadge status={item.severity} />
                <StatusBadge
                  status={item.origin}
                  label={
                    item.origin === 'RULE_DETECTED' ? 'Rule detected · demo' : 'AI suggested · demo'
                  }
                />
                <span className="mono muted">{item.id}</span>
              </div>
              <h3>{item.title}</h3>
              <p>{item.reason}</p>
              <small>
                Required by: {demoBlocks.find((b) => b.id === item.requiredBy)?.name} ·{' '}
                {item.requiredBy}
              </small>
              {exceptions[item.id] && (
                <div className="exception-note">
                  <StatusBadge status="ENGINEER_APPROVED" label="Engineer exception · demo" />
                  <p>{exceptions[item.id]}</p>
                  <small>
                    The original finding remains visible. This is not a verification override.
                  </small>
                </div>
              )}
              <div className="card-actions">
                <Button asChild size="small">
                  <Link to={`/components?block=${item.requiredBy}`}>
                    <Search size={13} />
                    Find component
                  </Link>
                </Button>
                <Button
                  size="small"
                  onClick={() => {
                    setException(item);
                    setReason(exceptions[item.id] || '');
                  }}
                >
                  Mark not required
                </Button>
                <Button size="small" onClick={() => setReview(item)}>
                  <MessageSquareText size={13} />
                  Review
                </Button>
              </div>
            </article>
          ))}
        </div>
      </Panel>
      <DetailPanel
        open={!!review}
        onOpenChange={(open) => {
          if (!open) setReview(null);
        }}
        title={review?.title || 'Dependency review'}
        description="Demo dependency review; no actual rule or AI engine ran."
      >
        {review && (
          <>
            <div className="inline-badges">
              <StatusBadge status={review.severity} />
              <StatusBadge status={review.origin} />
            </div>
            <p>{review.reason}</p>
            <h3>Required by</h3>
            <p>
              {review.requiredBy} · {demoBlocks.find((b) => b.id === review.requiredBy)?.name}
            </p>
            <h3>Evidence</h3>
            <p className="muted">
              No supporting source has been retrieved. Review requirements and manufacturer evidence
              before dismissing any real dependency.
            </p>
            <Button asChild>
              <Link to="/functional-blocks">
                Review functional blocks
                <ArrowRight size={13} />
              </Link>
            </Button>
          </>
        )}
      </DetailPanel>
      <DetailPanel
        modal
        open={!!exception}
        onOpenChange={(open) => {
          if (!open) setException(null);
        }}
        title="Record a demo dependency exception"
        description="An engineer explanation is required. This does not suppress a real rule or change any verification state."
      >
        <form
          className="form-grid"
          onSubmit={(e) => {
            e.preventDefault();
            if (exception && reason.trim())
              setExceptions({ ...exceptions, [exception.id]: reason.trim() });
            setException(null);
            notify('Demo engineer exception recorded. The original finding is retained.');
          }}
        >
          <p>{exception?.title}</p>
          <label className="form-field">
            Engineering reason
            <textarea
              required
              minLength={5}
              rows={4}
              value={reason}
              onChange={(e) => setReason(e.target.value)}
            />
          </label>
          <Button variant="primary" type="submit">
            Record demo exception
          </Button>
        </form>
      </DetailPanel>
    </>
  );
}
