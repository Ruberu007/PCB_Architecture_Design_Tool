import { createContext, useContext } from 'react';
import type { NextStep, StageStatus } from './stages';
export interface StageProgress {
  /** Empty in the demo workspace and while the first load is running. */
  statuses: StageStatus[];
  next: NextStep | null;
  loading: boolean;
}
export const emptyProgress: StageProgress = { statuses: [], next: null, loading: false };
export const ProgressContext = createContext<StageProgress>(emptyProgress);
export const useStageProgress = () => useContext(ProgressContext);
