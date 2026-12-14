import en from './locales/en.json' with {type: 'json'};
import fr from './locales/fr.json' with {type: 'json'};
import ru from './locales/ru.json' with {type: 'json'};
import pt from './locales/pt.json' with {type: 'json'};
import de from './locales/de.json' with {type: 'json'};
import es from './locales/es.json' with {type: 'json'};

export const supportedLanguages = ['fr', 'en', 'ru', 'pt', 'de', 'es'] as const;
export type Language = typeof supportedLanguages[number];
const dictionaries: Record<Language, Record<string, string>> = {en, fr, ru, pt, de, es};
export const languageNames: Record<Language, string> = {
  fr: 'Français', en: 'English', ru: 'Русский', pt: 'Português', de: 'Deutsch', es: 'Español',
};
export let language: Language = 'en';

export function resolveLanguage(locale: string | null | undefined): Language {
  const primary = (locale || '').trim().toLowerCase().split(/[-_]/)[0];
  return supportedLanguages.includes(primary as Language) ? primary as Language : 'en';
}
export function setLanguage(locale: string | null | undefined) {
  language = resolveLanguage(locale);
  document.documentElement.lang = language;
  document.documentElement.dir = 'ltr';
  return language;
}
export async function initializeLanguage(native: boolean, getSystemLanguage: () => Promise<string>) {
  if (native) {
    try { setLanguage(await getSystemLanguage()); }
    catch { setLanguage('en'); }
  } else {
    setLanguage(navigator.language);
  }
}

export function t(source: string, ...values: unknown[]): string {
  const key = source.trim();
  const translated = dictionaries[language][key] ?? dictionaries.en[key] ?? key;
  const filled = translated.replace(/\{(\d+)\}/g, (token, index: string) =>
    Number(index) < values.length ? String(values[Number(index)] ?? '') : token);
  return source.slice(0, source.length - source.trimStart().length) + filled + source.slice(source.trimEnd().length);
}

const messagePatterns = Object.keys(en).filter(key => /\{\d+\}/.test(key) && key.replace(/\{\d+\}/g, '').length >= 8)
  .sort((a, b) => b.length - a.length).map(key => {
    const indices: number[] = [];
    const expression = key.split(/(\{\d+\})/).map(part => {
      if (/^\{\d+\}$/.test(part)) { indices.push(Number(part.slice(1, -1))); return '(.*?)'; }
      return part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    }).join('');
    return {key, indices, regex: new RegExp('^' + expression + '$', 's')};
  });
export function localizeMessage(source: string): string {
  if (!source || language === 'fr') return source;
  if (source.trim() in en) return t(source);
  for (const pattern of messagePatterns) {
    const match = pattern.regex.exec(source);
    if (match) {
      const values: string[] = [];
      pattern.indices.forEach((index, i) => { values[index] = match[i + 1]; });
      return t(pattern.key, ...values);
    }
  }
  return source;
}

export function localizeCatalog<T>(input: T): T {
  if (Array.isArray(input)) return input.map(localizeCatalog) as T;
  if (input && typeof input === 'object') {
    return Object.fromEntries(Object.entries(input).map(([key, value]) => [key,
      ['label', 'description', 'note', 'detail', 'message'].includes(key) && typeof value === 'string'
        ? localizeMessage(value) : localizeCatalog(value)])) as T;
  }
  return input;
}
