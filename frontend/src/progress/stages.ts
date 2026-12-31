import type { ComparisonData } from '../types/comparison';
import type { ComponentsWorkspace } from '../types/components';
import type { CompletenessWorkspace } from '../types/completeness';
import type { DiagramWorkspace } from '../types/diagrams';
import type { FunctionalWorkspace } from '../types/functional';
import type { PowerWorkspace } from '../types/power';
import type { RequirementWorkspace } from '../types/requirements';
import type { SelectionWorkspace } from '../types/selection';
import type { TraceWorkspace } from '../types/traceability';
import type { VerificationWorkspace } from '../types/verification';

/** `null` means the workspace could not be loaded. It is never read as "empty" or "locked". */
export interface ProgressData {
  requirements: RequirementWorkspace | null;
  comparison: ComparisonData | null;
  functional: FunctionalWorkspace | null;
  power: PowerWorkspace | null;
  components: ComponentsWorkspace | null;
  selection: SelectionWorkspace | null;
  verification: VerificationWorkspace | null;
  completeness: CompletenessWorkspace | null;
  traceability: TraceWorkspace | null;
  diagrams: DiagramWorkspace | null;
}
export type StageState =
  'done' | 'current' | 'open' | 'optional' | 'outdated' | 'locked' | 'unknown';
export const stageStateLabels: Record<StageState, string> = {
  done: 'Done',
  current: 'Do this now',
  open: 'Open',
  optional: 'Optional',
  outdated: 'Needs review again',
  locked: 'Locked',
  unknown: 'Status not available',
};
export interface StageStatus {
  path: string;
  state: StageState;
  /** The earlier stage to finish first. Set only while the stage is locked or outdated. */
  blockedBy?: string;
  hasRecords: boolean;
}
export interface StageGuide {
  path: string;
  /** What to do here, as an instruction. */
  action: string;
  /** Why it matters, in one sentence. */
  why: string;
  /** What must be finished before a later stage opens. */
  finish: string;
}

/** Order of work. Every rule below comes from the backend's own prerequisites. */
export const stageGuides: StageGuide[] = [
  {
    path: '/requirements',
    action: 'Describe your product',
    why: 'Write what the product must do, in your own words.',
    finish: 'Create a project',
  },
  {
    path: '/engineering-requirements',
    action: 'Review and approve requirements',
    why: 'All later stages use only the requirements you approve.',
    finish: 'Approve or reject every requirement',
  },
  {
    path: '/reference-architectures',
    action: 'Collect manufacturer references',
    why: 'Datasheets and reference designs give evidence for your choices.',
    finish: 'Import a manufacturer source',
  },
  {
    path: '/architecture-comparison',
    action: 'Compare and select an architecture',
    why: 'The selected architecture is the base for the functional blocks.',
    finish: 'Compare at least two candidates and select one',
  },
  {
    path: '/functional-blocks',
    action: 'Define and approve functional blocks',
    why: 'Blocks say what the board must do, before you choose parts.',
    finish: 'Approve the functional baseline',
  },
  {
    path: '/power-architecture',
    action: 'Plan and approve the power architecture',
    why: 'Sources, rails and loads set the limits for part selection.',
    finish: 'Approve the power architecture',
  },
  {
    path: '/components',
    action: 'Find and review candidate parts',
    why: 'Compare real parts against your requirements and evidence.',
    finish: 'Record the reviewed candidate list',
  },
  {
    path: '/component-selection',
    action: 'Select the parts',
    why: 'You make the final choice for every functional block.',
    finish: 'Approve the component architecture',
  },
  {
    path: '/verification',
    action: 'Verify the requirements',
    why: 'Check each requirement against evidence and calculations.',
    finish: 'Approve the verification report',
  },
  {
    path: '/verification?view=completeness',
    action: 'Check for missing hardware',
    why: 'Find functions that no selected part covers yet.',
    finish: 'Approve the completeness review',
  },
  {
    path: '/traceability',
    action: 'Approve traceability',
    why: 'Show how each requirement leads to a block, a part and a check.',
    finish: 'Approve the traceability assessment',
  },
  {
    path: '/system-diagram',
    action: 'Create and approve the diagrams',
    why: 'The final package needs all five diagram types.',
    finish: 'Approve all five diagram types',
  },
  {
    path: '/final-engineering-package',
    action: 'Create the final package',
    why: 'Export the approved design as PDF, ZIP or JSON.',
    finish: 'Generate the engineering package',
  },
];
const DIAGRAM_TYPES = 5;
export const guideFor = (path: string) => stageGuides.find((guide) => guide.path === path);

