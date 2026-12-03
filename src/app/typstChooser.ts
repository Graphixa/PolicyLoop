import { open } from '@tauri-apps/plugin-dialog';
import type { TypstSource } from './types';

/** Native file picker for typst.exe. Returns null when cancelled. The backend vets the file. */
export async function chooseTypstExecutable(): Promise<string | null> {
  const picked = await open({
    multiple: false,
    directory: false,
    title: 'Choose typst.exe (Typst 0.13.1)',
    filters: [{ name: 'Typst', extensions: ['exe'] }],
  });
  return typeof picked === 'string' ? picked : null;
}

export const typstSourceLabel: Record<TypstSource, string> = {
  bundled: 'Included with PolicyLoop',
  configured: 'Location you chose',
  environment: 'POLICYLOOP_TYPST environment variable',
  program_files: 'PolicyLoop installation in Program Files',
  none: 'Not found',
};
