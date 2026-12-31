import { assistantApi, type OpenPoint, type ReviewNote } from '../api/assistant';
import { plain, soften } from '../utils/format';
import type { ReviewItem, Say } from './types';

const AT_ONCE = 20;
/** Rule messages in plain words. The stored text never changes. */
export const easy = (text: string) =>
  soften(text)
    .replace(/\bREQUIREMENT:(?=REQ-)/g, '')
    .replace(/\b[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+\b/g, (code) => plain(code).toLowerCase())
    .replace(/\b(INTERFACES)\b/g, 'Interfaces')
    .replace(
      'Missing reviewed evidence, compatible units, guaranteed limits or matching operating conditions',
      'the documents do not prove this value',
    )
    .replace(
      'Associated artifacts require review, or bounded traversal did not establish an exhaustive trace',
      'some linked records still need a review',
    )
    .replace('; this is a traceability defect, not a new verification outcome', '')
    .replace(
      'Mode/domain/voltage/current/startup or quantity applicability remains NOT VERIFIED',
      'the power data of this part is not proven',
    )
    .replace(/\bM\d+ (?=[a-z])/g, '')
    .replace(/^./, (letter) => letter.toUpperCase());
export interface Point extends OpenPoint {
  tag?: string;
  /** Shown to the person instead of the technical detail that the AI receives. */
  shown?: string;
  /** A failed check or a critical point. */
  careful?: boolean;
}

/** The AI writes reason, risk and next action for each open point. The person accepts them. */
export async function draftNotes(
  projectId: string,
  stage: string,
  points: Point[],
  say: Say,
): Promise<ReviewItem[]> {
  const notes = new Map<string, ReviewNote>();
  for (let i = 0; i < points.length; i += AT_ONCE) {
    say(
      points.length > AT_ONCE
        ? `Writing notes for open points ${i + 1} to ${Math.min(i + AT_ONCE, points.length)} of ${points.length}`
        : 'Writing a note for each open point',
    );
    const part = points.slice(i, i + AT_ONCE).map(({ key, title, detail }) => ({
      key,
      title: title.slice(0, 900),
      detail: detail.slice(0, 1500),
    }));
    const answer = await assistantApi.notes(projectId, stage, part);
    answer.notes.forEach((note) => notes.set(note.key, note));
  }
  return points
    .map((point) => {
      const note = notes.get(point.key);
      if (!note) throw new Error('The AI did not write a note for every open point.');
      return {
        id: point.key,
        title: easy(point.title),
        detail: point.shown ?? easy(point.detail),
        tag: point.tag,
        careful: point.careful || /^not recommended/i.test(note.justification.trim()),
        note,
      };
    })
    .sort((a, b) => Number(b.careful) - Number(a.careful));
}
export const ready = (items: ReviewItem[]) =>
  items.filter((item) => !item.careful && !item.blocked).map((item) => item.id);
export const noteOf = (items: ReviewItem[], id: string) => {
  const note = items.find((item) => item.id === id)?.note;
  if (!note) throw new Error('This open point has no note.');
  return note;
};
/** Waits for a background job. `check` returns null while the job is still running. */
export async function waitFor<T>(check: () => Promise<T | null>, minutes: number): Promise<T> {
  const end = Date.now() + minutes * 60_000;
  for (;;) {
    const value = await check();
    if (value !== null) return value;
    if (Date.now() > end) throw new Error('This step takes too long. Try again later.');
    await new Promise((resolve) => window.setTimeout(resolve, 1200));
  }
}
