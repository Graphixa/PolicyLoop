import { createRoot } from 'react-dom/client';
import '@fontsource-variable/figtree/wght.css';
import '@fontsource-variable/source-serif-4/wght.css';
import '@fontsource-variable/source-serif-4/wght-italic.css';
import './tokens.css';
import './app/app.css';
import { App } from './app/App';
import { tauriApi, type Api } from './app/api';

async function chooseApi(): Promise<Api> {
  const inDesktop = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
  if (!inDesktop && import.meta.env.DEV) {
    // Browser preview during development only: synthetic data, no file access.
    const { demoBackend } = await import('./app/fakeBackend');
    const demo = demoBackend();
    if (new URLSearchParams(location.search).has('open')) await demo.openWorkspace('D:\\Policies\\Private', 'D:\\Policies\\Staff');
    return demo;
  }
  return tauriApi;
}

void chooseApi().then((api) => createRoot(document.getElementById('root')!).render(<App api={api} />));
