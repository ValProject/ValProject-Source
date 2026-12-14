import { t, language, localizeCatalog, localizeMessage } from './i18n';
import { useState } from 'react';
import { Button, Modal, Select, TextInput, Tooltip } from '@mantine/core';
import catalogData from './catalog.json';
const catalog = localizeCatalog(catalogData);
export type BenchSettings = Record<string, string>;
export const benchCatalog = catalog.filter(item => 'benchmarkGroup' in item) as (typeof catalog[number] & {
    benchmarkGroup: string;
})[];
export const benchProfiles = [{ value: 'Auto', label: t("Auto") }, { value: 'Low end', label: t("Performance") }, { value: 'High end', label: t("Qualité") }, { value: 'Ultra', label: t("Ultra") }];
export const benchmarkSettingLabel = (key: string) => key === 'Profile' ? t("Profil") : benchCatalog.find(s => s.key === key)?.label || key;
export const benchmarkSettingValue = (key: string, value: string) => key === 'Profile' ? benchProfiles.find(p => p.value === value)?.label || value : benchCatalog.find(s => s.key === key)?.options.find(o => o.value === value)?.label || value;
const groups = [['image', t("Affichage")], ['world', t("Monde")], ['effects', t("Effets")], ['system', t("Moteur")]];
export function benchmarkSettings(settings: BenchSettings): BenchSettings {
    const canonical = (item: typeof benchCatalog[number]) => item.options.find(o => o.value.replace(/^★\s*/, '') === (settings[item.key] || '').replace(/^★\s*/, ''))?.value || item.default;
    return { Profile: benchProfiles.some(p => p.value === settings.Profile) ? settings.Profile : 'Auto', ...Object.fromEntries(benchCatalog.map(item => [item.key, canonical(item)])) };
}
export function benchmarkSummary(settings?: BenchSettings) {
    if (!settings)
        return t("Configuration non renseignée");
    const name = (key: string) => benchCatalog.find(s => s.key === key)?.options.find(o => o.value === settings[key])?.label || settings[key];
    return `${benchProfiles.find(p => p.value === settings.Profile)?.label || settings.Profile} · ${name('Resolution')} · ${name('UpscaleQuality')} · FG ${settings.FrameGen || 'Off'}`;
}
export function BenchmarkSettings({ opened, initial, current, onClose, onApply }: {
    opened: boolean;
    initial: BenchSettings;
    current: BenchSettings;
    onClose: () => void;
    onApply: (settings: BenchSettings) => void;
}) {
    const [draft, setDraft] = useState(initial), [group, setGroup] = useState('image'), [query, setQuery] = useState('');
    function preset(value: string) { setDraft(previous => ({ ...previous, Profile: value, ...Object.fromEntries(benchCatalog.filter(item => item.options.some(o => o.value === 'Profile')).map(item => [item.key, 'Profile'])) })); }
    const stable = draft.RendererMode === 'Stable';
    return <Modal opened={opened} onClose={onClose} title={t("Configuration du benchmark")} size={780} className="bench-settings-modal" closeButtonProps={{ 'aria-label': t("Fermer la configuration") }}>
  <p className="bench-settings-note">{t("Ces réglages s’appliquent uniquement aux passes du benchmark. Ta configuration de jeu et tes sauvegardes restent conservées.")}</p>
  <div className="bench-settings-top"><Select label={t("Profil du benchmark")} aria-label={t("Profil du benchmark")} data={benchProfiles} value={draft.Profile} onChange={v => v && preset(v)}/><Button variant="default" onClick={() => setDraft(benchmarkSettings(current))}>{t("Copier mes réglages")}</Button><Button variant="light" onClick={() => setDraft(previous => ({ ...previous, FrameGen: 'Off', FrameRate: 'Uncapped', AntiLag: 'Off' }))}>{t("Mesure sans limite FPS")}</Button></div>
  <TextInput placeholder={t("Rechercher un paramètre")} aria-label={t("Rechercher un paramètre du benchmark")} value={query} onChange={e => setQuery(e.currentTarget.value)}/>
  <div className="benchmark-tabs bench-settings-tabs">{groups.map(([id, label]) => <button type="button" key={id} className={group === id && !query ? 'selected' : ''} onClick={() => { setGroup(id); setQuery(''); }}>{label}</button>)}</div>
  {stable && <p className="bench-settings-warning">{t("Le mode Stabilité désactive la génération d’images et Anti-Lag. Choisis Performance dans Moteur pour les essayer.")}</p>}
  <div className="bench-settings-grid">{benchCatalog.filter(item => query ? `${item.label} ${item.description}`.toLocaleLowerCase(language).includes(query.toLocaleLowerCase(language)) : item.benchmarkGroup === group).map(item => <Select key={item.key} data-benchmark-setting={item.key} label={<Tooltip label={item.description} multiline maw={260}><span>{item.label}</span></Tooltip>} aria-label={t("Benchmark : {0}", item.label)} value={stable && ['FrameGen', 'AntiLag'].includes(item.key) ? 'Off' : draft[item.key]} disabled={stable && ['FrameGen', 'AntiLag'].includes(item.key)} data={item.options} onChange={v => v && setDraft(previous => ({ ...previous, [item.key]: v }))} searchable={item.options.length > 15}/>)}</div>
  <div className="bench-settings-footer"><span>{benchCatalog.length}{t(" paramètres · FPS du jeu mesurés, images générées exclues.")}</span><Button variant="default" onClick={onClose}>{t("Annuler")}</Button><Button onClick={() => onApply({ ...draft, ...(stable ? { FrameGen: 'Off', AntiLag: 'Off' } : {}) })}>{t("Appliquer au benchmark")}</Button></div>
 </Modal>;
}
