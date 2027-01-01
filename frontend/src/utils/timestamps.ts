/** Explicit UTC presentation; storage and API values remain unchanged. */
export function timestampMillis(value: string | number | null | undefined): number | null {
  if (value === null || value === undefined || value === '') return null;
  const text = String(value).trim();
  const epoch = text.match(/^(-?\d+(?:\.\d+)?) s since Unix epoch UTC$/);
  let ms: number;
  if (epoch) ms = Number(epoch[1]) * 1000;
  else if (/^-?\d+(?:\.\d+)?$/.test(text)) {
    const n = Number(text);
    ms = Math.abs(n) < 100_000_000_000 ? n * 1000 : n;
  } else if (/^\d{4}-\d\d-\d\dT.*(?:Z|[+-]\d\d:\d\d)$/.test(text)) ms = Date.parse(text);
  else return null;
  return Number.isFinite(ms) && Math.abs(ms) <= 8.64e15 ? ms : null;
}
export function formatTimestamp(value: string | number | null | undefined): string {
  if (value === null || value === undefined || value === '') return '—';
  const ms = timestampMillis(value);
  return ms === null
    ? 'Unknown date'
    : new Intl.DateTimeFormat('en-GB', {
        timeZone: 'UTC',
        dateStyle: 'medium',
        timeStyle: 'medium',
      }).format(ms) + ' UTC';
}
