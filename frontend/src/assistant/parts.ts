import { assistantApi } from '../api/assistant';
import { componentsApi } from '../api/components';
import { selectionApi } from '../api/selection';
import { verificationApi } from '../api/verification';
import { parameterText, type ComponentsWorkspace } from '../types/components';
import type { SelectionWorkspace } from '../types/selection';
import { plain } from '../utils/format';
import { draftNotes, noteOf, ready, waitFor } from './open-points';
import {
  approvalText,
  done,
  draft,
  stop,
  type Context,
  type ReviewItem,
  type Runner,
} from './types';

/** Two confirmed parts give a real choice without many paid AI requests. */
const WANTED = 2;
const running = ['QUEUED', 'SEARCHING', 'FETCHING', 'EXTRACTING', 'EVALUATING'];
const noSearch = ['MANUAL_URLS', 'NOT_CONFIGURED', 'UNKNOWN'];
const confirmed = (w: ComponentsWorkspace, componentId: string) =>
  w.components.find((c) => c.id === componentId)?.identity_status === 'IDENTITY_CONFIRMED';
const partName = (w: ComponentsWorkspace, id: string) => {
  const c = w.components.find((v) => v.id === id);
  return c ? `${c.manufacturer} ${c.manufacturer_part_number}` : id;
};
const usableFor = (w: ComponentsWorkspace, blockId: string) =>
  w.candidates.filter(
    (c) =>
      c.functional_block_id === blockId && c.status !== 'REJECTED' && confirmed(w, c.component_id),
  );
/** A function inside another block does not need its own part. */
const needsPart = (w: ComponentsWorkspace) =>
  w.blocks.filter((b) => !b.integrated_into && b.integration !== 'INTEGRATED');

const finished = (p: string) =>
  waitFor(async () => {
    const w = await componentsApi.load(p);
    return w.sessions.some((s) => running.includes(s.status)) ? null : w;
  }, 6);

/** Finds parts for one block. A part number from the AI counts only after the app finds it in an
 * official document. Returns reasons when nothing was confirmed. */
async function findParts(context: Context, w: ComponentsWorkspace, blockId: string) {
  const { projectId: p, say } = context;
  const block = w.blocks.find((b) => b.id === blockId)!;
  const problems: string[] = [];
  let current = w;
  let plan = w.plans
    .filter(
      (v) =>
        v.functional_block_id === blockId &&
        v.functional_baseline_id === w.functional_baseline_id &&
        v.power_baseline_id === w.power_baseline_id,
    )
    .at(-1);
  if (!plan) {
    await componentsApi.mutate(p, 'component-search-plans', {
      functional_block_id: blockId,
      preferred_manufacturers: [],
      excluded_manufacturers: [],
      maximum_candidates: 5,
      extra_constraints: [],
    });
    current = await componentsApi.load(p);
    plan = current.plans.filter((v) => v.functional_block_id === blockId).at(-1);
  }
  if (plan && !noSearch.includes(w.search_provider)) {
    say(`Searching official websites: ${block.name}`);
    await componentsApi.mutate(p, 'component-research', { plan_id: plan.id });
    current = await finished(p);
  }
  if (usableFor(current, blockId).length < WANTED) {
    say(`Asking the AI for real parts: ${block.name}`);
    const answer = await assistantApi.parts(p, blockId);
    answer.refused.forEach((r) => problems.push(`${r.part}: ${r.why}`));
    for (const { component } of answer.parts) {
      if (usableFor(current, blockId).length >= WANTED) break;
      say(`Checking the official document of ${component.manufacturer_part_number}`);
      await componentsApi.mutate(p, 'components/import', {
        functional_block_id: blockId,
        component,
      });
      current = await finished(p);
    }
  }
  return { current, problems };
}

