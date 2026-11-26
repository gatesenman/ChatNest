import { invoke } from "@tauri-apps/api/core";

/** A pre-built catalog icon. `tone` marks dark or light monochrome marks that need a contrasting chip. */
export type PackIcon = { src: string; tone?: "dark" | "light" };

const memory = new Map<string, PackIcon | null>();
const waiters = new Map<string, Array<(icon: PackIcon | null) => void>>();
const queue = new Set<string>();
let timer: number | null = null;

function flush() {
  timer = null;
  const ids = [...queue];
  queue.clear();
  if (!ids.length) return;
  invoke<Record<string, PackIcon>>("catalog_icons", { ids })
    .catch(() => ({}) as Record<string, PackIcon>)
    .then((map) => {
      for (const id of ids) {
        const icon = map[id] ?? null;
        memory.set(id, icon);
        for (const fn of waiters.get(id) ?? []) fn(icon);
        waiters.delete(id);
      }
    });
}

/** Official / pre-built catalog icons, requested in short batches. */
export function packIcon(id: string): Promise<PackIcon | null> {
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