interface Facts {
  /** Unknown (`null`) whenever the data behind it could not be loaded. */
  ready: boolean | null;
  done: boolean | null;
  records: boolean;
  blockedBy: string;
  optional?: boolean;
  /** Useful before its prerequisites are met, so it is never locked. */
  alwaysOpen?: boolean;
}

const pending = (data: RequirementWorkspace) =>
  data.requirements.filter((r) => !['APPROVED', 'REJECTED'].includes(r.review_status)).length;
export const approvedCount = (data: RequirementWorkspace) =>
  data.requirements.filter((r) => r.review_status === 'APPROVED').length;

function approvedDiagramTypes(data: DiagramWorkspace) {
  return new Set(
    data.diagrams.filter((d) => d.lifecycle_status === 'APPROVED').map((d) => d.diagram_type),
  ).size;
}

function facts(d: ProgressData): Record<string, Facts> {
  const approved = d.requirements && approvedCount(d.requirements) > 0;
  const architectures = d.comparison?.workspace.architectures || [];
  const finalBaseline = d.diagrams?.final_baselines.some((b) =>
    ['APPROVED', 'APPROVED_WITH_EXCEPTIONS'].includes(String(b.approval_status)),
  );
  return {
    '/requirements': { ready: true, done: true, records: true, blockedBy: '' },
    '/engineering-requirements': {
      ready: true,
      done: d.requirements && !!approved && pending(d.requirements) === 0,
      records: !!d.requirements?.requirements.length,
      blockedBy: '/requirements',
    },
    '/reference-architectures': {
      ready: approved,
      done: d.comparison && architectures.some((a) => a.reference_ids.length > 0),
      records: false,
      blockedBy: '/engineering-requirements',
      optional: true,
    },
    '/architecture-comparison': {
      ready: approved,
      done: d.functional && d.functional.selection_current,
      records: architectures.length > 0,
      blockedBy: '/engineering-requirements',
    },
    '/functional-blocks': {
      ready: d.functional && d.functional.selection_current,
      done: d.power && d.power.prerequisite_met,
      records: !!(d.functional?.blocks.length || d.functional?.baselines.length),
      blockedBy: '/architecture-comparison',
    },
    '/power-architecture': {
      ready: d.power && d.power.prerequisite_met,
      done: d.components && d.components.prerequisite_met,
      records: !!(d.power?.architecture || d.power?.baselines.length),
      blockedBy: '/functional-blocks',
    },
    '/components': {
      ready: d.components && d.components.prerequisite_met,
      done: d.selection && d.selection.prerequisite_met,
      records: !!d.components?.candidates.length,
      blockedBy: '/power-architecture',
    },
    '/component-selection': {
      ready: d.selection && d.selection.prerequisite_met,
      done: d.verification && d.verification.prerequisite_met,
      records: !!(d.selection?.selections.length || d.selection?.baselines.length),
      blockedBy: '/components',
    },
    '/verification': {
      ready: d.verification && d.verification.prerequisite_met,
      done: d.completeness && d.completeness.prerequisite_met,
      records: !!(d.verification?.plans.length || d.verification?.runs.length),
      blockedBy: '/component-selection',
    },
    '/verification?view=completeness': {
      ready: d.completeness && d.completeness.prerequisite_met,
      done: d.traceability && d.traceability.prerequisite_met,
      records: !!(d.completeness?.runs.length || d.completeness?.baselines.length),
      blockedBy: '/verification',
    },
    '/traceability': {
      ready: d.traceability && d.traceability.prerequisite_met,
      done: d.diagrams && d.diagrams.prerequisite_met,
      records: !!d.traceability?.baselines.length,
      blockedBy: '/verification?view=completeness',
      alwaysOpen: true,
    },
    '/system-diagram': {
      ready: d.diagrams && d.diagrams.prerequisite_met,
      done:
        d.diagrams &&
        d.diagrams.prerequisite_met &&
        (!!finalBaseline || approvedDiagramTypes(d.diagrams) === DIAGRAM_TYPES),
      records: !!d.diagrams?.diagrams.length,
      blockedBy: '/traceability',
      alwaysOpen: true,
    },
    '/final-engineering-package': {
      ready:
        d.diagrams &&
        d.diagrams.prerequisite_met &&
        (!!finalBaseline || approvedDiagramTypes(d.diagrams) === DIAGRAM_TYPES),
      done:
        d.diagrams &&
        !!finalBaseline &&
        d.diagrams.packages.some((p) => p.generation_status === 'COMPLETED'),
      records: !!(d.diagrams?.final_baselines.length || d.diagrams?.packages.length),
      blockedBy: '/system-diagram',
    },
  };
}

