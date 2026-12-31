import { describe, expect, it } from 'vitest';
import { plain, readable, soften, when } from '../utils/format';
describe('plain words', () => {
  it('rewrites stored codes and keeps known abbreviations', () => {
    expect(plain('NOT_VERIFIED')).toBe('Not verified');
    expect(plain('GNSS_MODULE')).toBe('GNSS module');
    expect(plain('PASS')).toBe('Passed');
    expect(plain('LOCAL_UNAUTHENTICATED:Milinda')).toBe('Milinda');
    expect(readable('warning_margin')).toBe('warning margin');
  });
  it('never changes part numbers, IDs, numbers or written text', () => {
    for (const text of [
      'TPS62740DSSR',
      'MCP73831T-2ACI/OT',
      'REQ-001',
      'USB',
      'Use BLE and I2C',
      '',
    ])
      expect(plain(text)).toBe(text);
    expect(plain(0)).toBe(0);
    expect(plain(undefined)).toBeUndefined();
  });
  it('shows stored times in the local format and accepts missing times', () => {
    expect(when('1798704834 s since Unix epoch UTC')).toMatch(/2026/);
    expect(when('2026-12-31T08:00:00Z')).toMatch(/2026/);
    expect(when('today')).toBe('today');
    expect(when(null)).toBe('');
    expect(when(undefined)).toBe('');
  });
  it('keeps the meaning of warnings', () => {
    expect(soften('Runtime NOT_VERIFIED; current is UNKNOWN')).toBe(
      'Runtime not verified; current is unknown',
    );
  });
});
