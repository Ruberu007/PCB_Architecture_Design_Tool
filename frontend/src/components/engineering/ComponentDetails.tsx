import type { ComponentCandidate } from '../../types/domain';
import { demoBlocks } from '../../data/demo/workspace';
import { StatusBadge } from '../common/StatusBadge';
import { formatValue } from '../../utils/format';
import { SourceLink } from './Evidence';
import { findDemoSource } from '../../data/demo/selectors';
export function ComponentDetails({ candidate }: { candidate: ComponentCandidate }) {
  return (
    <>
      <div className="inline-badges">
        <StatusBadge status={candidate.verificationState} />
        {candidate.aiRecommended && <StatusBadge status="AI_RECOMMENDED" />}
      </div>
      <p>{candidate.description}</p>
      <dl className="detail-dl">
        <div>
          <dt>Candidate ID</dt>
          <dd className="mono">{candidate.id}</dd>
        </div>
        <div>
          <dt>Manufacturer</dt>
          <dd>{candidate.manufacturer || 'Not researched'}</dd>
        </div>
        <div>
          <dt>Manufacturer part number</dt>
          <dd>{candidate.partNumber || 'Not available — synthetic candidate'}</dd>
        </div>
        <div>
          <dt>Functional block</dt>
          <dd>{demoBlocks.find((b) => b.id === candidate.blockId)?.name}</dd>
        </div>
        <div>
          <dt>Package</dt>
          <dd>{candidate.package || 'Not available'}</dd>
        </div>
        <div>
          <dt>Supply voltage</dt>
          <dd>
            {formatValue(candidate.supplyVoltage)}{' '}
            <StatusBadge status={candidate.supplyVoltage.state} />
          </dd>
        </div>
        <div>
          <dt>Interfaces</dt>
          <dd>
            {candidate.interfaces.join(', ') || 'Not available'}{' '}
            <small>Illustrative interfaces, unverified</small>
          </dd>
        </div>
        <div>
          <dt>Availability</dt>
          <dd>{candidate.availability || 'Not researched'}</dd>
        </div>
        <div>
          <dt>Requirement match</dt>
          <dd>
            {candidate.requirementMatch === null
              ? 'Not evaluated'
              : `${candidate.requirementMatch}% · demo mapping only`}
          </dd>
        </div>
      </dl>
      <h3>Key specifications</h3>
      <dl className="detail-dl">
        {Object.entries(candidate.specifications).map(([key, value]) => (
          <div key={key}>
            <dt>{key}</dt>
            <dd>
              {formatValue(value)} <StatusBadge status={value.state} />
            </dd>
          </div>
        ))}
      </dl>
      <div className="detail-section">
        <h3>Datasheet / reference design</h3>
        <SourceLink source={findDemoSource(candidate.datasheetSourceId)} />
        <p className="muted">
          No real source documents or part numbers are available in this fixture.
        </p>
      </div>
    </>
  );
}