/** Pure status rules. Never changes or approves an engineering record. */
export function stageStatuses(hasProject: boolean, data: ProgressData): StageStatus[] {
  if (!hasProject)
    return stageGuides.map(({ path }, index) => ({
      path,
      state: index === 0 ? 'current' : 'locked',
      blockedBy: index === 0 ? undefined : '/requirements',
      hasRecords: false,
    }));
  const all = facts(data);
  let currentFound = false;
  return stageGuides.map(({ path }) => {
    const f = all[path];
    const status = (state: StageState): StageStatus => ({
      path,
      state,
      hasRecords: f.records,
      blockedBy: state === 'locked' || state === 'outdated' ? f.blockedBy : undefined,
    });
    if (f.ready === null || (f.ready && f.done === null)) return status('unknown');
    if (f.ready && f.done) return status('done');
    if (!f.ready) {
      // Records that lost their approved inputs stay visible with a warning.
      if (f.records) return status('outdated');
      return status(f.alwaysOpen ? 'open' : 'locked');
    }
    if (f.optional) return status('optional');
    if (currentFound) return status('open');
    currentFound = true;
    return status('current');
  });
}

export interface NextStep extends StageGuide {
  detail: string;
}
/** The first stage that can be worked on now, or `null` when everything is finished. */
export function nextStep(statuses: StageStatus[], data: ProgressData): NextStep | null {
  const current = statuses.find((s) => s.state === 'current');
  const guide = current && guideFor(current.path);
  if (!guide) return null;
  return { ...guide, detail: detailFor(guide, data) };
}
function detailFor(guide: StageGuide, d: ProgressData): string {
  const { path, finish } = guide;
  if (path === '/engineering-requirements' && d.requirements) {
    const waiting = pending(d.requirements);
    if (!d.requirements.requirements.length)
      return 'There are no requirements yet. Let AI draft them from your text, or add them yourself.';
    if (waiting)
      return `${waiting} ${waiting === 1 ? 'requirement needs' : 'requirements need'} your decision.`;
    return 'Approve at least one requirement to continue.';
  }
  if (path === '/architecture-comparison' && d.comparison?.workspace.selections.length)
    return 'Your inputs changed after the last selection. Compare again and confirm your choice.';
  if (path === '/system-diagram' && d.diagrams)
    return `${approvedDiagramTypes(d.diagrams)} of ${DIAGRAM_TYPES} diagram types are approved.`;
  return `To finish: ${finish.charAt(0).toLowerCase()}${finish.slice(1)}.`;
}
