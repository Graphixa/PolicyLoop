// Node 26 defines localStorage without --localstorage-file, but reading it
// returns undefined and warns. jsdom then cannot install its own, and
// beforeEach clear() throws. Inspect the descriptor and do not call the getter.
const storage = Object.getOwnPropertyDescriptor(globalThis, 'localStorage')?.value as Storage | undefined;
if (!storage || typeof storage.clear !== 'function') {
  const entries = new Map<string, string>();
  const memory: Storage = {
    get length() {
      return entries.size;
    },
    clear() {
      entries.clear();
    },
    getItem(key) {
      return entries.get(key) ?? null;
    },
    key(index) {
      return [...entries.keys()][index] ?? null;
    },
    removeItem(key) {
      entries.delete(key);
    },
    setItem(key, value) {
      entries.set(key, String(value));
    },
  };
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: memory });
}
