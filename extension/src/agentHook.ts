export type AgentHookEvent =
  | { event: 'file_saved'; path: string }
  | { event: 'phase_changed'; phase: number }
  | { event: 'context_injection'; content: string };
