import { Link } from 'react-router-dom';
import { StatusBadge } from '../common/StatusBadge';
export interface WorkflowStep {
  number: string;
  label: string;
  path: string;
  status: string;
  action: string;
}
export function WorkflowProgress({ steps }: { steps: WorkflowStep[] }) {
  return (
    <ol className="workflow-progress" aria-label="Twelve engineering milestones">
      {steps.map((step) => (
        <li key={step.path}>
          <Link className="workflow-step" to={step.path}>
            <span className="mono">{step.number}</span>
            <div>
              <strong>{step.label}</strong>
              <div>
                <StatusBadge status={step.status} />
              </div>
              <small>{step.action}</small>
            </div>
          </Link>
        </li>
      ))}
    </ol>
  );
}
