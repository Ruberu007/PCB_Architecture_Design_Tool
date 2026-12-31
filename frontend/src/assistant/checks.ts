import { completenessApi } from '../api/completeness';
import { diagramApi } from '../api/diagrams';
import { traceabilityApi } from '../api/traceability';
import { verificationApi } from '../api/verification';
import { diagramTypes, type DiagramWorkspace } from '../types/diagrams';
import { plain } from '../utils/format';
import type { VerificationResult } from '../types/verification';
import { draftNotes, easy, noteOf, ready, waitFor } from './open-points';
import { approvalText, done, draft, stop, type Runner } from './types';

const accept =
  'Tick a point only if you accept its risk for now. The result itself does not change: it stays open in the record.';

/** What the rules did not find, in one line. */
const missing = (result: VerificationResult) => {
  const list = [...new Set(result.checks.flatMap((c) => c.missing_information))];
  return list.length ? `Missing: ${easy(list.slice(0, 2).join('. '))}` : '';
};
const verification: Runner = {
  path: '/verification',
  async prepare({ projectId: p, say }) {
    if ((await completenessApi.load(p)).prerequisite_met) return done;
    let w = await verificationApi.load(p);
    const actor = 'AI assistant';
    if (w.plans.length < w.requirements.length) {
      say('Writing a check plan for each requirement');
      await verificationApi.mutate(p, 'plans/generate', {
        expected_fingerprint: w.fingerprint,
        actor,
      });
      w = await verificationApi.load(p);
    }
    const run = () =>
      w.runs.find((r) => r.status === 'COMPLETED' && r.fingerprint === w.fingerprint);
    if (!run()) {
      say('Checking each requirement against the evidence');
      await verificationApi.mutate(p, 'run', {
        expected_fingerprint: w.fingerprint,
        requirement_ids: [],
        affected_only: false,
      });
      w = await waitFor(async () => {
        const next = await verificationApi.load(p);
        return next.runs.some((r) => ['QUEUED', 'RUNNING'].includes(r.status)) ? null : next;
      }, 3);
      if (!run()) return stop('The verification run did not finish. Open this page for details.');
    }
    const name = (id: string) => w.requirements.find((r) => r.id === id)?.content.title || id;
    const results = w.results;
    const open = results.filter((r) => r.outcome !== 'PASS');
    const items = open.length
      ? await draftNotes(
          p,
          'Requirement verification',
          open.map((r) => ({
            key: r.id,
            title: `${name(r.requirement_id)}: ${plain(r.outcome)}`,
            detail: r.summary,
            shown: missing(r),
            tag: r.outcome === 'FAIL' ? 'Failed check' : undefined,
            careful: r.outcome === 'FAIL',
          })),
          say,
        )
      : [];
    return draft({
      title: items.length
        ? `Decide ${items.length} requirements without proof`
        : 'Approve the verification report',
      intro:
        'Rules in the app checked every requirement, not the AI. “Not verified” is normal before you have a prototype.',
      mode: 'check',
      items,
      preset: ready(items),
      allNeeded: true,
      unticked: accept,
      facts: [`${results.length - open.length} of ${results.length} requirements passed.`],
      confirm: 'Approve the report',
      async save(accepted, person) {
        for (const r of results) {
          const note = r.outcome === 'PASS' ? null : noteOf(items, r.id);
          if (note && !accepted.has(r.id)) continue;
          w = await verificationApi.load(p);
          await verificationApi.mutate(p, 'review', {
            input: {
              verification_id: r.id,
              issue_id: null,
              requirement_ids: [r.requirement_id],
              action: note ? 'EXCEPTION' : 'REVIEWED',
              rationale: note?.justification || approvalText(person),
              known_risk: note?.known_risk || null,
              corrective_action: note?.corrective_action || null,
            },
            expected_revision: null,
            expected_fingerprint: w.fingerprint,
            actor: person,
          });
        }
        w = await verificationApi.load(p);
        await verificationApi.mutate(p, 'approve', {
          run_id: run()!.id,
          expected_fingerprint: w.fingerprint,
          expected_review_stamp: w.review_stamp,
          actor: person,
          rationale: approvalText(person),
          acknowledged: true,
        });
      },
    });
  },
};

