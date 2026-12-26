import { error, info } from '@tauri-apps/plugin-log';

function message(cause: unknown): string {
  if (cause instanceof Error) return cause.message;
  if (typeof cause === 'string') return cause;
  return 'Unknown error';
}

export function reportError(context: string, cause: unknown): void {
  console.error(context, cause);
  // Log a short message without form values, CSV contents, or password fields.
  void error(`${context}: ${message(cause).slice(0, 500)}`).catch(() => {});
}

export function startErrorLogging(): void {
  void info('Frontend started').catch(() => {});
  window.addEventListener('error', (event) => {
    reportError('Unhandled frontend error', event.error ?? event.message);
  });
  window.addEventListener('unhandledrejection', (event) => {
    reportError('Unhandled frontend rejection', event.reason);
  });
}