const candidates: Runner = {
  path: '/components',
  async prepare(context) {
    const { projectId: p, tried } = context;
    if ((await selectionApi.load(p)).prerequisite_met) return done;
    let w = await componentsApi.load(p);
    if (w.sessions.some((s) => running.includes(s.status))) w = await finished(p);
    const problems: string[] = [];
    for (const block of needsPart(w)) {
      if (usableFor(w, block.id).length || tried.has(block.id)) continue;
      tried.add(block.id);
      try {
        const found = await findParts(context, w, block.id);
        w = found.current;
        if (!usableFor(w, block.id).length) problems.push(...found.problems);
      } catch (cause) {
        // One block without a part must not lose the parts already found for the others.
        problems.push(
          `${block.name}: ${cause instanceof Error ? cause.message : 'the search failed'}`,
        );
        w = await finished(p);
      }
    }
    const open = w.candidates.filter((c) => c.status !== 'REJECTED');
    const items: ReviewItem[] = open.map((c) => {
      const component = w.components.find((v) => v.id === c.component_id);
      const values = w.parameters
        .filter((v) => v.component_id === c.component_id && v.review_status !== 'REJECTED')
        .map((v) =>
          `${plain(v.parameter)}: ${parameterText(v.value)} ${v.unit === 'none' ? '' : v.unit}`.trim(),
        );
      const known = confirmed(w, c.component_id);
      return {
        id: c.id,
        title: `${partName(w, c.component_id)} for ${w.blocks.find((b) => b.id === c.functional_block_id)?.name || 'a block'}`,
        detail: [
          component?.description,
          values.length ? `From the document: ${values.join(' · ')}` : 'No values found yet',
        ]
          .filter(Boolean)
          .join(' '),
        tag: known ? 'Found in an official document' : undefined,
        blocked: known
          ? undefined
          : 'The app could not find this exact part number in an official document.',
      };
    });
    const without = needsPart(w).filter((b) => !usableFor(w, b.id).length);
    if (!items.some((i) => !i.blocked))
      return stop(
        `The AI found no part that the app can confirm. ${problems.slice(0, 3).join(' ')} You can add a part here with “Manual Import” and its official datasheet link.`,
      );
    return draft({
      title: 'Check the parts',
      intro:
        'The AI proposed these parts. The app then looked for each exact part number in an official document.',
      mode: 'check',
      items,
      preset: items.filter((i) => !i.blocked).map((i) => i.id),
      unticked: 'Parts that are not ticked are rejected.',
      facts: [
        ...without.map((b) => `No confirmed part yet: ${b.name}`),
        ...problems.slice(0, 4).map((v) => `Search problem: ${v}`),
      ],
      confirm: 'Approve parts',
      async save(accepted, actor, tell) {
        const text = approvalText(actor);
        for (const c of open) {
          const keep = accepted.has(c.id);
          const status = keep ? 'REVIEWED' : 'REJECTED';
          if (keep)
            for (const v of w.parameters.filter(
              (v) => v.component_id === c.component_id && v.review_status === 'PENDING_REVIEW',
            )) {
              const latest = (await componentsApi.load(p)).parameters.find((x) => x.id === v.id);
              if (latest?.review_status === 'PENDING_REVIEW')
                await componentsApi.mutate(
                  p,
                  `component-parameters/${encodeURIComponent(v.id)}/review`,
                  { expected_revision: latest.revision, status: 'REVIEWED', rationale: text },
                );
            }
          if (c.status !== status)
            await componentsApi.mutate(
              p,
              `component-candidates/${encodeURIComponent(c.id)}/review`,
              { expected_revision: c.revision, status, rationale: text },
            );
        }
        tell('Comparing the parts with your requirements');
        for (const c of open.filter((v) => accepted.has(v.id)))
          await componentsApi.mutate(
            p,
            `components/${encodeURIComponent(c.component_id)}/evaluate`,
            { functional_block_id: c.functional_block_id },
          );
        const fresh = await componentsApi.load(p);
        await componentsApi.mutate(p, 'component-candidate-baselines', {
          expected_fingerprint: fresh.fingerprint,
          rationale: text,
        });
      },
    });
  },
};

const live = (w: SelectionWorkspace) =>
  w.selections.filter((s) => !s.deleted && !['REJECTED', 'SUPERSEDED'].includes(s.input.status));
