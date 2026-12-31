import { comparisonApi } from '../api/comparison';
import { componentsApi } from '../api/components';
import { functionalApi } from '../api/functional';
import { powerApi } from '../api/power';
import { projectsApi } from '../api/projects';
import { requirementsApi } from '../api/requirements';
import { formatRequirementTarget } from '../types/requirements';
import { display, type Json, type PowerRecord } from '../types/power';
import { plain } from '../utils/format';
import { draftNotes, easy, noteOf, ready } from './open-points';
import { approvalText, done, draft, stop, type ReviewItem, type Runner } from './types';

const message = (cause: unknown) => (cause instanceof Error ? cause.message : 'Unknown problem');

const requirements: Runner = {
  path: '/engineering-requirements',
  async prepare({ projectId: p, say }) {
    let w = await requirementsApi.list(p);
    if (!w.requirements.length) {
      const project = await projectsApi.get(p);
      if (!project.natural_language_requirements.trim())
        return stop('Write what your product must do first. Then start the AI again.');
      say('Reading your product description and writing the requirements');
      w = await requirementsApi.analyze(p, project.natural_language_requirements);
      if (!w.requirements.length)
        return stop('The AI found no requirements in your text. Add more details, then try again.');
    }
    const waiting = w.requirements.filter(
      (r) => !['APPROVED', 'REJECTED'].includes(r.review_status),
    );
    if (!waiting.length)
      return w.requirements.some((r) => r.review_status === 'APPROVED')
        ? done
        : stop('Every requirement was rejected. Approve or add at least one requirement.');
    const items = waiting.map((r) => {
      const target = formatRequirementTarget(r.content);
      const open = r.content.priority === 'UNRESOLVED';
      return {
        id: r.id,
        title: r.content.title,
        detail: [
          r.content.description,
          target && `Target: ${target}${r.content.unit ? ` ${r.content.unit}` : ''}`,
          `Priority: ${open ? 'Medium (your text does not say)' : plain(r.content.priority)}`,
        ]
          .filter(Boolean)
          .join(' · '),
        tag: r.origin === 'AI_INFERRED' ? 'AI added this' : undefined,
      };
    });
    const questions = [...w.missing_information, ...w.ambiguities].filter(
      (i) => i.status === 'OPEN',
    );
    return draft({
      title: `Check ${waiting.length} requirements`,
      intro: 'The AI wrote these from your text. All later stages use only what you approve.',
      mode: 'check',
      items,
      preset: ready(items),
      unticked: 'Requirements that are not ticked are rejected.',
      facts: [
        ...w.conflicts.map(
          (c) => `Possible conflict (${c.requirement_ids.join(', ')}): ${c.reason}`,
        ),
        ...questions.slice(0, 5).map((q) => `Open question: ${q.question}`),
        ...(questions.length > 5
          ? [`${questions.length - 5} more open questions are in the requirement list.`]
          : []),
      ],
      confirm: 'Approve requirements',
      async save(accepted) {
        let current = w;
        for (const { id } of waiting) {
          const latest = () => current.requirements.find((r) => r.id === id)!;
          if (accepted.has(id) && latest().content.priority === 'UNRESOLVED')
            current = await requirementsApi.edit(p, latest(), {
              ...latest().content,
              priority: 'MEDIUM',
            });
          current = await requirementsApi.review(
            p,
            latest(),
            accepted.has(id) ? 'APPROVED' : 'REJECTED',
          );
        }
      },
    });
  },
};

