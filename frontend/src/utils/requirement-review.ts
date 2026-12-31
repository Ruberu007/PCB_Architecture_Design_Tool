import type { ProjectRequirement } from '../types/requirements';

export const canApprove = (r: ProjectRequirement) =>
  r.review_status !== 'APPROVED' && r.content.priority !== 'UNRESOLVED';

/**
 * Approves one item at a time with its own revision check, exactly like the single
 * Approve button. Stops at the first refusal and keeps what was already approved.
 */
export async function approveEach<T extends { id: string }, W>(
  chosen: T[],
  approve: (item: T) => Promise<W>,
): Promise<{ workspace: W; approved: number; problem: string }> {
  let workspace: W | null = null;
  let approved = 0;
  for (const item of chosen) {
    try {
      workspace = await approve(item);
      approved += 1;
    } catch (cause) {
      if (!workspace) throw cause;
      const reason = cause instanceof Error ? cause.message : 'The request failed.';
      return { workspace, approved, problem: `${item.id} was not approved: ${reason}` };
    }
  }
  if (!workspace) throw new Error('Select at least one item.');
  return { workspace, approved, problem: '' };
}