const completeness: Runner = {
  path: '/verification?view=completeness',
  async prepare({ projectId: p, say }) {
    if ((await traceabilityApi.load(p)).prerequisite_met) return done;
    let w = await completenessApi.load(p);
    const run = () => w.runs.at(-1);
    const current = () =>
      run()?.status === 'COMPLETED' && run()?.fingerprint === w.fingerprint ? run() : undefined;
    if (!current()) {
      say('Looking for missing hardware');
      await completenessApi.mutate(p, 'analyze', {
        expected_fingerprint: w.fingerprint,
        affected_only: false,
      });
      w = await completenessApi.load(p);
      if (!current()) return stop('The hardware check did not finish. Open this page for details.');
    }
    const open = w.findings.filter(
      (f) =>
        !['CONFIRMED_BY_ENGINEER', 'REJECTED_BY_ENGINEER'].includes(f.review_status) ||
        !['RESOLVED', 'NOT_APPLICABLE', 'ACCEPTED_RISK'].includes(f.resolution_status),
    );
    const items = open.length
      ? await draftNotes(
          p,
          'Missing hardware check',
          open.map((f) => ({
            key: f.id,
            title: `${f.title}: ${plain(f.finding_type).toLowerCase()}`,
            detail: `${f.description} ${f.investigation}`,
            tag: f.severity === 'CRITICAL' ? 'Critical' : undefined,
            careful: f.severity === 'CRITICAL',
          })),
          say,
        )
      : [];
    return draft({
      title: items.length
        ? `Decide ${items.length} hardware findings`
        : 'Approve the hardware check',
      intro: 'The app looked for functions that no part covers, for example protection or a clock.',
      mode: 'check',
      items,
      preset: ready(items),
      allNeeded: true,
      unticked: accept,
      confirm: 'Approve the hardware check',
      async save(accepted, actor) {
        const send = async (path: string, input: unknown) => {
          w = await completenessApi.load(p);
          await completenessApi.mutate(p, path, {
            input,
            actor,
            expected_fingerprint: w.fingerprint,
            expected_review_stamp: w.review_stamp,
          });
        };
        for (const id of accepted) {
          const note = noteOf(items, id);
          await send(`findings/${encodeURIComponent(id)}/review`, {
            decision: 'CONFIRMED_BY_ENGINEER',
            rationale: note.justification,
            evidence_ids: [],
            accept_risk: true,
            known_risk: note.known_risk,
            corrective_action: note.corrective_action,
          });
        }
        await send('approve', {
          run_id: run()!.id,
          rationale: approvalText(actor),
          acknowledged: true,
        });
      },
    });
  },
};

const traceability: Runner = {
  path: '/traceability',
  async prepare({ projectId: p, say }) {
    if ((await diagramApi.load(p)).prerequisite_met) return done;
    say('Following each requirement to its block, part and check');
    let w = await traceabilityApi.load(p);
    if (!w.prerequisite_met) return stop(w.prerequisite_message);
    const title = (id: string) =>
      w.assessment.matrix.find((r) => r.requirement_id === id)?.requirement_title || id;
    const open = w.assessment.issues.filter(
      (i) => !['ACCEPTED_RISK', 'NOT_APPLICABLE', 'RESOLVED'].includes(i.status),
    );
    const items = open.length
      ? await draftNotes(
          p,
          'Traceability',
          open.map((i) => ({
            key: i.id,
            title: [i.related_requirement_ids.map(title).join(', '), i.description]
              .filter(Boolean)
              .join(': '),
            detail: i.recommended_action,
            shown: '',
            tag: i.severity === 'CRITICAL' ? 'Critical' : undefined,
            careful: i.severity === 'CRITICAL',
          })),
          say,
        )
      : [];
    const c = w.assessment.coverage;
    return draft({
      title: items.length ? `Decide ${items.length} open links` : 'Approve traceability',
      intro: 'Each requirement should lead to a block, a part and a check.',
      mode: 'check',
      items,
      preset: ready(items),
      allNeeded: true,
      unticked: accept,
      facts: [`${c.with_implementation} of ${c.approved_requirements} requirements have a part.`],
      confirm: 'Approve traceability',
      async save(accepted, actor) {
        const send = async (path: string, input: unknown) => {
          w = await traceabilityApi.load(p);
          await traceabilityApi.mutate(p, path, {
            input,
            actor,
            expected_fingerprint: w.fingerprint,
            expected_review_stamp: w.review_stamp,
            expected_revision: null,
          });
        };
        for (const id of accepted) {
          const note = noteOf(items, id);
          await send('issues/review', {
            issue_id: id,
            status: 'ACCEPTED_RISK',
            rationale: note.justification,
            known_risk: note.known_risk,
            corrective_action: note.corrective_action,
          });
        }
        await send('approve', { rationale: approvalText(actor), acknowledged: true });
      },
    });
  },
};