const architecture: Runner = {
  path: '/architecture-comparison',
  async prepare({ projectId: p, say }) {
    if ((await functionalApi.load(p)).selection_current) return done;
    let data = await comparisonApi.load(p);
    const usable = () =>
      data.workspace.architectures.filter((a) => !['REJECTED', 'SUPERSEDED'].includes(a.status));
    for (let i = usable().length; i < 2; i += 1) {
      say(`Designing architecture ${i + 1} of 2`);
      await comparisonApi.generate(p);
      data = await comparisonApi.load(p);
    }
    const ids = usable()
      .slice(-4)
      .map((a) => a.id);
    const same = (list: string[]) =>
      list.length === ids.length && list.every((id) => ids.includes(id));
    const session = () => data.workspace.comparisons.filter((c) => same(c.architecture_ids)).at(-1);
    say('Comparing the architectures');
    if (!session()) {
      await comparisonApi.compare(p, 'AI comparison', ids);
      data = await comparisonApi.load(p);
    }
    const currentRun = () => {
      const run = session()?.evaluations.at(-1);
      return run?.status === 'CURRENT' ? run : null;
    };
    if (!currentRun()) {
      await comparisonApi.evaluate(p, session()!.id);
      data = await comparisonApi.load(p);
    }
    const advice = () =>
      session()?.recommendations.find((r) => r.evaluation_id === currentRun()?.id);
    let problem = '';
    if (!advice()) {
      say('Asking the AI which one fits better');
      try {
        await comparisonApi.analyze(p, session()!.id);
        data = await comparisonApi.load(p);
      } catch (cause) {
        problem = message(cause);
      }
    }
    const comparison = session()!;
    const run = currentRun();
    if (!run) return stop('The comparison changed while it was running. Start the AI again.');
    const result = (id: string) => run.results.find((r) => r.architecture_id === id);
    const best = [...run.results].sort(
      (a, b) =>
        (b.weighted_score ?? b.known_contribution) - (a.weighted_score ?? a.known_contribution),
    )[0];
    const recommended = advice()?.recommended_architecture_ids[0];
    const items: ReviewItem[] = usable()
      .filter((a) => ids.includes(a.id))
      .map((a) => ({
        id: a.id,
        group: 'Architecture',
        title: a.name,
        detail: `${a.description} Functions: ${a.capabilities.map((c) => c.name).join(', ')}.`,
        tag: a.id === recommended ? 'AI recommends this' : undefined,
      }));
    return draft({
      title: 'Choose the architecture',
      intro: 'The AI designed and compared these options. All later stages use your choice.',
      mode: 'choice',
      items,
      preset: [recommended || best?.architecture_id || items[0].id],
      facts: [
        ...(advice() ? [advice()!.rationale] : []),
        ...(!recommended
          ? ['The AI did not name a clear winner. The option with the best rule score is chosen.']
          : []),
        ...(problem ? [`The AI comparison text is missing: ${problem}`] : []),
      ],
      confirm: 'Approve this architecture',
      async save(accepted, actor) {
        const id = [...accepted][0];
        const fresh = await comparisonApi.load(p);
        await comparisonApi.select(p, id, {
          comparison_id: comparison.id,
          evaluation_id: run.id,
          expected_fingerprint: fresh.workspace.fingerprint,
          rationale: approvalText(actor),
          acknowledged: true,
          known_risks: fresh.workspace.risks
            .filter(
              (r) => r.architecture_id === id && !['DISMISSED', 'MITIGATED'].includes(r.status),
            )
            .map((r) => r.description),
          unverified_requirements:
            result(id)
              ?.coverage.filter((c) => c.mandatory && c.missing_capability)
              .map((c) => c.requirement_id) || [],
        });
      },
    });
  },
};

