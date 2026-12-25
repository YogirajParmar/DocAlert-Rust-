import { invoke, isTauri } from '@tauri-apps/api/core';

export async function tauriInvoke<T>(
  command: string,
  payload?: Record<string, unknown>
): Promise<T> {
  if (!isTauri()) {
    throw new Error('Tauri API not available. Run via `tauri dev`.');
  }

  return invoke<T>(command, payload);
}
