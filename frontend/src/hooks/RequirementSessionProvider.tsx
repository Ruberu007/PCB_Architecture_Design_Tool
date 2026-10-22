import type { ReactNode } from 'react';
import { RequirementContext } from './requirements-context';
import { useRequirementState } from './useRequirementWorkspace';
export function RequirementSessionProvider({ children }: { children: ReactNode }) {
  const session = useRequirementState();
  return <RequirementContext.Provider value={session}>{children}</RequirementContext.Provider>;
}
