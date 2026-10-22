import { createContext, useContext } from 'react';
import type { RequirementSession } from './useRequirementWorkspace';
export const RequirementContext = createContext<RequirementSession | null>(null);
export function useRequirementWorkspace() {
  const session = useContext(RequirementContext);
  if (!session) throw new Error('Requirements provider is missing');
  return session;
}
