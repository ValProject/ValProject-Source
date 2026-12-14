import {invoke, isTauri} from '@tauri-apps/api/core';
import {initializeLanguage} from './i18n';

await initializeLanguage(isTauri(), () => invoke<string>('system_language'));
await import('./main');
