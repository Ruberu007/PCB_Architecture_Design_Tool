import { useState } from 'react';
const KEY = 'pcb-engineer-name';
/** Storage can be blocked or empty. The name is a convenience, so failures are ignored. */
function stored() {
  try {
    return localStorage.getItem(KEY) || '';
  } catch {
    return '';
  }
}
/** The name written on reviews. Remembered on this computer so it is typed only once. */
export function useEngineerName() {
  const [name, setName] = useState(stored);
  return [
    name,
    (value: string) => {
      setName(value);
      try {
        localStorage.setItem(KEY, value);
      } catch {
        // Keep the typed name for this page only.
      }
    },
  ] as const;
}
