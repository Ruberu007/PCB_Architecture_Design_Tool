import { createContext, useContext } from 'react';
import type { Draft } from './types';
export type Phase = 'idle' | 'working' | 'waiting' | 'saving' | 'stopped' | 'failed' | 'finished';
export interface AssistantState {
  projectId: string;
  phase: Phase;
  /** The stage the assistant is working on. */
  path: string;
  /** What it is doing now, or why it stopped. */
  text: string;
  draft: Draft | null;
}
export interface Assistant extends AssistantState {
  /** Prepares the next stage. Pass an id for a project that was created a moment ago. */
  start: (projectId?: string) => void;
  approve: (accepted: Set<string>, actor: string) => void;
  cancel: () => void;
}
export const idle: AssistantState = {
  projectId: '',
  phase: 'idle',
  path: '',
  text: '',
  draft: null,
};
export const AssistantContext = createContext<Assistant>({
  ...idle,
  start: () => {},
  approve: () => {},
  cancel: () => {},
});
export const useAssistant = () => useContext(AssistantContext);