const send = async (
  p: string,
  path: string,
  input: unknown,
  actor: string,
  expected_revision: number | null = null,
) => {
  const { fingerprint } = await diagramApi.load(p);
  return diagramApi.mutate(p, path, {
    actor,
    expected_fingerprint: fingerprint,
    expected_revision,
    input,
  });
};
const decision = (actor: string) => ({
  decision: 'ACCEPT_WITH_EXCEPTIONS',
  rationale: approvalText(actor),
  acknowledge_boundaries: true,
});
const isFinal = (w: DiagramWorkspace) =>
  w.final_baselines.some((b) =>
    ['APPROVED', 'APPROVED_WITH_EXCEPTIONS'].includes(String(b.approval_status)),
  );
const diagrams: Runner = {
  path: '/system-diagram',
  async prepare({ projectId: p, say }) {
    let w = await diagramApi.load(p);
    if (!w.prerequisite_met) return stop(w.message);
    if (isFinal(w)) return done;
    const latest = (type: string) => {
      const all = w.diagrams.filter((d) => d.diagram_type === type);
      return all.find((d) => d.lifecycle_status !== 'STALE') || all.at(-1);
    };
    for (const type of diagramTypes) {
      const existing = latest(type);
      if (existing && existing.lifecycle_status !== 'STALE') continue;
      say(`Drawing: ${plain(type)}`);
      await send(
        p,
        'diagrams/generate',
        { diagram_type: type, diagram_id: existing?.id || null },
        'AI assistant',
        existing?.revision ?? null,
      );
      w = await diagramApi.load(p);
    }
    const waiting = diagramTypes
      .map((type) => latest(type)!)
      .filter((d) => d.lifecycle_status !== 'APPROVED');
    if (!waiting.length) return done;
    const items = waiting.map((d) => ({
      id: d.id,
      title: plain(d.diagram_type),
      detail: `${d.nodes.length} boxes and ${d.edges.length} connections`,
    }));
    return draft({
      title: `Check ${items.length} diagrams`,
      intro: 'The app drew these from the data you approved. Open “System diagrams” to see them.',
      mode: 'check',
      items,
      preset: items.map((i) => i.id),
      allNeeded: true,
      unticked: 'The final package needs all five diagrams.',
      confirm: 'Approve diagrams',
      async save(accepted, actor) {
        for (const d of waiting.filter((v) => accepted.has(v.id))) {
          await diagramApi.mutate(p, `diagrams/${encodeURIComponent(d.id)}/validate`, {});
          for (const step of ['review', 'approve'])
            await send(
              p,
              `diagrams/${encodeURIComponent(d.id)}/${step}`,
              decision(actor),
              actor,
              d.revision,
            );
        }
      },
    });
  },
};
const finalPackage: Runner = {
  path: '/final-engineering-package',
  async prepare({ projectId: p }) {
    const w = await diagramApi.load(p);
    const complete = w.packages.some((v) => v.generation_status === 'COMPLETED');
    if (isFinal(w) && complete) return done;
    return draft({
      title: 'Create the final package',
      intro:
        'All stages are approved. The app now writes the report, the diagrams and the project data.',
      mode: 'check',
      items: [],
      preset: [],
      facts: [
        `${w.issues.length} open points are listed in the report.`,
        'Approved does not mean verified. Check the design with your team before the schematic and PCB layout.',
      ],
      confirm: 'Approve and create the package',
      async save(_, actor, say) {
        if (!isFinal(await diagramApi.load(p)))
          await send(p, 'architecture/finalize', decision(actor), actor);
        say('Writing the PDF, ZIP and JSON files');
        const { id } = (await send(p, 'engineering-package/generate', {}, actor)) as { id: string };
        await waitFor(async () => {
          const state = (await diagramApi.load(p)).packages.find((v) => v.id === id);
          if (state?.generation_status === 'FAILED')
            throw new Error('The package could not be created. Please try again.');
          return state?.generation_status === 'COMPLETED' ? true : null;
        }, 4);
      },
    });
  },
};
export const checkRunners = [verification, completeness, traceability, diagrams, finalPackage];
