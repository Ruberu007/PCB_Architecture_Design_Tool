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
  'BOOLEAN',
  'NUMERIC',
  'TEXT',
  'RANGE',
  'DURATION',
  'QUANTITY',
  'DIMENSION',
  'ENUM',
  'SOURCE',
  'RAIL',
  'STAGE',
  'LOAD',
  'SUCCEEDED',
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
  // Stored reviewer labels look like LOCAL_UNAUTHENTICATED:Name.
  if (value.startsWith('LOCAL_UNAUTHENTICATED:')) return value.slice(22);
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
  value ? new Date(value).toLocaleString() : 'Not recorded';

/** Shows a stored time in the user's own format. Text that is not a time stays as it is. */
export const when = (value: string | null | undefined) => {
  if (!value) return '';
  const epoch = value.match(/^([\d.]+) ?s since Unix epoch/);
  const time = epoch
    ? Number(epoch[1]) * 1000
    : /^\d{4}-\d{2}-\d{2}T/.test(value)
      ? Date.parse(value)
      : NaN;
  return Number.isFinite(time)
    ? new Date(time).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })
    : value;
};

/** Writes stored codes inside a sentence as normal words. */
export const soften = (text: string) =>
  text
    .replace(/\bNOT_VERIFIED\b|\bNotVerified\b/g, 'not verified')
    .replace(/\bUNKNOWN\b/g, 'unknown');
