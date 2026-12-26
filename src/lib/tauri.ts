import { invoke, isTauri } from '@tauri-apps/api/core';
import { reportError } from './logging';

export async function tauriInvoke<T>(
  command: string,
  payload?: Record<string, unknown>
): Promise<T> {
  if (!isTauri()) {
    throw new Error('Tauri API not available. Run via `tauri dev`.');
  }

  try {
    return await invoke<T>(command, payload);
  } catch (cause) {
    reportError(`Command ${command} failed`, cause);
    throw cause;
  }
}
