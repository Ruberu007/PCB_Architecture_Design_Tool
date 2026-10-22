import { useState } from 'react';
import { Columns3, Search, ArrowRight } from 'lucide-react';
import { Link } from 'react-router-dom';
import { demoArchitectures, demoBlocks } from '../data/demo/workspace';
import { useWorkspace } from '../hooks/workspace-context';
import type { ReferenceArchitecture } from '../types/domain';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { SourceLink, TrustBadge } from '../components/engineering/Evidence';
import { findDemoSource } from '../data/demo/selectors';
import { tierNames } from '../utils/source-trust';
import { Button } from '../components/common/Button';
import { Panel } from '../components/common/Panel';
import { StatusBadge } from '../components/common/StatusBadge';
import { FilterSelect } from '../components/common/FilterBar';
import { DetailPanel } from '../components/common/DetailPanel';
export function DemoReferenceArchitecturesPage() {
  return (
    <DemoBoundary feature="Reference architecture research">
      <ResearchWorkspace />
    </DemoBoundary>
  );
}
function ResearchWorkspace() {
  const { comparisonIds, setComparisonIds, notify } = useWorkspace();
  const [input, setInput] = useState('');
  const [query, setQuery] = useState('');
  const [technology, setTechnology] = useState('');
  const [tier, setTier] = useState('');
  const [manufacturer, setManufacturer] = useState('');
  const [detail, setDetail] = useState<ReferenceArchitecture | null>(null);
  const rows = demoArchitectures.filter(
    (a) =>
      `${a.name} ${a.description}`.toLowerCase().includes(query.toLowerCase()) &&
      (!technology || a.technology === technology) &&
      (!tier || findDemoSource(a.sourceId)?.tier === tier) &&
      (!manufacturer || a.manufacturer === null),
  );
  function compare(id: string) {
    if (comparisonIds.includes(id)) return;
    if (comparisonIds.length >= 4) {
      notify('Compare up to four architectures. Remove one before adding another.');
      return;
    }
    setComparisonIds([...comparisonIds, id]);
    notify('Demo architecture added to comparison.');
  }
  return (
    <>
      <Panel
        title="Trusted research workspace"
        description="Search filters the local demo concepts only. No manufacturer research service is connected."
        actions={
          <Button asChild>
            <Link to="/architecture-comparison">
              <Columns3 size={15} />
              Comparison ({comparisonIds.length})
            </Link>
          </Button>
        }
      >
        <form
          className="research-search"
          onSubmit={(e) => {
            e.preventDefault();
            setQuery(input);
          }}
        >
          <div className="search-field">
            <Search size={16} />
            <input
              aria-label="Architecture search"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              placeholder="LTE, GNSS, low-power wearable…"
            />
          </div>
          <Button type="submit" variant="primary">
            Search reference architectures · demo
          </Button>
        </form>
        <div className="research-filters">
          <FilterSelect
            label="Manufacturer"
            value={manufacturer}
            onChange={setManufacturer}
            options={['Not researched']}
          />
          <FilterSelect
            label="Technology"
            value={technology}
            onChange={setTechnology}
            options={[...new Set(demoArchitectures.map((a) => a.technology))]}
          />
          <select
            aria-label="Filter by Source Trust Level"
            value={tier}
            onChange={(e) => setTier(e.target.value)}
          >
            <option value="">All source trust levels</option>
            {Object.entries(tierNames).map(([key, label]) => (
              <option key={key} value={key}>
                {label}
              </option>
            ))}
          </select>
          <span className="muted">{rows.length} demo concepts</span>
        </div>
      </Panel>
      <div className="architecture-grid">
        {rows.map((a) => {
          const source = findDemoSource(a.sourceId)!;
          return (
            <Panel key={a.id} className="architecture-card">
              <div className="architecture-card-top">
                <span className="mono muted">{a.id}</span>
                <StatusBadge status="UNVERIFIED" />
              </div>
              <h2>{a.name}</h2>
              <p>{a.description}</p>
              <dl className="compact-dl">
                <div>
                  <dt>Manufacturer</dt>
                  <dd>Not researched</dd>
                </div>
                <div>
                  <dt>Reference design</dt>
                  <dd>Not available</dd>
                </div>
                <div>
                  <dt>Technology</dt>
                  <dd>{a.technology}</dd>
                </div>
              </dl>
              <TrustBadge tier={source.tier} />
              <small className="muted">
                Demo classification; no manufacturer evidence retrieved.
              </small>
              <div className="block-tags">
                {a.blockIds.map((id) => (
                  <span key={id}>{demoBlocks.find((b) => b.id === id)?.name}</span>
                ))}
              </div>
              <div className="coverage-row">
                <span>Illustrative requirement mapping</span>
                <strong>{a.coverage}%</strong>
              </div>
              <div className="progress-track">
                <span style={{ width: `${a.coverage}%` }} />
              </div>
              <div className="architecture-tradeoffs">
                <div>
                  <h3>Advantages</h3>
                  <ul>
                    {a.advantages.map((v) => (
                      <li key={v}>{v}</li>
                    ))}
                  </ul>
                </div>
                <div>
                  <h3>Risks</h3>
                  <ul>
                    {a.risks.map((v) => (
                      <li key={v}>{v}</li>
                    ))}
                  </ul>
                </div>
              </div>
              <div className="card-actions">
                <SourceLink source={source} />
                <Button size="small" onClick={() => setDetail(a)}>
                  View details
                </Button>
                <Button
                  size="small"
                  disabled={comparisonIds.includes(a.id)}
                  onClick={() => compare(a.id)}
                >
                  <Columns3 size={13} />
                  {comparisonIds.includes(a.id) ? 'In comparison' : 'Add to comparison'}
                </Button>
              </div>
            </Panel>
          );
        })}
      </div>
      {!rows.length && (
        <div className="empty-small">
          No demo architectures match. Change the filters or search.
        </div>
      )}
      <DetailPanel
        open={!!detail}
        onOpenChange={(open) => {
          if (!open) setDetail(null);
        }}
        title={detail?.name || 'Architecture'}
        description="Synthetic architecture concept; no real reference design has been researched."
      >
        {detail && (
          <>
            <TrustBadge tier={findDemoSource(detail.sourceId)!.tier} />
            <p>{detail.description}</p>
            <h3>Functional blocks</h3>
            <div className="block-tags">
              {detail.blockIds.map((id) => (
                <span key={id}>{demoBlocks.find((b) => b.id === id)?.name}</span>
              ))}
            </div>
            {(['advantages', 'disadvantages', 'risks'] as const).map((key) => (
              <section key={key} className="detail-section">
                <h3>{key}</h3>
                <ul>
                  {detail[key].map((v) => (
                    <li key={v}>{v}</li>
                  ))}
                </ul>
              </section>
            ))}
            <h3>Evidence</h3>
            <p className="muted">No retrieved source, datasheet, or verified electrical claims.</p>
            <Button asChild>
              <Link to="/architecture-comparison">
                <ArrowRight size={14} />
                Open comparison
              </Link>
            </Button>
          </>
        )}
      </DetailPanel>
    </>
  );
}
