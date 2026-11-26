import { invoke } from "@tauri-apps/api/core";

const memory = new Map<string, string | null>();
const waiters = new Map<string, Array<(url: string | null) => void>>();
const queue = new Set<string>();
let timer: number | null = null;

function flush() {
  timer = null;
  const ids = [...queue];
  queue.clear();
  if (!ids.length) return;
  invoke<Record<string, string>>("catalog_icons", { ids })
    .catch(() => ({} as Record<string, string>))
    .then((map) => {
      for (const id of ids) {
        const url = map[id] ?? null;
        memory.set(id, url);
        for (const fn of waiters.get(id) ?? []) fn(url);
        waiters.delete(id);
      }
    });
}

/** Official / pre-built catalog icons, requested in short batches. */
export function packIcon(id: string): Promise<string | null> {
  if (!id) return Promise.resolve(null);
  if (memory.has(id)) return Promise.resolve(memory.get(id) ?? null);
  return new Promise((resolve) => {
    const pending = waiters.get(id);
    if (pending) {
      pending.push(resolve);
      return;
    }
    waiters.set(id, [resolve]);
    queue.add(id);
    if (timer == null) timer = window.setTimeout(flush, 16);
  });
}
