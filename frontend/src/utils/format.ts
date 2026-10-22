import type { EngineeringValue } from '../types/domain';
export const humanize = (value: string) =>
  value
    .replaceAll('_', ' ')
    .toLowerCase()
    .replace(/^./, (c) => c.toUpperCase());
export const formatValue = (value: EngineeringValue) =>
  value.value === null ? 'Not available' : `${value.value}${value.unit ? ` ${value.unit}` : ''}`;
export const formatTime = (value: string | null) =>
  value ? new Date(value).toLocaleString() : 'Not provided by backend';
