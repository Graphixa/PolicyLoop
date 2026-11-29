import { defineConfig } from 'vitest/config';
export default defineConfig({
  test: { server: { deps: { inline: [/^@tiptap\//] } } },
  resolve: { conditions: ['module', 'browser', 'development'] },
});