const closed = ['REJECTED', 'SUPERSEDED'];
const blocks: Runner = {
  path: '/functional-blocks',
  async prepare({ projectId: p, say }) {
    if ((await powerApi.load(p)).prerequisite_met) return done;
    let w = await functionalApi.load(p);
    const active = () => w.blocks.filter((b) => !closed.includes(b.status));
    if (!active().length) {
      say('Splitting the product into functional blocks');
      await functionalApi.generate(p, true);
      w = await functionalApi.load(p);
    }
    const items: ReviewItem[] = active().map((b) => ({
      id: b.id,
      title: b.name,
      detail: b.description,
      tag: b.necessity === 'REQUIRED' ? undefined : plain(b.necessity),
    }));
    if (!items.length) return stop('There are no functional blocks. Start the AI again.');
    const links = [...w.dependencies, ...w.interfaces].filter((l) => !closed.includes(l.status));
    // Reviewing the blocks is what happens here, so that point is not repeated as a fact.
    const open = w.issues.filter(
      (i) => i.status === 'OPEN' && !/requires engineer review/.test(i.description),
    );
    return draft({
      title: `Check ${items.length} functional blocks`,
      intro: 'A block is a function, for example “Bluetooth”. It is not a part yet.',
      mode: 'check',
      items,
      preset: items.map((i) => i.id),
      unticked: 'Blocks that are not ticked are rejected, together with their links.',
      facts: [
        ...(links.length
          ? [`${links.length} links between these blocks are approved together with them.`]
          : []),
        ...open.slice(0, 3).map((i) => `Open point: ${easy(i.description)}`),
        ...(open.length > 3 ? [`${open.length - 3} more open points stay in the record.`] : []),
      ],
      confirm: 'Approve blocks',
      async save(accepted, actor, tell) {
        for (const block of active()) {
          const status = accepted.has(block.id) ? 'APPROVED' : 'REJECTED';
          if (block.status !== status)
            await functionalApi.blockReview(p, block.id, block.revision, status);
        }
        w = await functionalApi.load(p);
        const kept = (l: { source_block_id: string; target_block_id: string }) =>
          accepted.has(l.source_block_id) && accepted.has(l.target_block_id);
        for (const kind of ['dependencies', 'interfaces'] as const)
          for (const link of w[kind].filter((l) => !closed.includes(l.status))) {
            const status = kept(link) ? 'APPROVED' : 'REJECTED';
            if (link.status !== status)
              await functionalApi.review(p, kind, link.id, link.revision, status);
          }
        tell('Checking and saving the blocks');
        await functionalApi.validate(p);
        w = await functionalApi.load(p);
        await functionalApi.approve(p, w.fingerprint, approvalText(actor), true);
      },
    });
  },
};

const order = [
  'SOURCE',
  'RAIL',
  'STAGE',
  'LOAD',
  'MODE',
  'PROFILE',
  'PATH',
  'BATTERY',
  'CHARGING',
  'SEQUENCE',
  'SCENARIO',
];
const kinds: Record<string, string> = {
  SOURCE: 'Power source',
  RAIL: 'Voltage rail',
  STAGE: 'Converter',
  LOAD: 'Load',
  MODE: 'Operating mode',
  PROFILE: 'Load current',
  PATH: 'Source selection',
  BATTERY: 'Battery',
  CHARGING: 'Charging',
  SEQUENCE: 'Power-up order',
  SCENARIO: 'Use case',
};
/** All known values of a power record in one line, for example "Voltage nominal 3.3 V". */
export function powerValues(record: PowerRecord): string {
  const found: string[] = [];
  const walk = (value: Json, name: string) => {
    if (!value || typeof value !== 'object') return;
    if (Array.isArray(value)) return value.forEach((v) => walk(v, name));
    if ('unit' in value && 'origin' in value) {
      if (value.value !== null) found.push(`${name} ${value.value} ${value.unit}`);
      return;
    }
    for (const [key, child] of Object.entries(value))
      walk(child, `${name} ${key.replaceAll('_', ' ')}`.trim());
  };
  walk(record.entity.input, '');
  const duty = record.entity.input.duty_percent;
  if (typeof duty === 'number') found.push(`${duty}% of the time`);
  return found.join(' · ');
}
const watts = (value: number | null) =>
  value !== null && Math.abs(value) < 0.1
    ? display(Number((value * 1000).toPrecision(3)), 'mW')
    : display(value === null ? null : Number(value.toPrecision(3)), 'W');
const hours = (value: number | null) =>
  value === null
    ? 'Unknown'
    : `${Number(value.toPrecision(3))} hours${value >= 48 ? ` (${Math.round(value / 24)} days)` : ''}`;
