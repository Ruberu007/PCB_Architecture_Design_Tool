export function desktopHeaders(): Record<string, string> {
  const desktop = window.__PCB_DESKTOP__;
  return desktop ? { Authorization: `Bearer ${desktop.sessionToken}` } : {};
}
