export type EvidenceState = 'VERIFIED' | 'UNVERIFIED' | 'CONFLICTING' | 'NOT_AVAILABLE';
export type CheckResult = 'PASS' | 'FAIL' | 'WARNING' | 'NOT_VERIFIED';
export type HumanDecision = 'SELECTED_BY_HUMAN' | 'REJECTED_BY_HUMAN' | 'UNDECIDED';
export type WorkflowStatus =
  'NOT_STARTED' | 'IN_PROGRESS' | 'REVIEW_REQUIRED' | 'COMPLETED' | 'FAILED';
export type SourceTier =
  | 'TIER_1_MANUFACTURER'
  | 'TIER_2_AUTHORIZED_DISTRIBUTOR'
  | 'TIER_3_ENGINEERING_SOURCE'
  | 'TIER_4_COMMUNITY';
export type Priority = 'MANDATORY' | 'HIGH' | 'MEDIUM' | 'LOW';
export type RequirementStatus =
  'DEFINED' | 'MISSING' | 'AMBIGUOUS' | 'VERIFIED' | 'FAILED' | 'NOT_VERIFIED';

/** Exact Milestone 1 Rust DTO. Frontend-only metadata is kept separately. */
export interface Project {
  identity_revision?: number;
  updated_at?: string | null;
  id: string;
  name: string;
  description: string;
  natural_language_requirements: string;
  verification_state: EvidenceState;
}
export type CreateProject = Pick<Project, 'name' | 'description' | 'natural_language_requirements'>;
export interface ProjectMetadata {
  version: string;
  targetApplication: string;
  targetMarket: string;
  targetRegion: string;
  createdDate: string | null;
  lastModified: string | null;
  status: 'DRAFT' | 'ACTIVE' | 'REVIEW' | 'COMPLETED';
}
export interface Source {
  id: string;
  name: string;
  tier: SourceTier;
  url: string | null;
  isDemo: boolean;
}
export interface Evidence {
  id: string;
  claim: string;
  sourceId: string;
  state: EvidenceState;
  excerpt: string;
  isDemo: boolean;
}
export interface EngineeringRequirement {
  id: string;
  category: string;
  description: string;
  target: string | null;
  unit: string | null;
  tolerance: string | null;
  priority: Priority;
  source: string;
  status: RequirementStatus;
  approvedByEngineer: boolean;
}
export interface ReferenceArchitecture {
  id: string;
  name: string;
  manufacturer: string | null;
  referenceDesign: string | null;
  description: string;
  technology: string;
  sourceId: string;
  blockIds: string[];
  advantages: string[];
  disadvantages: string[];
  risks: string[];
  coverage: number;
  aiRecommended: boolean;
  criteria: Record<string, string | null>;
}
export interface FunctionalBlock {
  id: string;
  name: string;
  purpose: string;
  required: boolean;
  status: 'REQUIRED' | 'OPTIONAL' | 'COMPLETE' | 'MISSING' | 'NOT_VERIFIED';
  requirementIds: string[];
}
export interface EngineeringValue {
  value: string | null;
  unit: string | null;
  state: EvidenceState;
  evidenceIds: string[];
}
export interface PowerRail {
  id: string;
  name: string;
  blockId: string;
  inputVoltage: EngineeringValue;
  outputVoltage: EngineeringValue;
  expectedCurrent: EngineeringValue;
  peakCurrent: EngineeringValue;
  efficiency: EngineeringValue;
  maximumCurrent: EngineeringValue;
  powerMargin: EngineeringValue;
  powerDissipation: EngineeringValue;
  verificationState: EvidenceState;
}
export interface ComponentCandidate {
  id: string;
  label: string;
  manufacturer: string | null;
  partNumber: string | null;
  description: string;
  blockId: string;
  package: string | null;
  supplyVoltage: EngineeringValue;
  interfaces: string[];
  specifications: Record<string, EngineeringValue>;
  datasheetSourceId: string | null;
  referenceDesignSourceId: string | null;
  availability: string | null;
  requirementMatch: number | null;
  verificationState: EvidenceState;
  aiRecommended: boolean;
}
export interface ComponentSelection {
  componentId: string;
  decision: HumanDecision;
  decidedAt: string | null;
}
export interface VerificationResult {
  id: string;
  category: string;
  requirementId: string;
  expected: string | null;
  actual: string | null;
  result: CheckResult;
  reason: string;
  evidenceIds: string[];
  sourceId: string | null;
  method: 'RULE' | 'AI_SUGGESTION' | 'NOT_RUN';
}
export interface MissingComponent {
  id: string;
  title: string;
  requiredBy: string;
  reason: string;
  severity: 'CRITICAL' | 'HIGH' | 'MEDIUM' | 'LOW';
  origin: 'RULE_DETECTED' | 'AI_SUGGESTED';
}
export interface TraceabilityRecord {
  id: string;
  requirementId: string;
  blockId: string | null;
  evidenceIds: string[];
  verificationId: string | null;
}
export type NodeKind =
  'FUNCTIONAL_BLOCK' | 'COMPONENT' | 'POWER_BLOCK' | 'CONNECTOR' | 'EXTERNAL_INTERFACE';
export type InterfaceKind =
  'POWER' | 'UART' | 'SPI' | 'I2C' | 'USB' | 'GPIO' | 'RF' | 'ANALOG' | 'OTHER';
export interface SystemNode {
  id: string;
  label: string;
  kind: NodeKind;
  blockId: string | null;
  description: string;
  state: EvidenceState;
  x: number;
  y: number;
}
export interface SystemEdge {
  id: string;
  source: string;
  target: string;
  interface: InterfaceKind;
  label: string;
}
