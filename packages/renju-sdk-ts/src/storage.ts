import type { WorkspaceStorage } from "./types";
import type { RenjuSdk, TauriInvoke } from "./index";
function keyName(key: string) {
  if (!/^[A-Za-z0-9_-]{1,64}$/.test(key))
    throw new Error("Invalid workspace storage key");
  return `renju-sdk:workspace:${key}`;
}
export function browserWorkspaceStorage(storage?: Storage): WorkspaceStorage {
  const access = () => storage ?? globalThis.localStorage;
  return {
    async read(key, previous = false) {
      return access().getItem(keyName(key) + (previous ? ":previous" : ""));
    },
    async write(key, text) {
      const name = keyName(key),
        store = access(),
        old = store.getItem(name);
      if (old !== null) store.setItem(name + ":previous", old);
      store.setItem(name, text);
    },
    async remove(key) {
      const name = keyName(key);
      access().removeItem(name);
      access().removeItem(name + ":previous");
    },
  };
}
export function tauriWorkspaceStorage(invoke: TauriInvoke): WorkspaceStorage {
  return {
    read: (key, previous = false) =>
      invoke<string | null>("renju_workspace_storage", {
        operation: "read",
        key,
        previous,
        text: null,
      }),
    async write(key, text) {
      await invoke("renju_workspace_storage", {
        operation: "write",
        key,
        previous: false,
        text,
      });
    },
    async remove(key) {
      await invoke("renju_workspace_storage", {
        operation: "remove",
        key,
        previous: false,
        text: null,
      });
    },
  };
}
/** Explicit opt-in; no background writes until an app enables it. */
export function autoSaveWorkspace(
  sdk: RenjuSdk,
  storage: WorkspaceStorage,
  key: string,
  options: { delayMs?: number; onError: (error: unknown) => void },
) {
  let last = "",
    timer: ReturnType<typeof setTimeout> | undefined,
    stopped = false;
  const delay = options.delayMs ?? 500;
  if (!Number.isFinite(delay) || delay < 0 || delay > 60000)
    throw new Error("Invalid autosave delay");
  const unsubscribe = sdk.subscribe((s) => {
    if (s.revision === last) return;
    last = s.revision;
    clearTimeout(timer);
    timer = setTimeout(() => {
      if (!stopped) void sdk.saveWorkspace(storage, key).catch(options.onError);
    }, delay);
  });
  return () => {
    stopped = true;
    clearTimeout(timer);
    unsubscribe();
  };
}