async function record(p: string, kind: string, input: unknown, actor: string) {
  const { fingerprint } = await selectionApi.load(p);
  return (await selectionApi.mutate(p, `records/${kind}`, {
    input,
    expected_revision: null,
    expected_fingerprint: fingerprint,
    actor,
  })) as { id: string };
}
const selection: Runner = {
  path: '/component-selection',
  async prepare({ projectId: p, say }) {
    if ((await verificationApi.load(p)).prerequisite_met) return done;
    let w = await selectionApi.load(p);
    const covered = (blockId: string) =>
      w.allocations.some(
        (a) =>
          !a.deleted &&
          a.input.block_id === blockId &&
          live(w).some((s) => s.id === a.input.selection_id),
      );
    const reviewed = (blockId: string) =>
      usableFor(w.candidates, blockId).filter((c) => c.status === 'REVIEWED');
    const choose = needsPart(w.candidates).filter(
      (b) => !covered(b.id) && reviewed(b.id).length > 0,
    );
    if (choose.length) {
      const items: ReviewItem[] = [];
      const preset: string[] = [];
      const facts: string[] = [];
      const ranked = await componentsApi.comparison(p);
      for (const block of choose) {
        const options = reviewed(block.id);
        let advised: string | undefined;
        if (options.length > 1) {
          say(`Asking the AI which part fits better: ${block.name}`);
          try {
            await componentsApi.mutate(p, 'component-recommendations/generate', {
              functional_block_id: block.id,
            });
            const fresh = await componentsApi.load(p);
            const advice = fresh.recommendations
              .filter((r) => r.functional_block_id === block.id && r.status !== 'STALE')
              .at(-1);
            advised = advice?.recommended_component_ids[0];
            if (advice) facts.push(`${block.name}: ${advice.rationale}`);
          } catch (cause) {
            facts.push(
              `${block.name}: no AI advice (${cause instanceof Error ? cause.message : 'unknown problem'})`,
            );
          }
        }
        const best = ranked.find((r) => options.some((o) => o.component_id === r.component_id));
        const chosen = advised || best?.component_id || options[0].component_id;
        for (const option of options) {
          const id = `${block.id}|${option.component_id}`;
          const evaluation = w.candidates.evaluations
            .filter(
              (e) => e.component_id === option.component_id && e.functional_block_id === block.id,
            )
            .at(-1);
          items.push({
            id,
            group: block.name,
            title: partName(w.candidates, option.component_id),
            detail: evaluation ? `Rule check: ${plain(evaluation.suitability)}` : undefined,
            tag: option.component_id === advised ? 'AI recommends this' : undefined,
          });
          if (option.component_id === chosen) preset.push(id);
        }
      }
      return draft({
        title: 'Choose the final parts',
        intro: 'The AI prepared one part for each block. Change a choice if you want another part.',
        mode: 'choice',
        items,
        preset,
        facts,
        confirm: 'Approve these parts',
        async save(accepted, actor) {
          const text = approvalText(actor);
          for (const id of accepted) {
            const [blockId, componentId] = id.split('|');
            w = await selectionApi.load(p);
            const evidence = w.candidates.parameters
              .filter((v) => v.component_id === componentId && v.review_status === 'REVIEWED')
              .map((v) => v.evidence.id)
              .slice(0, 60);
            const advisedNow = w.candidates.recommendations.some(
              (r) => r.status !== 'STALE' && r.recommended_component_ids.includes(componentId),
            );
            // One part can serve two blocks. It is selected once and linked twice.
            const existing = live(w).find((s) => s.input.component_id === componentId);
            const selectionId =
              existing?.id ||
              (
                await record(
                  p,
                  'selections',
                  {
                    component_id: componentId,
                    status: 'SELECTED',
                    role: 'PRIMARY',
                    origin: advisedNow ? 'AI_RECOMMENDATION_ACCEPTED' : 'ENGINEER_SELECTED',
                    quantity: 1,
                    rationale: text,
                    evidence_ids: evidence,
                    acknowledged_unknowns: true,
                    reference_designators: [],
                  },
                  actor,
                )
              ).id;
            await record(
              p,
              'allocations',
              {
                selection_id: selectionId,
                block_id: blockId,
                allocation_type: 'PRIMARY',
                status: evidence.length ? 'IMPLEMENTED' : 'PARTIALLY_IMPLEMENTED',
                capability_description: `Main part for ${w.candidates.blocks.find((b) => b.id === blockId)?.name || blockId}`,
                rationale: text,
                evidence_ids: evidence,
              },
              actor,
            );
          }
        },
      });
    }
    if (!live(w).length)
      return stop('No part is selected yet. Go back to “Candidate parts” and approve a part.');
    say('Checking the selected parts');
    await selectionApi.mutate(p, 'validate');
    w = await selectionApi.load(p);
    const blocking = w.validation.issues.filter((i) => i.blocking && !i.exception_id);
    const fixed = blocking.filter((i) => !i.waivable);
    if (fixed.length)
      return stop(
        `${fixed.length} problems must be corrected here first: ${fixed
          .slice(0, 3)
          .map((i) => i.description)
          .join(' ')}`,
      );
    const blockName = (id: string) => w.candidates.blocks.find((b) => b.id === id)?.name || id;
    const items = blocking.length
      ? await draftNotes(
          p,
          'Part selection',
          blocking.map((i) => ({
            key: i.key,
            title: [
              i.component_ids.map((id) => partName(w.candidates, id)).join(', ') ||
                i.block_ids.map(blockName).join(', '),
              i.description,
            ]
              .filter(Boolean)
              .join(': '),
            detail: plain(i.issue_type),
            tag: i.severity === 'CRITICAL' ? 'Critical' : undefined,
            careful: i.severity === 'CRITICAL',
          })),
          say,
        )
      : [];
    return draft({
      title: items.length ? `Decide ${items.length} open points` : 'Approve the part list',
      intro: items.length
        ? 'The checks found missing data. The AI wrote a reason, the risk and the next action for each point.'
        : 'The checks found no blocking problem.',
      mode: 'check',
      items,
      preset: ready(items),
      allNeeded: true,
      unticked: 'Tick a point only if you accept its risk for now. It stays open in the record.',
      facts: live(w).map(
        (s) => `${partName(w.candidates, s.input.component_id)}, quantity ${s.input.quantity}`,
      ),
      confirm: 'Approve the part list',
      async save(accepted, actor) {
        for (const id of accepted) {
          const issue = blocking.find((i) => i.key === id)!;
          const note = noteOf(items, id);
          await record(
            p,
            'exceptions',
            {
              issue_key: issue.key,
              exception_type: 'ACCEPTED_FOR_PLANNING',
              requirement_ids: issue.requirement_ids,
              selection_id: issue.selection_id,
              technical_justification: note.justification,
              known_risk: note.known_risk,
              corrective_action: note.corrective_action,
            },
            actor,
          );
        }
        await selectionApi.mutate(p, 'validate');
        w = await selectionApi.load(p);
        // A new point can appear after a decision. The next check shows it.
        if (!w.validation.can_approve) return;
        await selectionApi.mutate(p, 'approve', {
          expected_fingerprint: w.fingerprint,
          rationale: approvalText(actor),
          actor,
          acknowledged: true,
        });
      },
    });
  },
};
export const partRunners = [candidates, selection];
