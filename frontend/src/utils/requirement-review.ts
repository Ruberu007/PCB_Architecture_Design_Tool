import type { ProjectRequirement, RequirementWorkspace } from '../types/requirements';

export const canApprove = (r: ProjectRequirement) =>
  r.review_status !== 'APPROVED' && r.content.priority !== 'UNRESOLVED';

/**
 * Approves one requirement at a time with its own revision check, exactly like the single
 * Approve button. Stops at the first refusal and keeps what was already approved.
 */
export async function approveEach(
  chosen: ProjectRequirement[],
  approve: (r: ProjectRequirement) => Promise<RequirementWorkspace>,
): Promise<{ workspace: RequirementWorkspace; approved: number; problem: string }> {
  let workspace: RequirementWorkspace | null = null;
  let approved = 0;
  for (const requirement of chosen) {
    try {
      workspace = await approve(requirement);
      approved += 1;
    } catch (cause) {
      if (!workspace) throw cause;
      const reason = cause instanceof Error ? cause.message : 'The request failed.';
      return { workspace, approved, problem: `${requirement.id} was not approved: ${reason}` };
    }
  }
  if (!workspace) throw new Error('Select at least one requirement.');
  return { workspace, approved, problem: '' };
}
