import type { SourceTier } from '../types/domain';
export const tierNames: Record<SourceTier, string> = {
  TIER_1_MANUFACTURER: 'Tier 1 · Manufacturer',
  TIER_2_AUTHORIZED_DISTRIBUTOR: 'Tier 2 · Authorized distributor',
  TIER_3_ENGINEERING_SOURCE: 'Tier 3 · Engineering source',
  TIER_4_COMMUNITY: 'Tier 4 · Community',
};