const power: Runner = {
  path: '/power-architecture',
  async prepare({ projectId: p, say }) {
    if ((await componentsApi.load(p)).prerequisite_met) return done;
    let w = await powerApi.load(p);
    if (!w.architecture) {
      const project = await projectsApi.get(p);
      await powerApi.mutate(p, 'power-architecture', {
        name: `${project.name} power`.slice(0, 150),
        description: 'Drafted by the AI assistant. Values are estimates, not manufacturer data.',
        warning_margin_percent: 20,
      });
      w = await powerApi.load(p);
    }
    const active = () => w.records.filter((r) => !closed.includes(r.status));
    if (!active().length) {
      say('Planning the power supply and estimating the currents');
      await powerApi.mutate(p, 'power-architecture/suggest');
      w = await powerApi.load(p);
    }
    const waiting = active()
      .filter((r) => r.status !== 'APPROVED')
      .sort((a, b) => order.indexOf(a.entity.kind) - order.indexOf(b.entity.kind));
    if (waiting.length) {
      const items: ReviewItem[] = waiting.map((r) => ({
        id: r.id,
        title: `${kinds[r.entity.kind] || plain(r.entity.kind)}: ${String(r.entity.input.name)}`,
        detail:
          powerValues(r) || String(r.entity.input.description || r.entity.input.condition || ''),
        tag: r.origin === 'AI_SUGGESTED' ? 'AI estimate' : undefined,
      }));
      return draft({
        title: `Check ${items.length} power inputs`,
        intro:
          'These numbers are AI estimates for a first power budget. They are not datasheet values. Please check them.',
        mode: 'check',
        items,
        preset: items.map((i) => i.id),
        unticked:
          'Inputs that are not ticked are rejected. The power budget may then be incomplete.',
        confirm: 'Approve power inputs',
        async save(accepted, actor) {
          for (const r of waiting)
            await powerApi.mutate(p, `power-records/${encodeURIComponent(r.id)}/review`, {
              status: accepted.has(r.id) ? 'APPROVED' : 'REJECTED',
              expected_revision: r.revision,
              rationale: approvalText(actor),
            });
        },
      });
    }
    say('Calculating the power budget');
    await powerApi.mutate(p, 'power-architecture/validate');
    w = await powerApi.load(p);
    const result = w.calculations[0];
    const open = result.issues.filter((i) => ['OPEN', 'UNDER_REVIEW'].includes(i.status));
    const broken = open.find((i) => i.category.startsWith('INVALID_'));
    if (broken)
      return stop(`The power plan has a connection error: ${broken.description}. Correct it here.`);
    const critical = open.filter((i) => i.severity === 'CRITICAL');
    const names = (ids: string[]) =>
      ids
        .map((id) => w.records.find((r) => r.id === id)?.entity.input.name)
        .filter(Boolean)
        .join(', ');
    const items = critical.length
      ? await draftNotes(
          p,
          'Power architecture',
          critical.map((i) => ({
            key: i.id,
            title: [names(i.related_ids), i.description].filter(Boolean).join(': '),
            detail: plain(i.category),
            tag: 'Critical',
            careful: true,
          })),
          say,
        )
      : [];
    const runtime = result.runtimes[0];
    const others = open.length - critical.length;
    return draft({
      title: 'Check the power result',
      intro: 'The app calculated these results from the inputs you approved.',
      mode: 'check',
      items,
      preset: [],
      allNeeded: true,
      unticked: 'Tick a critical point only if you accept its risk. Otherwise change the inputs.',
      facts: [
        `Average power: ${watts(result.average_power_w)}`,
        `Peak power: ${watts(result.peak_power_w)}`,
        ...(runtime
          ? [
              `Battery run time: ${hours(runtime.runtime_h)}${runtime.target_h ? `. Your target: ${hours(runtime.target_h)}` : ''}`,
            ]
          : []),
        ...(runtime?.runtime_h && runtime.target_h && runtime.runtime_h < runtime.target_h
          ? ['Warning: the battery run time is shorter than your target.']
          : []),
        ...(others ? [`${others} warnings stay in the record.`] : []),
      ],
      confirm: 'Approve the power plan',
      async save(accepted, actor) {
        for (const id of accepted) {
          const note = noteOf(items, id);
          await powerApi.mutate(p, `power-architecture/issues/${encodeURIComponent(id)}/review`, {
            status: 'ACCEPTED_RISK',
            rationale:
              `${note.justification} Risk: ${note.known_risk} Next: ${note.corrective_action}`.slice(
                0,
                1900,
              ),
          });
        }
        if (accepted.size) await powerApi.mutate(p, 'power-architecture/validate');
        w = await powerApi.load(p);
        await powerApi.mutate(p, 'power-architecture/approve', {
          expected_fingerprint: w.fingerprint,
          rationale: approvalText(actor),
          acknowledged: true,
        });
      },
    });
  },
};
export const designRunners = [requirements, architecture, blocks, power];
