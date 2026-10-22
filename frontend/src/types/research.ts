import type { RequirementValue } from './requirements';
export type TrustTier =
  | 'TIER_1_MANUFACTURER'
  | 'TIER_2_AUTHORIZED_DISTRIBUTOR'
  | 'TIER_3_AUTHORITATIVE_ENGINEERING_SOURCE'
  | 'TIER_4_COMMUNITY'
  | 'UNKNOWN';
export interface Locator {
  page: number | null;
  section: string | null;
  heading: string | null;
  table: string | null;
  figure: string | null;
  anchor: string | null;
  paragraph: number | null;
}
export interface ResearchSource {
  id: string;
  project_id: string;
  title: string;
  publisher: string | null;
  manufacturer: string | null;
  url: string;
  canonical_url: string;
  domain: string;
  source_type: string;
  trust_tier: TrustTier;
  document_number: string | null;
  document_revision: string | null;
  publication_date: string | null;
  retrieved_at: string | null;
  content_hash: string | null;
  status: string;
  error_summary: string | null;
  requirement_ids: string[];
  revision: number;
  created_at: string;
  updated_at: string;
}
export interface ResearchEvidence {
  id: string;
  project_id: string;
  source_id: string;
  requirement_links: { requirement_id: string; content_revision: number }[];
  claim: string;
  claim_type: string;
  support_level: string;
  extracted_value: RequirementValue | null;
  unit: string | null;
  evidence_text: string;
  locator: Locator;
  extraction_method: string;
  confidence: string;
  review_status: string;
  source_hash: string;
  source_chunk_index: number;
  revision: number;
  created_at: string;
  updated_at: string;
}
export interface ResearchArchitecture {
  id: string;
  project_id: string;
  name: string;
  manufacturer: string | null;
  description: string;
  source_ids: string[];
  related_requirement_ids: string[];
  evidence_ids: string[];
  functional_blocks: string[];
  architecture_type: string;
  status: string;
  confidence: string;
  revision: number;
  created_at: string;
  updated_at: string;
}
export interface ResearchQuery {
  id: string;
  session_id: string;
  requirement_ids: string[];
  topic: string;
  query: string;
  preferred_domains: string[];
  source_types: string[];
  status: string;
  result_count: number;
  error_summary: string | null;
}
export interface ResearchSession {
  id: string;
  project_id: string;
  requirement_ids: string[];
  status: string;
  search_provider: string;
  provider: string | null;
  model: string | null;
  started_at: string;
  completed_at: string | null;
  query_count: number;
  sources_discovered: number;
  sources_accepted: number;
  extraction_calls: number;
  error_summary: string | null;
  queries: ResearchQuery[];
}
export interface Coverage {
  requirement_id: string;
  status: 'NO_EVIDENCE' | 'PARTIAL_EVIDENCE' | 'EVIDENCE_FOUND' | 'REVIEWED_EVIDENCE';
  tier_1_evidence: number;
  lower_tier_evidence: number;
  approved_evidence: number;
  conflicting_evidence: number;
}
export interface ResearchExtractionReport {
  status: string;
  source_id: string;
  provider: string;
  model: string;
  prompt_version: string;
  unsupported: string[];
  conflicts: string[];
  notes: string;
}
export interface ResearchWorkspace {
  extraction_reports: ResearchExtractionReport[];
  sessions: ResearchSession[];
  sources: ResearchSource[];
  evidence: ResearchEvidence[];
  architectures: ResearchArchitecture[];
  coverage: Coverage[];
}
export interface ResearchConfiguration {
  search_provider: string;
  automatic_search: boolean;
  configuration_error: string | null;
  max_queries: number;
  max_sources: number;
  max_extraction_calls: number;
}
export const emptyResearch: ResearchWorkspace = {
  extraction_reports: [],
  sessions: [],
  sources: [],
  evidence: [],
  architectures: [],
  coverage: [],
};
export const tierLabels: Record<TrustTier, string> = {
  TIER_1_MANUFACTURER: 'Tier 1 · Manufacturer',
  TIER_2_AUTHORIZED_DISTRIBUTOR: 'Tier 2 · Authorized distributor',
  TIER_3_AUTHORITATIVE_ENGINEERING_SOURCE: 'Tier 3 · Engineering authority',
  TIER_4_COMMUNITY: 'Tier 4 · Community',
  UNKNOWN: 'Unknown trust',
};
export function locatorLabel(locator: Locator) {
  return (
    Object.entries(locator)
      .filter(([, v]) => v !== null)
      .map(([k, v]) => `${k}: ${v}`)
      .join(' · ') || 'Locator unavailable'
  );
}
export function sourceHref(url: string, locator?: Locator) {
  try {
    const parsed = new URL(url);
    if (parsed.protocol !== 'https:' || parsed.username || parsed.password) return undefined;
    if (locator?.page) parsed.hash = `page=${locator.page}`;
    else if (locator?.anchor) parsed.hash = locator.anchor;
    return parsed.href;
  } catch {
    return undefined;
  }
}
export function researchActive(data: ResearchWorkspace) {
  return data.sessions.some((s) =>
    ['QUEUED', 'PLANNING', 'SEARCHING', 'PROCESSING'].includes(s.status),
  );
}
