import { backend } from "./backend.ts";

const memory = new Map<string, string | null>();
const waiters = new Map<string, Array<(url: string | null) => void>>();
let active = 0;
const queue: Array<() => void> = [];
const LIMIT = 4;

function pump() {
  while (active < LIMIT && queue.length) {
    const job = queue.shift();
    if (job) job();
  }
}

/** Fetch and remember a site favicon, a few at a time. Failures become a letter. */
export function cacheFavicon(host: string): Promise<string | null> {
  const key = host.replace(/^www\./, "").toLowerCase();
  if (!key) return Promise.resolve(null);
  if (memory.has(key)) return Promise.resolve(memory.get(key) ?? null);
  return new Promise((resolve) => {
    const pending = waiters.get(key);
    if (pending) {
      pending.push(resolve);
      return;
    }
    waiters.set(key, [resolve]);
    const run = () => {
      active += 1;
      backend
        .cacheSiteIcon(`https://${key}/`)
        .catch(() => null)
        .then((url) => {
          memory.set(key, url);
          for (const fn of waiters.get(key) ?? []) fn(url);
          waiters.delete(key);
        })
        .finally(() => {
          active -= 1;
          pump();
        });
    };
    queue.push(run);
    pump();
  });
}
