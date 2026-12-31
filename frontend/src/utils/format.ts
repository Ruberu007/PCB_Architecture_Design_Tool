import type { EngineeringValue } from '../types/domain';
const upper = new Set([
  'AI',
  'ADC',
  'BLE',
  'BOM',
  'CAN',
  'CSV',
  'DAC',
  'EMC',
  'ESD',
  'GNSS',
  'GPIO',
  'I2C',
  'I2S',
  'ID',
  'JSON',
  'JTAG',
  'LTE',
  'MCU',
  'MPN',
  'PCB',
  'PCIE',
  'PDF',
  'PWM',
  'RF',
  'SDIO',
  'SPI',
  'SWD',
  'TBD',
  'UART',
  'URL',
  'USB',
  'WIFI',
  'ZIP',
]);
/** Words that read better than the stored code. The stored value never changes. */
const words: Record<string, string> = {
  MANUAL_URLS: 'Links you paste',
  NOT_CONFIGURED: 'Not set up',
  NOT_AVAILABLE: 'Not available',
  NOT_RUN: 'Not run yet',
  PASS: 'Passed',
  FAIL: 'Failed',
  TIER_1_MANUFACTURER: 'Manufacturer',
  LOCAL_UNAUTHENTICATED: 'Local user',
};
const single = new Set([
  'UNKNOWN',
  'STALE',
  'APPROVED',
  'REJECTED',
  'DRAFT',
  'CURRENT',
  'OPEN',
  'RESOLVED',
  'VERIFIED',
  'UNVERIFIED',
  'COMPLETED',
  'COMPLETE',
  'PARTIAL',
  'QUEUED',
  'RUNNING',
  'FAILED',
  'CRITICAL',
  'HIGH',
  'MEDIUM',
  'LOW',
  'MANDATORY',
  'UNRESOLVED',
  'SUPERSEDED',
  'REQUIRED',
  'OPTIONAL',
  'UNDECIDED',
  'INTEGRATED',
  'EXTERNAL',
  'WARNING',
  'INFO',
  'DISCOVERED',
  'UNAVAILABLE',
]);
/** Turns a stored code such as NOT_VERIFIED into words. Any other text is returned as it is. */
export function plain(value: string): string;
export function plain<T>(value: T): T | string;
export function plain(value: unknown) {
  if (typeof value !== 'string') return value;
  if (words[value]) return words[value];
  if (!single.has(value) && !/^[A-Z][A-Z0-9]*(_[A-Z0-9]+)+$/.test(value)) return value;
  const text = value
    .split('_')
    .map((word) => (upper.has(word) ? word : word.toLowerCase()))
    .join(' ');
  return text.charAt(0).toUpperCase() + text.slice(1);
}
/** Like `plain`, and also separates the words of field names such as warning_margin. */
export const readable = (value: string) => {
  const text = plain(value);
  return text === value ? value.replaceAll('_', ' ') : text;
};
export const humanize = (value: string) =>
  value
    .replaceAll('_', ' ')
    .toLowerCase()
    .replace(/^./, (c) => c.toUpperCase());
export const formatValue = (value: EngineeringValue) =>
  value.value === null ? 'Not available' : `${value.value}${value.unit ? ` ${value.unit}` : ''}`;
export const formatTime = (value: string | null) =>
  value ? new Date(value).toLocaleString() : 'Not provided by backend';
