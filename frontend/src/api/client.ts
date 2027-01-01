import { desktopHeaders } from './desktop-session';
import { runtime } from '../config';

export class ApiError extends Error {
  constructor(
    message: string,
    public readonly code: string,
    public readonly status: number,
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

/** Sent after a successful change, so progress shown elsewhere can reload. */
export const SAVED_EVENT = 'pcb:saved';
const READ_TIMEOUT = 35_000;
/** Longer than the backend's 150 s limit for one AI answer. */
const CHANGE_TIMEOUT = 610_000;

/** Production transport only. Demo fixtures never intercept or synthesize an API success. */
export async function apiRequest<T>(
  path: string,
  options: { method?: string; body?: unknown; signal?: AbortSignal } = {},
): Promise<T> {
  if (runtime.demoMode)
    throw new ApiError('Backend calls are disabled in preview mode.', 'DEMO_MODE', 0);
  if (!runtime.apiBaseUrl)
    throw new ApiError(
      'Configure VITE_API_BASE_URL to connect a backend.',
      'API_NOT_CONFIGURED',
      0,
    );
  const method = options.method || 'GET';
  let response: Response;
  try {
    response = await fetch(`${runtime.apiBaseUrl}/api${path}`, {
      method,
      headers: {
        ...desktopHeaders(),
        'Content-Type': 'application/json',
        'X-PCB-Client': 'desktop-v1',
      },
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
      signal:
        options.signal || AbortSignal.timeout(method === 'GET' ? READ_TIMEOUT : CHANGE_TIMEOUT),
      cache: 'no-store',
    });
  } catch {
    throw new ApiError(
      'The application backend could not be reached. Check the server and API base URL.',
      'NETWORK_ERROR',
      0,
    );
  }
  let result: unknown;
  try {
    result = await response.json();
  } catch {
    throw new ApiError(
      'The backend returned an unreadable response.',
      'INVALID_RESPONSE',
      response.status,
    );
  }
  if (!response.ok) {
    const envelope = result as { error?: unknown } | null;
    const detail =
      envelope && typeof envelope === 'object' && typeof envelope.error === 'object'
        ? (envelope.error as { message?: unknown; code?: unknown } | null)
        : null;
    throw new ApiError(
      typeof detail?.message === 'string' && detail.message
        ? detail.message
        : 'The request failed.',
      typeof detail?.code === 'string' && detail.code ? detail.code : 'HTTP_ERROR',
      response.status,
    );
  }
  if (method !== 'GET' && path.startsWith('/projects'))
    window.dispatchEvent(new Event(SAVED_EVENT));
  return result as T;
}
