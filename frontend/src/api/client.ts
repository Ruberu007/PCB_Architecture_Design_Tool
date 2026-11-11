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
  let response: Response;
  try {
    response = await fetch(`${runtime.apiBaseUrl}/api${path}`, {
      method: options.method || 'GET',
      headers: {
        ...desktopHeaders(),
        'Content-Type': 'application/json',
        'X-PCB-Client': 'desktop-v1',
      },
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
      // Provider calls can be configured for up to 600 seconds (reasoning models).
      signal: options.signal || AbortSignal.timeout(605_000),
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
  return result as T;
}
