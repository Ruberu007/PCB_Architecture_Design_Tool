import { describe, expect, it } from 'vitest';
import { nextStep, stageGuides, stageStatuses, type ProgressData } from '../progress/stages';
import { pageHelp } from '../data/page-help';
import { workflowGroups } from '../routes/navigation';

const requirement = (review_status: string) => ({ review_status });
/** Only the fields the rules read. */
const make = (over: Record<string, unknown> = {}) =>
  ({
    requirements: { requirements: [] },
    comparison: { workspace: { architectures: [], selections: [] } },
    functional: { selection_current: false, blocks: [], baselines: [] },
    power: { prerequisite_met: false, architecture: null, baselines: [] },
    components: { prerequisite_met: false, candidates: [] },
    selection: { prerequisite_met: false, selections: [], baselines: [] },
    verification: { prerequisite_met: false, plans: [], runs: [] },
    completeness: { prerequisite_met: false, runs: [], baselines: [] },
    traceability: { prerequisite_met: false, baselines: [] },
    diagrams: { prerequisite_met: false, diagrams: [], final_baselines: [], packages: [] },
    ...over,
  }) as unknown as ProgressData;
const states = (data: ProgressData, hasProject = true) =>
  Object.fromEntries(stageStatuses(hasProject, data).map((s) => [s.path, s.state]));
const approved = { requirements: { requirements: [requirement('APPROVED')] } };

describe('stage progress rules', () => {
  it('covers every workflow page in the menu', () => {
    const workflow = workflowGroups
      .flatMap((g) => g.paths)
      .filter((p) => p !== '/' && !p.includes('settings'));
    expect(stageGuides.map((g) => g.path)).toEqual(workflow);
    expect(Object.keys(pageHelp).sort()).toEqual([...workflow].sort());
  });
  it('asks for a project first and locks the rest', () => {
    const statuses = stageStatuses(false, make());
    expect(statuses[0].state).toBe('current');
    expect(statuses.slice(1).every((s) => s.state === 'locked')).toBe(true);
    expect(nextStep(statuses, make())?.path).toBe('/requirements');
  });
  it('needs a decision on every requirement before the stage is done', () => {
    const waiting = make({
      requirements: { requirements: [requirement('APPROVED'), requirement('PENDING_REVIEW')] },
    });
    expect(states(waiting)['/engineering-requirements']).toBe('current');
    expect(nextStep(stageStatuses(true, waiting), waiting)?.detail).toBe(
      '1 requirement needs your decision.',
    );
    const rejectedOnly = make({ requirements: { requirements: [requirement('REJECTED')] } });
    expect(states(rejectedOnly)['/engineering-requirements']).toBe('current');
    expect(states(rejectedOnly)['/architecture-comparison']).toBe('locked');
    expect(states(make(approved))['/engineering-requirements']).toBe('done');
  });
  it('keeps manufacturer references optional and moves on to the comparison', () => {
    const s = states(make(approved));
    expect(s['/reference-architectures']).toBe('optional');
    expect(s['/architecture-comparison']).toBe('current');
    expect(s['/functional-blocks']).toBe('locked');
  });
  it('shows records whose inputs changed as outdated instead of hiding them', () => {
    const data = make({
      ...approved,
      functional: { selection_current: false, blocks: [{}], baselines: [] },
    });
    const status = stageStatuses(true, data).find((s) => s.path === '/functional-blocks')!;
    expect(status).toMatchObject({
      state: 'outdated',
      hasRecords: true,
      blockedBy: '/architecture-comparison',
    });
    expect(states(data)['/architecture-comparison']).toBe('current');
  });
  it('never treats data that failed to load as locked, empty or done', () => {
    const s = states(make({ ...approved, power: null, requirements: null }));
    expect(s['/engineering-requirements']).toBe('unknown');
    expect(s['/architecture-comparison']).toBe('unknown');
    expect(s['/power-architecture']).toBe('unknown');
  });
  it('finishes only with a current final baseline and a completed package', () => {
    const met = { prerequisite_met: true };
    const upstream = {
      ...approved,
      functional: { selection_current: true, blocks: [], baselines: [] },
      power: { ...met, architecture: {}, baselines: [] },
      components: { ...met, candidates: [] },
      selection: { ...met, selections: [], baselines: [] },
      verification: { ...met, plans: [], runs: [] },
      completeness: { ...met, runs: [], baselines: [] },
      traceability: { ...met, baselines: [] },
    };
    const types = ['A', 'B', 'C', 'D', 'E'].map((diagram_type) => ({
      diagram_type,
      lifecycle_status: 'APPROVED',
    }));
    const diagrams = { ...met, diagrams: types, final_baselines: [], packages: [] };
    const four = make({ ...upstream, diagrams: { ...diagrams, diagrams: types.slice(1) } });
    expect(states(four)['/system-diagram']).toBe('current');
    expect(states(four)['/final-engineering-package']).toBe('locked');
    const ready = make({ ...upstream, diagrams });
    expect(states(ready)['/final-engineering-package']).toBe('current');
    const packages = [{ generation_status: 'COMPLETED' }];
    const stale = make({
      ...upstream,
      diagrams: { ...diagrams, packages, final_baselines: [{ approval_status: 'STALE' }] },
    });
    expect(states(stale)['/final-engineering-package']).toBe('current');
    const finished = make({
      ...upstream,
      diagrams: { ...diagrams, packages, final_baselines: [{ approval_status: 'APPROVED' }] },
    });
    expect(nextStep(stageStatuses(true, finished), finished)).toBeNull();
    expect(states(finished)['/final-engineering-package']).toBe('done');
  });
});
