import { describe, it, expect } from 'vitest';
import { formatTimestamp, timestampMillis } from '../utils/timestamps';
describe('UTC timestamp presentation', () => {
  it('interprets Unix units, legacy epoch strings and explicit ISO offsets consistently', () => {
    const iso = '2026-11-08T12:00:00Z';
    const ms = Date.parse(iso);
    for (const value of [
      ms,
      ms / 1000,
      String(ms),
      `${ms / 1000} s since Unix epoch UTC`,
      iso,
      '2026-11-08T17:30:00+05:30',
    ]) {
      expect(timestampMillis(value)).toBe(ms);
      expect(formatTimestamp(value)).toBe('8 Nov 2026, 12:00:00 UTC');
    }
  });
  it('handles absent, invalid and ambiguous timezone-free values', () => {
    expect(formatTimestamp(null)).toBe('—');
    expect(formatTimestamp(undefined)).toBe('—');
    for (const value of ['bad date', '2026-11-08T12:00:00', Number.POSITIVE_INFINITY]) {
      expect(timestampMillis(value)).toBeNull();
      expect(formatTimestamp(value)).toBe('Unknown date');
    }
  });
});
