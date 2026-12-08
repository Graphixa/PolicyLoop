// Tests read docs and styles from disk. Only this one function is used, so declare it here
// instead of adding @types/node to the front-end dependency set.
declare module 'node:fs' {
  export function readFileSync(path: URL | string, encoding: 'utf8'): string;
}
