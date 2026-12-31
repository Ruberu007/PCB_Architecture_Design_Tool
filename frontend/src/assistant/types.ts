import type { ReviewNote } from '../api/assistant';

export interface ReviewItem {
  id: string;
  title: string;
  detail?: string;
  /** A short label, for example "AI estimate". */
  tag?: string;
  /** Shown first and not ticked, so accepting it is always a deliberate choice. */
  careful?: boolean;
  /** Cannot be accepted. The text says why. */
  blocked?: string;
  note?: ReviewNote;
  /** For a choice: one item can be chosen in each group. */
  group?: string;
}
export interface Draft {
  title: string;
  intro: string;
  /** `choice`: pick one in each group. `check`: tick what you accept. */
  mode: 'check' | 'choice';
  items: ReviewItem[];
  /** What happens to an item that is not ticked. */
  unticked?: string;
  /** Results and open questions the person should know before the decision. */
  facts?: string[];
  /** Items ticked or chosen when the draft opens. */
  preset: string[];
  /** The stage cannot finish while one of these is not accepted. */
  allNeeded?: boolean;
  confirm: string;
  save: (accepted: Set<string>, actor: string, say: Say) => Promise<void>;
}
export type Say = (text: string) => void;
export type Outcome =
  | { kind: 'done' }
  | { kind: 'draft'; draft: Draft }
  /** The assistant cannot continue alone. */
  | { kind: 'stop'; message: string };
export interface Context {
  projectId: string;
  say: Say;
  /** Blocks already searched since the person pressed start. Prevents endless paid retries. */
  tried: Set<string>;
}
export interface Runner {
  path: string;
  prepare: (context: Context) => Promise<Outcome>;
}
export const done: Outcome = { kind: 'done' };
export const stop = (message: string): Outcome => ({ kind: 'stop', message });
export const draft = (value: Draft): Outcome => ({ kind: 'draft', draft: value });
export const approvalText = (actor: string) =>
  `Reviewed and approved by ${actor} from the AI draft. Values stay unverified until tested.`;
