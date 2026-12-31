import type { ComponentsWorkspace } from '../types/components';
import type { CompletenessWorkspace } from '../types/completeness';
import type { FunctionalWorkspace } from '../types/functional';
import type { PowerWorkspace } from '../types/power';
import type { SelectionWorkspace } from '../types/selection';
import type { TraceWorkspace } from '../types/traceability';
import type { VerificationWorkspace } from '../types/verification';

/** The next click inside a stage. Button names must match the page. */
export function functionalHint(w: FunctionalWorkspace) {
  const active = w.blocks.filter((b) => !['REJECTED', 'SUPERSEDED'].includes(b.status));
  const waiting = active.filter((b) => b.status !== 'APPROVED').length;
  if (!active.length)
    return 'Step 1 of 3: select “Derive from approved requirements”, or add blocks yourself.';
  if (waiting)
    return `Step 2 of 3: open “Blocks” and approve or reject each block. ${waiting} waiting.`;
  return 'Step 3 of 3: open “Human review”, validate, then approve.';
}
export function powerHint(w: PowerWorkspace) {
  if (!w.architecture) return 'Step 1 of 5: enter a name and create the power architecture.';
  const has = (kind: string) => w.records.some((r) => r.entity.kind === kind);
  const missing = [
    ['SOURCE', 'a power source'],
    ['RAIL', 'a voltage rail'],
    ['LOAD', 'a load'],
    ['MODE', 'an operating mode'],
    ['PROFILE', 'a load current profile'],
    ['PATH', 'a source selection (which source is used)'],
    ['SCENARIO', 'an operating scenario'],
  ].filter(([kind]) => !has(kind));
  if (missing.length)
    return `Step 2 of 5: under “Engineering inputs”, add ${missing.map(([, name]) => name).join(', ')}.`;
  const waiting = w.records.filter((r) => ['DRAFT', 'PENDING_REVIEW'].includes(r.status)).length;
  if (waiting)
    return `Step 3 of 5: check your inputs, then select “Approve waiting inputs (${waiting})”.`;
  if (w.calculations.at(0)?.status !== 'CURRENT')
    return 'Step 4 of 5: select “Calculate power budget”.';
  return 'Step 5 of 5: review the warnings, select “Validate power architecture”, then approve.';
}
export function componentsHint(w: ComponentsWorkspace) {
  if (!w.plans.length)
    return 'Step 1 of 4: select “Search” on a functional block, then “Generate search criteria”.';
  if (!w.candidates.length) return 'Step 2 of 4: search for parts or use “Manual Import”.';
  const waiting = w.candidates.filter((c) => c.status === 'PENDING_REVIEW').length;
  if (waiting) return `Step 3 of 4: review each candidate. ${waiting} waiting.`;
  return 'Step 4 of 4: select “Record reviewed candidate list”.';
}
export function selectionHint(w: SelectionWorkspace) {
  if (!w.selections.some((s) => !s.deleted && s.input.status !== 'SUPERSEDED'))
    return 'Step 1 of 3: select a reviewed candidate for each functional block.';
  const validation = w.saved_validations
    .filter((v) => v.status === 'CURRENT' && v.fingerprint === w.fingerprint)
    .at(-1);
  if (!validation) return 'Step 2 of 3: select “Validate Component Architecture”.';
  if (!validation.can_approve)
    return 'Step 2 of 3: resolve the issues below or add exceptions, then validate again.';
  return 'Step 3 of 3: select “Approve Component Architecture”.';
}
export function verificationHint(w: VerificationWorkspace) {
  if (w.plans.length < w.requirements.length)
    return 'Step 1 of 3: enter your name and select “Generate plans”.';
  if (!w.runs.some((r) => r.status === 'COMPLETED'))
    return 'Step 2 of 3: select “Run verification”.';
  return 'Step 3 of 3: review each result, then select “Approve verification report”.';
}
export function completenessHint(w: CompletenessWorkspace) {
  if (!w.runs.some((r) => r.status === 'COMPLETED')) return 'Step 1 of 2: select “Run Analysis”.';
  return 'Step 2 of 2: decide each finding, then approve in “Approval”.';
}
export function traceabilityHint(w: TraceWorkspace) {
  const open = w.assessment.coverage.open_issues;
  if (open) return `Step 1 of 2: open “Issues” and review ${open} open issues.`;
  return 'Step 2 of 2: open “Review” and approve the assessment.';
}
