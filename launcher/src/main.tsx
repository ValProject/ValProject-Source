import { t, language, localizeCatalog, localizeMessage, languageNames } from './i18n';
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { MantineProvider, createTheme, Button, ActionIcon, Select, TextInput, Textarea, Switch, SegmentedControl, Tooltip, Modal, Badge, Loader, Progress } from '@mantine/core';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { open, save } from '@tauri-apps/plugin-dialog';
import { Play, Monitor, Gamepad2, Blocks, HardDrive, Wrench, Terminal, LayoutDashboard, FolderOpen, ChevronRight, Minus, Square, X, Search, Settings2, Cpu, Gpu, ArrowUpRight, RefreshCw, Download, FileUp, FileDown, Copy, Check, CircleAlert, Zap, Keyboard, SlidersHorizontal, RotateCcw, Save, Database, Sparkles } from 'lucide-react';
import '@mantine/core/styles.css';
import '@fontsource/inter/latin-400.css';
import '@fontsource/inter/latin-500.css';
import '@fontsource/inter/latin-600.css';
import '@fontsource/inter/latin-700.css';
import '@fontsource/inter/cyrillic-400.css';
import '@fontsource/inter/cyrillic-500.css';
import '@fontsource/inter/cyrillic-600.css';
import '@fontsource/inter/cyrillic-700.css';
import catalogData from './catalog.json';
import './style.css';
import { KeyBindings } from './KeyBindings';
import { TorrentGuide } from './TorrentGuide';
import { SaveSlots, emptyProfiles, type SaveList } from './SaveSlots';
import { Benchmark } from './Benchmark';
import { ModScenario, type ScenarioPick, type ScenarioChoice } from './ModScenario';
import scenarioChoices from './scenario-catalog.json';
import valprojectLogo from './assets/valproject.svg';
import valmodLogo from './assets/valmod-logo.png';
import valmodBanner from './assets/valmod-banner.png';
type Option = {
    value: string;
    label: string;
};
type Setting = {
    key: string;
    label: string;
    description: string;
    page: string;
    default: string;
    options: Option[];
};
type Model = {
    success: boolean;
    settings: Record<string, string>;
    hardware: {
        Gpu: string;
        Cpu: string;
        Gen: string;
        VramGB: number;
        RamGB: number;
        Threads: number;
    };
    version: string;
    root: string;
    cache: string;
    engineReady: boolean;
    gameReady: boolean;
    titleId: string;
    summary: string;
    environment: Record<string, string>;
    messages: string[];
    service?: unknown;
};
type Page = 'launch' | 'graphics' | 'controls' | 'mods' | 'storage' | 'tools' | 'logs' | 'installation' | 'benchmark';
const catalog = localizeCatalog(catalogData) as Setting[];
const byKey = Object.fromEntries(catalog.map(s => [s.key, s]));
const native = isTauri();
const preview: Model = { success: true, settings: { ...Object.fromEntries(catalog.map(s => [s.key, s.default])), Profile: 'Auto', SessionMode: 'Story', SandboxMoney: 'On', SandboxGod: 'Off', SandboxAmmo: 'Off', GameDir: '', Extra: '' }, hardware: { Gpu: t("Disponible dans l’application Windows"), Cpu: t("Le matériel sera détecté au démarrage"), Gen: '—', VramGB: 0, RamGB: 0, Threads: 0 }, version: '2.12.0', root: '', cache: '', engineReady: false, gameReady: false, titleId: '', summary: t("Sélectionnez votre installation du jeu."), environment: {}, messages: [] };
const nav = [{ id: 'launch', label: t("Lancement"), icon: LayoutDashboard }, { id: 'graphics', label: t("Graphismes"), icon: Monitor }, { id: 'controls', label: t("Contrôles"), icon: Gamepad2 }, { id: 'mods', label: t("Mods"), icon: Blocks }, { id: 'installation', label: t("Installation"), icon: Download }, { id: 'storage', label: t("Sauvegardes"), icon: HardDrive }, { id: 'tools', label: t("Outils"), icon: Wrench }, { id: 'benchmark', label: t("Benchmark"), icon: Monitor }, { id: 'logs', label: t("Journal"), icon: Terminal }] as const;
const profiles = [{ value: 'Auto', label: t("Auto") }, { value: 'Low end', label: t("Performance") }, { value: 'High end', label: t("Qualité") }, { value: 'Ultra', label: t("Ultra") }];
const groups: Record<string, string[]> = {
    image: ['Console', 'Resolution', 'Window', 'Upscaler', 'UpscaleQuality', 'FsrVersion', 'FrameRate', 'FrameGen', 'AntiLag', 'Hdr', 'Ultrawide', 'CrashFix'],
    world: ['D_texture_detail', 'D_texture_streaming_quality', 'D_lod_scale', 'D_grass_lod', 'D_small_cull_threshold', 'D_directional_shadow_quality', 'D_reflection_quality', 'D_global_illumination_quality', 'D_hair_gpu_memory_budget'],
    effects: ['D_volumetrics_quality', 'D_particle_quality', 'D_rt_directional_shadows', 'D_rt_dynamic_shadows', 'D_motion_blur', 'Vignette', 'DepthOfField', 'D_upscaler_sharpening', 'D_exposure'],
    system: ['RendererMode', 'StreamBudget', 'Compile', 'CompileThreads', 'WaveWidth', 'Overlay', 'Intro', 'CrashData', 'Theme'],
};
const groupNames: Record<string, string> = { image: t("Affichage"), world: t("Monde"), effects: t("Effets"), system: t("Moteur") };
const theme = createTheme({ fontFamily: 'Inter, sans-serif', primaryColor: 'squir', colors: { squir: ['#fff0f8', '#ffdbed', '#ffc0df', '#ffa1cf', '#f887c1', '#f577b4', '#d95f9d', '#bb4885', '#9d3a6e', '#7c2956'] }, defaultRadius: 2, fontSizes: { xs: '11px', sm: '12px', md: '13px', lg: '15px', xl: '18px' }, components: { Button: Button.extend({ defaultProps: { size: 'xs', radius: 2 } }), Select: Select.extend({ defaultProps: { size: 'xs', radius: 2, allowDeselect: false, comboboxProps: { withinPortal: true, shadow: 'md', offset: 4 } } }), TextInput: TextInput.extend({ defaultProps: { size: 'xs', radius: 2 } }), Tooltip: Tooltip.extend({ defaultProps: { withArrow: true, openDelay: 450, color: '#303039', fz: 11 } }), Modal: Modal.extend({ defaultProps: { radius: 3, centered: true, overlayProps: { blur: 3, backgroundOpacity: 0.65 } } }) } });
function Panel({ title, icon: Icon, action, children, className = '' }: {
    title: string;
    icon?: React.ElementType;
    action?: React.ReactNode;
    children: React.ReactNode;
    className?: string;
}) { return <section className={`panel ${className}`}><div className="panel-heading"><span>{Icon && <Icon size={13}/>} {title}</span>{action}</div>{children}</section>; }
function App() {
    const [model, setModel] = useState<Model>(preview);
    const modelRef = useRef(model);
    modelRef.current = model;
    const [loaded, setLoaded] = useState(!native), [page, setPage] = useState<Page>('launch'), [tab, setTab] = useState('image'), [toolTab, setToolTab] = useState('maintenance');
    const [scan, setScan] = useState<{
        candidates: {
            path: string;
            executable: string;
            titleId: string;
            complete: boolean;
        }[];
        scanned: number;
        elapsedSeconds: number;
        limited: boolean;
    } | null>(null);
    const [torrentOpen, setTorrentOpen] = useState(false), [setupOffer, setSetupOffer] = useState(false);
    const offered = useRef(false);
    useEffect(() => {
        if (native && loaded && !model.gameReady && !offered.current) {
            offered.current = true;
            setSetupOffer(true);
        }
    }, [native, loaded, model.gameReady]);
    const [diagnostic, setDiagnostic] = useState<{
        checks: {
            id: string;
            label: string;
            status: string;
            detail: string;
        }[];
        vendor: string;
        driver: string;
        ready: boolean;
    } | null>(null);
    const [query, setQuery] = useState(''), [notice, setNotice] = useState(''), [error, setError] = useState(false), [busy, setBusy] = useState(''), [saving, setSaving] = useState(false), [running, setRunning] = useState(false), [log, setLog] = useState(''), [logFile, setLogFile] = useState('');
    const [sessionControl, setSessionControl] = useState({ canStop: false, sessionId: '', sessionPid: 0, stopReason: '' });
    const [stopConfirm, setStopConfirm] = useState<{
        id: string;
        pid: number;
    } | null>(null);
    const [confirm, setConfirm] = useState<{
        title: string;
        body: string;
        run: () => void;
    } | null>(null);
    const [preferences, setPreferences] = useState(false), [accent, setAccent] = useState(({ 'blue': 'vice', 'silver': 'peach' }[localStorage.getItem('squir-accent') || ''] || localStorage.getItem('squir-accent') || 'vice'));
    const [tuneDialog, setTuneDialog] = useState(false), [tuneFps, setTuneFps] = useState('60');
    const [bindingEditor, setBindingEditor] = useState(false), [bindings, setBindings] = useState(''), [bindingPath, setBindingPath] = useState(''), [bindingLabels, setBindingLabels] = useState<Record<string, string>>({});
    const pending = useRef<Record<string, string>>({}), drafts = useRef<Record<string, string>>({}), timer = useRef<ReturnType<typeof setTimeout> | null>(null), queue = useRef<Promise<void>>(Promise.resolve());
    const pathRef = useRef<HTMLInputElement>(null), searchRef = useRef<HTMLInputElement>(null);
    const toast = useCallback((text: string, failed = false) => { setNotice(localizeMessage(text.replace(/jaxe/gi, 'ValProject'))); setError(failed); }, []);
    const apply = useCallback((next: Model) => {
        setModel({ ...next, settings: { ...next.settings, Extra: (next.settings.Extra || '').replace(/JAXE_/g, 'VALPROJECT_'), ...drafts.current } });
        if (next.messages?.length)
            toast(next.messages.map(localizeMessage).join(' · '));
    }, [toast]);
    const rpc = useCallback(async (operation: string, payload: Record<string, unknown> = {}) => invoke<Model>('request', { operation, payload }), []);
    const flush = useCallback(async () => {
        if (timer.current) {
            clearTimeout(timer.current);
            timer.current = null;
        }
        const patch = pending.current;
        pending.current = {};
        if (!Object.keys(patch).length) {
            await queue.current;
            return;
        }
        if (!native) {
            drafts.current = {};
            setSaving(false);
            return;
        }
        setSaving(true);
        const work = queue.current.then(async () => {
            try {
                const next = await rpc('save', { patch });
                for (const [key, value] of Object.entries(patch)) {
                    if (drafts.current[key] === value)
                        delete drafts.current[key];
                    if (pending.current[key] === value)
                        delete pending.current[key];
                }
                apply(next);
                toast(t("Réglages enregistrés."));
            }
            catch (e) {
                for (const [key, value] of Object.entries(patch)) {
                    if (drafts.current[key] === value && !(key in pending.current))
                        pending.current[key] = value;
                }
                toast(String(e), true);
            }
            finally {
                setSaving(Object.keys(drafts.current).length > 0);
            }
        });
        queue.current = work;
        await work;
    }, [apply, rpc, toast]);
    function change(key: string, value: string) {
        setModel(m => ({ ...m, settings: { ...m.settings, [key]: value } }));
        pending.current[key] = value;
        drafts.current[key] = value;
        setSaving(true);
        if (timer.current)
            clearTimeout(timer.current);
        timer.current = setTimeout(() => void flush(), 400);
    }
    const refresh = useCallback(async () => {
        if (!native)
            return;
        await flush();
        try {
            apply(await rpc('snapshot'));
            setLoaded(true);
        }
        catch (e) {
            toast(String(e), true);
            setLoaded(true);
        }
    }, [apply, flush, rpc, toast]);
    useEffect(() => { void refresh(); }, []);
    useEffect(() => {
        if (!native || !loaded)
            return;
        let last = 0;
        const focused = () => {
            if (!busy && Date.now() - last > 3000) {
                last = Date.now();
                void refresh();
            }
        };
        window.addEventListener('focus', focused);
        return () => window.removeEventListener('focus', focused);
    }, [loaded, busy, refresh]);
    useEffect(() => {
        if (!native)
            return;
        let active = true;
        const poll = async () => {
            try {
                const s = await invoke<{
                    running: boolean;
                    log: string;
                    logFile: string;
                    canStop?: boolean;
                    sessionId?: string;
                    sessionPid?: number;
                    stopReason?: string;
                }>('status');
                if (active) {
                    setRunning(s.running);
                    setSessionControl({ canStop: !!s.canStop, sessionId: s.sessionId || '', sessionPid: s.sessionPid || 0, stopReason: s.stopReason || '' });
                    setLog(s.log.replace(/jaxe/gi, 'ValProject'));
                    setLogFile(s.logFile || '');
                }
            }
            catch { }
        };
        void poll();
        const resume = () => void poll();
        window.addEventListener('focus', resume);
        document.addEventListener('visibilitychange', resume);
        const id = setInterval(resume, 2500);
        return () => { active = false; clearInterval(id); window.removeEventListener('focus', resume); document.removeEventListener('visibilitychange', resume); };
    }, []);
    useEffect(() => {
        const key = (event: KeyboardEvent) => {
            if ((event.ctrlKey || event.metaKey) && event.key === 'f') {
                event.preventDefault();
                searchRef.current?.focus();
            }
            if (event.key === 'Escape')
                setQuery('');
        };
        window.addEventListener('keydown', key);
        return () => window.removeEventListener('keydown', key);
    }, []);
    useEffect(() => { document.documentElement.dataset.accent = accent; localStorage.setItem('squir-accent', accent); }, [accent]);
    useEffect(() => {
        if (!notice || error)
            return;
        const id = setTimeout(() => setNotice(''), 6500);
        return () => clearTimeout(id);
    }, [notice, error]);
    async function operation(name: string, work: () => Promise<void>) {
        if (busy)
            return;
        await flush();
        if (Object.keys(pending.current).length) {
            toast(t("Enregistrez les réglages avant de continuer."), true);
            return;
        }
        setBusy(name);
        setNotice('');
        try {
            await work();
        }
        catch (e) {
            toast(String(e), true);
        }
        finally {
            setBusy('');
        }
    }
    const modded = model.settings.SessionMode === 'Modded';
    const [savePicker, setSavePicker] = useState(false), [gameSaves, setGameSaves] = useState<SaveList>(emptyProfiles('Story')), [selectedSave, setSelectedSave] = useState(1);
    const [saveLoading, setSaveLoading] = useState(false);
    const [scenarioOpen, setScenarioOpen] = useState(false);
    async function prepareScenario(pick: ScenarioPick) {
        if (!native) {
            toast(t("La préparation des sauvegardes est disponible dans l’application Windows."));
            return false;
        }
        let prepared = false;
        await operation(t("Préparation de la partie moddée"), async () => { const result = await rpc('modscenario', { action: 'prepare', mode: 'Modded', number: selectedSave, ...pick }); apply(result); await loadGameSaves('Modded'); toast(t("Point de reprise préparé. Choisissez Charger pour lancer la partie.")); prepared = true; });
        return prepared;
    }
    async function loadGameSaves(mode: 'Story' | 'Modded') {
        setSaveLoading(true);
        try {
            const list = native ? (await rpc('savegame', { mode, action: 'list' })).service as SaveList : emptyProfiles(mode);
            setGameSaves(list);
            return list;
        }
        catch (e) {
            toast(String(e), true);
            throw e;
        }
        finally {
            setSaveLoading(false);
        }
    }
    function prepareLaunch() {
        void operation(t("Lecture des sauvegardes"), async () => { const mode = modded ? 'Modded' : 'Story'; await loadGameSaves(mode); setSelectedSave(Number(model.settings[mode + 'Slot']) || 1); setSavePicker(true); });
    }
    async function renameGameSave(number: number, name: string) {
        await operation(t("Nom de la sauvegarde"), async () => {
            if (native) {
                const result = await rpc('savegame', { mode: gameSaves.mode, action: 'rename', number, name });
                setGameSaves(result.service as SaveList);
            }
            else
                setGameSaves(previous => ({ ...previous, slots: previous.slots.map(slot => slot.number === number ? { ...slot, name, label: name.trim() || `${gameSaves.mode === 'Story' ? t("Histoire") : t("Partie moddée")} ${number}` } : slot) }));
        });
    }
    function resetGameSave(number: number) {
        dangerous(t("Recommencer cet emplacement ?"), t("La progression actuelle sera archivée à part. Les autres emplacements sont conservés."), () => void operation(t("Nouvelle partie"), async () => {
            if (native) {
                const result = await rpc('savegame', { mode: gameSaves.mode, action: 'reset', number });
                setGameSaves(result.service as SaveList);
            }
        }));
    }
    useEffect(() => {
        if (page === 'storage' && loaded)
            void loadGameSaves(modded ? 'Modded' : 'Story').catch(() => { });
    }, [page, modded, loaded]);
    function selectSession(mode: string) {
        void operation(t("Changement de partie"), async () => {
            if (native)
                apply(await rpc('session', { mode }));
            else
                setModel(m => ({ ...m, settings: { ...m.settings, SessionMode: mode, Mods: mode === 'Modded' ? 'On' : 'Off', ModMenu: mode === 'Modded' ? 'On' : 'Off', Kerosene: 'Off', Multiplayer: 'Off' } }));
        });
    }
    function selectProfile(profile: string) {
        if (!native && profile === 'Detect') {
            toast(t("La détection du matériel est disponible dans l’application Windows."));
            return;
        }
        void operation(t("Application du profil"), async () => {
            if (native)
                apply(await rpc('profile', { profile }));
            else {
                setModel(m => ({ ...m, settings: { ...m.settings, Profile: profile, ...Object.fromEntries(catalog.filter(s => s.options.some(o => o.value === 'Profile')).map(s => [s.key, 'Profile'])) } }));
            }
        });
    }
    async function run(action: string, argument?: string) {
        if (!native) {
            toast(t("Cette action est disponible dans l’application Tauri."));
            return;
        }
        await operation(t("Opération en cours"), async () => {
            const result = await rpc('action', { action, argument });
            apply(result);
            if (!result.messages?.length)
                toast(action === 'Launch' ? t("Démarrage du moteur demandé.") : t("Opération terminée."));
        });
    }
    async function stopGame(session: {
        id: string;
        pid: number;
    }) {
        await operation(t("Sauvegarde et fermeture"), async () => {
            const result = await rpc('action', { action: 'Stop', sessionId: session.id, processId: session.pid });
            apply(result);
            setRunning(false);
            setSessionControl({ canStop: false, sessionId: '', sessionPid: 0, stopReason: '' });
            toast(t("Partie sauvegardée. Jeu fermé."));
        });
    }
    async function scanInstallation(root?: string) {
        if (!native) {
            toast(t("La recherche locale est disponible dans l’application Windows."));
            return;
        }
        await operation(t("Recherche des installations locales"), async () => { const result = await rpc('discover', { root }); setScan(result.service as typeof scan); toast(t("Recherche locale terminée.")); });
    }
    async function inspectInstallation() {
        if (!native) {
            toast(t("Le diagnostic matériel est disponible dans l’application Windows."));
            return;
        }
        await operation(t("Vérification de l’installation"), async () => { const result = await rpc('diagnostic'); setDiagnostic(localizeCatalog(result.service as typeof diagnostic)); toast(t("Diagnostic actualisé.")); });
    }
    async function scanFolder() {
        if (!native)
            return;
        const root = await open({ directory: true, multiple: false, title: t("Dossier parent de vos installations locales") });
        if (typeof root === 'string')
            await scanInstallation(root);
    }
    async function useInstallation(path: string) { change('GameDir', path); await flush(); await refresh(); await inspectInstallation(); }
    async function pickGame() {
        if (!native) {
            toast(t("Ouvrez l’application pour choisir votre dossier."));
            return;
        }
        const path = await open({ directory: true, multiple: false, title: t("Dossier contenant MicrosoftGame.Config") });
        if (typeof path === 'string') {
            change('GameDir', path);
            await flush();
            await refresh();
        }
    }
    async function choose(action: string, kind: 'file' | 'folder' | 'save', title: string, defaultPath?: string) {
        if (!native) {
            toast(t("Disponible dans l’application Windows."));
            return;
        }
        const path = kind === 'save' ? await save({ title, defaultPath, filters: action === 'Export' ? [{ name: 'Réglages ValProject', extensions: ['ini'] }] : action === 'ExportDiagnostic' ? [{ name: 'Diagnostic JSON', extensions: ['json'] }] : [{ name: 'Archive ZIP', extensions: ['zip'] }] }) : await open({ directory: kind === 'folder', multiple: false, title, defaultPath, filters: kind === 'file' ? [{ name: 'Réglages ou sauvegarde', extensions: action === 'Import' ? ['ini'] : ['zip', 'exe'] }] : undefined });
        if (typeof path === 'string')
            await run(action, path);
    }
    function folder(kind: string) {
        if (native)
            void invoke('open_folder', { kind }).catch(e => toast(String(e), true));
        else
            toast(t("Disponible dans l’application Windows."));
    }
    async function slot(mode: 'save' | 'load', number: number) {
        if (!native) {
            toast(t("Les configurations sont enregistrées dans l’application."));
            return;
        }
        await operation(t("Configuration"), async () => { apply(await rpc('slot', { mode, number })); toast(mode === 'save' ? t("Slot {0} enregistré.", number) : t("Slot {0} chargé.", number)); });
    }
    async function editBindings() {
        if (!native) {
            setBindings(t("# Aperçu des commandes clavier et souris.\n"));
            setBindingEditor(true);
            return;
        }
        await operation(t("Lecture des touches"), async () => {
            const result = await invoke<{
                text: string;
                path: string;
                labels: Record<string, string>;
            }>('bindings', { text: null });
            setBindings(result.text);
            setBindingLabels(result.labels || {});
            setBindingPath(result.path);
            setBindingEditor(true);
        });
    }
    async function saveBindings() { await operation(t("Enregistrement des touches"), async () => { await invoke('bindings', { text: bindings }); setBindingEditor(false); toast(t("Touches enregistrées. Les réglages F10 restent accessibles en jeu.")); }); }
    const profileName = profiles.find(p => p.value === model.settings.Profile)?.label || model.settings.Profile;
    const field = (key: string) => { const entry = byKey[key]; return <div className="setting" key={key} data-setting={key}><Tooltip label={entry.description} position="top-start"><label htmlFor={`setting-${key}`}>{entry.label}</label></Tooltip><Select id={`setting-${key}`} aria-label={entry.label} data={entry.options} value={entry.options.find(o => o.value === model.settings[key] || o.value.replace(/^★\s*/, '') === model.settings[key]?.replace(/^★\s*/, ''))?.value || null} onChange={v => v && change(key, v)} disabled={!!busy || !loaded || (model.settings.RendererMode === 'Stable' && ['FrameGen', 'AntiLag'].includes(key))} maxDropdownHeight={240}/></div>; };
    const action = (title: string, subtitle: string, icon: React.ElementType, fn: () => void, button = t("Ouvrir")) => { const Icon = icon; return <div className="action-row" key={title}><div className="action-icon"><Icon size={16}/></div><div><strong>{title}</strong><small>{subtitle}</small></div><Button variant="default" disabled={!!busy} onClick={fn} rightSection={<ChevronRight size={12}/>}>{button}</Button></div>; };
    const dangerous = (title: string, body: string, fn: () => void) => setConfirm({ title, body, run: fn });
    const matches = query.trim() ? catalog.filter(s => query.toLocaleLowerCase(language).trim().split(/\s+/).every(word => (s.label + ' ' + s.description + ' ' + s.key).toLocaleLowerCase(language).includes(word))) : [];
    function go(p: Page) { setPage(p); setQuery(''); }
    function gotoSetting(key: string) {
        setQuery('');
        if (byKey[key].page === 'controls')
            setPage('controls');
        else if (byKey[key].page === 'mods')
            setPage('mods');
        else {
            setPage('graphics');
            setTab(Object.keys(groups).find(g => groups[g].includes(key)) || 'image');
        }
        setTimeout(() => document.getElementById(`setting-${key}`)?.focus(), 100);
    }
    const current = nav.find(n => n.id === page)!;
    return <div className="app-shell">

    <header className="titlebar" data-tauri-drag-region onDoubleClick={() => native && void getCurrentWindow().toggleMaximize()}><div className="title-brand" data-tauri-drag-region><img className="title-logo" src={valprojectLogo} alt=""/><span>{t("ValProject ")}<em>{t("by Squirr")}</em></span><i>{t("LAUNCHER")}</i></div><div className="window-controls"><button aria-label={t("Réduire")} onClick={() => native && void getCurrentWindow().minimize()}><Minus size={13}/></button><button aria-label={t("Agrandir")} onClick={() => native && void getCurrentWindow().toggleMaximize()}><Square size={11}/></button><button aria-label={t("Fermer")} onClick={() => native && void flush().then(() => {
            if (!Object.keys(pending.current).length)
                void getCurrentWindow().close();
        })}><X size={15}/></button></div></header>

    <aside className="sidebar"><div className="brand"><img className="brand-logo" src={valprojectLogo} alt={t("Logo ValProject")}/><div><b>{t("Val")}<span>{t("Project")}</span></b><small>{t("by Squirr")}</small></div></div><div className="nav-caption">{t("VOTRE ESPACE")}</div><nav>{nav.map(({ id, label, icon: Icon }) => <button key={id} className={page === id && !query ? 'active' : ''} onClick={() => go(id)}><Icon size={15}/><span>{label}</span>{page === id && !query && <span className="nav-active"/>}</button>)}</nav><div className="sidebar-bottom"><div className="engine-badge"><span className="status-dot"/>{t("VALPROJECT ")}<small>{t("LOCAL")}</small></div><button className="preferences-link" onClick={() => setPreferences(true)}><Settings2 size={14}/>{t(" Préférences")}</button><div className="edition">{t("VALPROJECT ")}<span>2.12.0</span></div></div></aside>

    <main className="main"><div className="page-header"><div><div className="breadcrumb">{t("ESPACE DE JEU ")}<ChevronRight size={10}/> {current.label.toUpperCase()}</div><h1>{query ? t("Rechercher") : current.label}</h1></div><TextInput ref={searchRef} value={query} onChange={e => setQuery(e.currentTarget.value)} placeholder={t("Rechercher un réglage")} aria-label={t("Rechercher un réglage")} leftSection={<Search size={13}/>} rightSection={<kbd>{t("⌃ F")}</kbd>} className="search"/></div>

      {notice && <div className={`notice ${error ? 'error' : ''}`} role="status">{error ? <CircleAlert size={13}/> : <Check size={13}/>}<span>{notice}</span><button aria-label={t("Masquer le message")} onClick={() => setNotice('')}><X size={12}/></button></div>}

      <div className="page-content" aria-busy={!!busy || !loaded}>

      {query ? <Panel title={t("{0} résultat(s)", matches.length)} icon={Search} className="search-results"><div className="search-results-grid">{matches.map(s => <button key={s.key} onClick={() => gotoSetting(s.key)}><span><b>{s.label}</b><small>{s.description}</small></span><ArrowUpRight size={14}/></button>)}{!matches.length && <p className="empty">{t("Aucun réglage ne correspond à cette recherche.")}</p>}</div></Panel> : <>

      {page === 'launch' && <div className="launch-layout"><div className="game-path"><FolderOpen size={16}/><div className="path-copy"><small>{t("DOSSIER DU JEU")}</small><input ref={pathRef} aria-label={t("Dossier du jeu")} value={model.settings.GameDir || ''} placeholder={t("Sélectionnez votre installation…")} onChange={e => change('GameDir', e.currentTarget.value)} onBlur={() => void flush()}/></div><span className={`path-status ${model.gameReady ? 'valid' : ''}`}>{model.gameReady ? <><Check size={12}/>{t(" Détecté")}</> : t("Non configuré")}</span><Button variant="default" onClick={() => void pickGame()} disabled={!!busy}>{t("Parcourir")}</Button></div>

        <div className="dashboard-grid"><Panel title={t("LANCEMENT RAPIDE")} icon={Zap} action={<Badge size="xs" variant="light">{modded ? t("MODDÉ · F5") : t("HISTOIRE")}</Badge>} className="quick-play"><div className="runner"><div className="runner-icon"><img src={valmodLogo} alt={t("Logo ValMod")}/></div><div className="session-choice"><SegmentedControl aria-label={t("Type de partie")} fullWidth size="xs" data={[{ value: 'Story', label: t("Mode histoire") }, { value: 'Modded', label: t("Partie moddée") }]} value={modded ? 'Modded' : 'Story'} onChange={selectSession} disabled={!!busy || running || !loaded}/><p>{modded ? t("Sauvegardes séparées · menu F5 · options dans Mods") : t("Progression vierge ou reprise · aucun mod")}</p></div><Tooltip label={t("Détecter les réglages adaptés au matériel")}><ActionIcon aria-label={t("Détecter les meilleurs réglages")} variant="default" onClick={() => selectProfile('Detect')} disabled={!!busy}><Sparkles size={14}/></ActionIcon></Tooltip></div><div className="profile-line"><span>{t("PROFIL")}</span><SegmentedControl size="xs" data={profiles} value={model.settings.Profile} onChange={selectProfile} disabled={!!busy} fullWidth/></div><div className="quick-settings">{['Console', 'Resolution', 'Upscaler', 'UpscaleQuality', 'FrameRate', 'FrameGen'].map(field)}</div><div className="quick-actions" title={model.settings.RendererMode === 'Stable' ? t("Profil Stabilité : génération d’images et Anti-Lag désactivés. Modifiable dans Graphismes → Moteur.") : undefined}><Button variant="default" leftSection={<Cpu size={13}/>} onClick={() => void run('Compile')} disabled={!!busy}>{t("Compiler les shaders")}</Button><button className="text-link" onClick={() => go('graphics')}>{t("Tous les réglages ")}<ArrowUpRight size={12}/></button></div></Panel>

        <div className="dashboard-side"><Panel title={t("VOTRE MACHINE")} icon={Gpu}><div className="hardware"><b title={model.hardware.Gpu}>{model.hardware.Gpu}</b><small title={model.hardware.Cpu}>{model.hardware.Cpu}</small><div className="hardware-stats"><span><b>{model.hardware.VramGB || '—'}</b>{t(" Go VRAM")}</span><span><b>{model.hardware.RamGB || '—'}</b>{t(" Go RAM")}</span><span><b>{model.hardware.Threads || '—'}</b>{t(" threads")}</span></div></div></Panel><Panel title={t("ÉTAT DE L’INSTALLATION")} icon={Check}><div className="readiness"><div><span>{t("Moteur")}</span><b className={model.engineReady ? 'good' : 'muted'}>{model.engineReady ? t("Installé") : 'Introuvable'}</b></div><div><span>{t("Fichiers du jeu")}</span><b className={model.gameReady ? 'good' : 'muted'}>{model.gameReady ? t("Détectés") : t("À sélectionner")}</b></div><div><span>{t("Profil actif")}</span><b>{profileName}</b></div></div><div className="folder-shortcuts"><Tooltip label={t("Ouvrir le dossier du jeu")}><ActionIcon aria-label={t("Ouvrir le dossier du jeu")} variant="default" onClick={() => folder('game')}><FolderOpen size={14}/></ActionIcon></Tooltip><Tooltip label={t("Sauvegardes")}><ActionIcon aria-label={t("Ouvrir les sauvegardes")} variant="default" onClick={() => folder('data')}><Database size={14}/></ActionIcon></Tooltip><Tooltip label={t("Dossier des mods")}><ActionIcon aria-label={t("Ouvrir les mods")} variant="default" onClick={() => folder('mods')}><Blocks size={14}/></ActionIcon></Tooltip><Button variant="subtle" size="compact-xs" onClick={() => go('tools')}>{t("Outils ")}<ChevronRight size={11}/></Button></div></Panel></div></div>

        <Panel title={t("CONSOLE")} icon={Terminal} action={<button className="text-link" onClick={() => go('logs')}>{t("Voir le journal ")}<ArrowUpRight size={11}/></button>} className="console-preview"><pre>{log ? log.split('\n').slice(-4).join('\n') : native ? t("Aucune session enregistrée. Les messages du moteur apparaîtront ici.") : t("Aperçu navigateur · ouvrez l’application Tauri pour connecter le moteur.")}</pre></Panel>

      </div>}

      {page === 'graphics' && <div className="settings-layout"><div className="subtabs">{Object.entries(groupNames).map(([id, label]) => <button key={id} className={tab === id ? 'selected' : ''} onClick={() => setTab(id)}>{label}<span>{groups[id].length}</span></button>)}<span className="subtab-note">{t("« Du profil » suit votre profil actif.")}</span></div><Panel title={tab === 'image' ? t("AFFICHAGE ET PERFORMANCES") : tab === 'world' ? t("DÉTAIL DU MONDE") : tab === 'effects' ? t("EFFETS VISUELS") : t("OPTIONS DU MOTEUR")} icon={SlidersHorizontal} action={<span className="tiny-label">{profileName}</span>} className="settings-panel"><div className="settings-grid">{groups[tab].map(field)}</div>{tab === 'system' && <div className="advanced-switches"><label>{t("Variables avancées")}</label><Textarea aria-label={t("Variables avancées")} value={model.settings.Extra || ''} onChange={e => change('Extra', e.currentTarget.value)} placeholder={t("VALPROJECT_OPTION=valeur;VALPROJECT_AUTRE=valeur")} rows={2} disabled={!!busy}/><small>{t("Séparez les variables par des points-virgules.")}</small></div>}<div className="panel-footnote"><SlidersHorizontal size={12}/>{t(" Les réglages s’appliquent au prochain lancement. Les choix F10 sont relus à l’actualisation.")}</div></Panel></div>}

      {page === 'controls' && <div className="two-columns"><Panel title={t("PÉRIPHÉRIQUES")} icon={Gamepad2}><div className="vertical-fields">{['Controls', 'Prompts', 'FirstPerson'].map(field)}</div><Button variant="default" leftSection={<Keyboard size={14}/>} onClick={() => void editBindings()} disabled={!!busy}>{t("Modifier les touches")}</Button><p className="muted-note">{t("En jeu : ouvre le menu pause puis les paramètres. Le bouton Clavier / souris de ValProject ouvre les touches dans la fenêtre du jeu. Le fichier utilisé est partagé avec ce lanceur.")}</p></Panel><Panel title={t("RACCOURCIS DU JEU")} icon={Keyboard}><div className="key-guide">{[['F9', 'Overlay de performances'], ['F10', t("Réglages et touches en direct")], ['F5', t("Menu ValMod")], ['F7', 'Multijoueur sixm'], ['F12', t("Menu Kerosene")], ['V', t("Changer de caméra")]].map(([key, label]) => <div key={key}><kbd>{key}</kbd><span>{label}</span></div>)}</div><div className="info-box"><b>{t("D-pad au clavier")}</b><p>{t("Réglez DpadModifier pour transformer les touches de déplacement en croix directionnelle pendant son maintien.")}</p></div></Panel></div>}

      {page === 'mods' && <div className="two-columns mods-page"><Panel title={t("MODS ET CONTENU")} icon={Blocks}><div className="switch-list">{['Mods', 'ModMenu', 'Kerosene', 'Multiplayer', 'Ultimate'].map(key => <div className="switch-row" key={key} data-setting={key}><Tooltip label={byKey[key].description}><label htmlFor={`setting-${key}`}>{byKey[key].label}</label></Tooltip><Switch id={`setting-${key}`} aria-label={byKey[key].label} checked={key === 'Ultimate' ? model.settings[key] === 'On' : modded && key !== 'Multiplayer' && (key === 'Mods' || key === 'ModMenu' || model.settings[key] === 'On')} onChange={e => change(key, e.currentTarget.checked ? 'On' : 'Off')} size="xs" disabled={!!busy || running || (key !== 'Ultimate' && (!modded || key !== 'Kerosene'))}/></div>)}</div><div className="info-box"><b>{modded ? t("Session solo moddée") : t("Mode histoire")}</b><p>{modded ? t("ValMod et le chargement des mods sont actifs. Le multijoueur reste désactivé pour cette partie.") : t("Choisissez Partie moddée dans Lancement pour activer le menu et ses options.")}</p></div><div className="row-buttons"><Button variant="default" onClick={() => folder('mods')} leftSection={<FolderOpen size={13}/>}>{t("Dossier mods")}</Button><Button variant="default" onClick={() => folder('scripts')}>{t("Scripts Luau")}</Button></div></Panel><Panel title={t("OPTIONS DE LA PARTIE MODDÉE")} icon={Sparkles} action={<Badge size="xs" variant="light">{t("F5")}</Badge>}><div className="mod-brand" style={{ backgroundImage: `url(${valmodBanner})` }}><img src={valmodLogo} alt={t("Logo ValMod")}/><div><b>{t("ValMod")}</b><small>{t("by Squirr · F5")}</small></div></div><div className="switch-list">{[['SandboxMoney', t("Argent illimité")], ['SandboxGod', t("Invincibilité")], ['SandboxAmmo', t("Munitions illimitées")]].map(([key, label]) => <div className="switch-row" key={key}><label htmlFor={`sandbox-${key}`}>{label}</label><Switch id={`sandbox-${key}`} aria-label={label} size="xs" checked={model.settings[key] === 'On'} disabled={!modded || !!busy || running} onChange={e => change(key, e.currentTarget.checked ? 'On' : 'Off')}/></div>)}</div><div className="info-box"><b>{t("Tout le menu ValMod · F5 en jeu")}</b><p>{t("Véhicules, armes, téléportation, météo et joueur. L’argent est réapprovisionné chaque seconde : portefeuille 20 000 $, banque et réserve 10 M$ (banque à 1 milliard avec le scénario dédié). Les options s’appliquent au prochain lancement.")}</p></div><div className="row-buttons"><Button variant="default" disabled={!!busy || running} onClick={() => void run('UpdateVise')}>{t("Vérifier ValMod")}</Button><Button variant="default" disabled={!!busy || running} onClick={() => void run('UpdateKerosene')}>{t("Kerosene")}</Button><Button variant="default" disabled={!modded || !!busy || running} onClick={prepareLaunch}>{t("Point de départ")}</Button></div></Panel></div>}

      {page === 'installation' && <div className="installation-page"><Panel title={t("INSTALLATION LOCALE DU JEU")} icon={HardDrive} action={<Button variant="light" size="compact-xs" onClick={() => setTorrentOpen(true)} leftSection={<Download size={12}/>}>{t("Assistant torrent")}</Button>}><div className="installation-intro"><b>{t("Retrouver une installation complète")}</b><p>{t("Le loader recherche les dossiers locaux et vérifie leur configuration. Si les fichiers sont absents, ouvre l’assistant pour préparer ton client torrent ou sélectionne ton installation complète.")}</p></div><div className="installation-actions"><Button onClick={() => void scanInstallation()} disabled={!!busy} leftSection={<Search size={13}/>}>{t("Détecter automatiquement")}</Button><Button variant="default" onClick={() => void scanFolder()} disabled={!!busy}>{t("Choisir un dossier parent")}</Button><Button variant="default" onClick={() => void pickGame()} disabled={!!busy}>{t("Sélectionner le jeu")}</Button><Button variant="default" onClick={() => void inspectInstallation()} disabled={!!busy}>{t("Vérifier")}</Button></div><div className="installation-results">{scan?.candidates.map(candidate => <div className="installation-candidate" key={candidate.path}><span className={candidate.complete ? 'good' : 'muted'}>{candidate.complete ? <Check size={15}/> : <CircleAlert size={15}/>}</span><div><b>{candidate.complete ? t("Installation détectée") : t("Exécutable manquant")}</b><small title={candidate.path}>{candidate.path}</small><small>{candidate.executable} · {candidate.titleId}</small></div><Button variant="default" disabled={!!busy || !candidate.complete} onClick={() => void useInstallation(candidate.path)}>{t("Utiliser")}</Button></div>) || <p className="diagnostic-empty">{t("Aucune recherche lancée. Votre dossier actuel est conservé.")}</p>}{scan && !scan.candidates.length && <p className="diagnostic-empty">{t("Aucune installation trouvée dans les dossiers examinés.")}</p>}</div><p className="diagnostic-caption">{busy === t('Recherche des installations locales') ? 'Recherche locale en cours…' : scan ? t("{0} dossiers examinés en {1} s{2}", scan.scanned, scan.elapsedSeconds, scan.limited ? t(" · recherche limitée, choisissez un dossier parent plus précis.") : '') : t("Recherche bornée aux dossiers locaux sélectionnés, sans téléchargement du jeu.")}</p></Panel><Panel title={t("VÉRIFICATION ET COMPOSANTS")} icon={Wrench}><div className="install-checks">{(diagnostic?.checks.slice(0, 4) || [{ id: 'manifest', label: t("Configuration du jeu"), status: model.gameReady ? 'ok' : 'warning', detail: 'MicrosoftGame.Config' }, { id: 'game', label: t("Exécutable du jeu"), status: model.gameReady ? 'ok' : 'warning', detail: model.gameReady ? t("Détecté dans le dossier sélectionné") : t("À vérifier") }, { id: 'engine', label: t("Moteur"), status: model.engineReady ? 'ok' : 'warning', detail: 'bin/ValProject.Engine.exe' }]).map(check => <div className="diagnostic-check" key={check.id}><span className={check.status}>{check.status === 'ok' ? <Check size={14}/> : <CircleAlert size={14}/>}</span><div><b>{check.label}</b><small>{check.detail}</small></div></div>)}</div><div className="installation-actions"><Button variant="default" disabled={!!busy} onClick={() => void run('UpdateDirectX')}>{t("Réparer DirectX du moteur")}</Button><Button variant="default" onClick={() => { go('tools'); setToolTab('diagnostic'); }}>{t("Diagnostic complet")}</Button></div></Panel></div>}
      {page === 'storage' && <div className="storage-layout"><Panel title={t("MES SAUVEGARDES")} icon={Database} action={<Badge size="xs" variant="light">{t("2 HISTOIRE · 2 MODDÉES")}</Badge>}><div className="save-storage-head"><SegmentedControl aria-label={t("Mode des sauvegardes")} size="xs" value={gameSaves.mode} data={[{ value: 'Story', label: t("Mode histoire") }, { value: 'Modded', label: t("Partie moddée") }]} onChange={value => { setSelectedSave(1); void loadGameSaves(value as 'Story' | 'Modded').catch(() => { }); }}/><small>{t("Chaque emplacement conserve sa propre progression.")}</small></div><SaveSlots list={gameSaves} selected={selectedSave} onSelect={setSelectedSave} onRename={renameGameSave} onReset={resetGameSave} disabled={!!busy || running || saveLoading}/></Panel><div className="two-columns"><Panel title={t("SAUVEGARDES DU JEU")} icon={Database}>{action(t("Importer une archive"), t("La sauvegarde actuelle est copiée de côté."), FileUp, () => void choose('ImportSave', 'file', t("Importer une sauvegarde")), t("Importer"))}{action(t("Importer un dossier"), t("Dossier contenant les slots SARC ou Player."), FolderOpen, () => void choose('ImportSave', 'folder', t("Dossier de sauvegarde")), t("Choisir"))}{action(t("Sauvegardes locales"), modded ? t("Progression moddée · séparée de l’histoire.") : t("Progression du mode histoire."), Database, () => folder('data'))}</Panel><Panel title={t("RÉGLAGES ET CACHE")} icon={HardDrive}>{action(t("Exporter mes réglages"), t("Fichier portable .ini"), FileDown, () => void choose('Export', 'save', t("Exporter les réglages"), 'mes-reglages.ValProject.ini'), t("Exporter"))}{action(t("Importer mes réglages"), t("Options et valeurs connues uniquement."), FileUp, () => void choose('Import', 'file', t("Importer des réglages")), t("Importer"))}{action(t("Déplacer le cache"), t("Transférer les shaders sur un autre disque."), HardDrive, () => void choose('CacheFolder', 'folder', t("Emplacement du cache")), t("Choisir"))}</Panel></div></div>}

      {page === 'tools' && <div className="settings-layout"><div className="subtabs">{[[t("maintenance"), t("Maintenance")], ['components', 'Composants'], ['advanced', t("Avancé")], ['diagnostic', t("Diagnostic")]].map(([id, label]) => <button key={id} className={toolTab === id ? 'selected' : ''} onClick={() => setToolTab(id)}>{label}</button>)}</div><Panel className={toolTab === 'diagnostic' ? 'diagnostic-panel' : ''} title={toolTab === 'maintenance' ? t("MAINTENANCE LOCALE") : toolTab === 'components' ? t("COMPOSANTS DU MOTEUR") : t("DIAGNOSTIC ET RÉINITIALISATION")} icon={Wrench}>{toolTab === 'diagnostic' ? <><div className="diagnostic-toolbar"><Button variant="default" onClick={() => void inspectInstallation()} disabled={!!busy}>{t("Actualiser le diagnostic")}</Button><Button variant="default" onClick={() => void choose('ExportDiagnostic', 'save', t("Exporter le diagnostic"), 'valproject-diagnostic.json')} disabled={!!busy}>{t("Exporter JSON")}</Button><Button variant="default" onClick={() => folder('logs')}>{t("Journaux")}</Button></div><div className="diagnostic-grid">{diagnostic?.checks.map(check => <div className="diagnostic-check" key={check.id}><span className={check.status}>{check.status === 'ok' ? <Check size={14}/> : <CircleAlert size={14}/>}</span><div><b>{check.label}</b><small>{check.detail}</small></div></div>) || <div className="diagnostic-empty">{t("Lancez le diagnostic pour vérifier le jeu, le moteur, le GPU et les composants locaux.")}</div>}</div><p className="diagnostic-caption">{diagnostic ? `${diagnostic.vendor} · Pilote ${diagnostic.driver || t("non communiqué")} · ${diagnostic.ready ? t("Installation complète") : t("Vérification nécessaire")}` : t("AMD et NVIDIA : rendu DirectX et profils FSR. Les fonctions propres au constructeur sont vérifiées séparément.")}</p></> : <div className="tool-grid">{toolTab === 'maintenance' ? <>

        {action(t("Compiler les shaders"), t("Préparer les pipelines déjà rencontrés."), Cpu, () => void run('Compile'), t("Compiler"))}{action(t("Dossier du cache"), t("Ouvrir les fichiers compilés."), FolderOpen, () => folder('cache'))}{action(t("Exporter les journaux"), t("Archive ZIP des derniers rapports."), FileDown, () => void choose('SaveLogs', 'save', t("Exporter le rapport"), 'ValProject-rapport.zip'), t("Exporter"))}{action(t("Réparer le cache"), t("Le cache actuel est mis de côté."), RotateCcw, () => dangerous(t("Réparer le cache ?"), t("Le prochain lancement devra recompiler les shaders. Le cache actuel sera déplacé."), () => void run('FixShaders')), t("Réparer"))}{action(t("Benchmark complet"), t("Plusieurs passes et rapport détaillé."), Monitor, () => go('benchmark'), t("Ouvrir"))}{action(t("Actualiser l’installation"), t("Relire les réglages et le menu F10."), RefreshCw, () => void refresh(), t("Actualiser"))}

        </> : toolTab === 'components' ? <>{action(t("DirectX 12 Agility SDK"), t("Vérifier et réparer le SDK utilisé."), Download, () => void run('UpdateDirectX'), t("Vérifier"))}{action(t("Intel XeSS"), t("Composants officiels épinglés."), Download, () => void run('GetXess'), t("Installer"))}{action(t("Apex ANR"), t("Composants de génération d’images."), Download, () => void run('GetAnr'), t("Installer"))}{action(t("AMD Software"), t("Ouvrir les réglages du pilote."), Gpu, () => void run('AMD'))}{action(t("Mises à jour ValProject"), t("Vérifier la disponibilité amont."), RefreshCw, () => void run('CheckUpdate'), t("Vérifier"))}</> : <>{action(t("Réinitialiser le lanceur"), t("Conserver les dossiers et les sauvegardes."), RotateCcw, () => dangerous(t("Rétablir les réglages ?"), t("Les réglages du lanceur retrouveront leur valeur par défaut. Les dossiers et sauvegardes sont conservés."), () => void run('Reset')), t("Rétablir"))}{action(t("Réinitialiser le jeu"), t("Mettre settings.ini de côté."), RotateCcw, () => dangerous(t("Réinitialiser les réglages du jeu ?"), t("Le fichier settings.ini sera renommé. Le profil du lanceur s’appliquera à la prochaine session."), () => void run('ResetGame')), t("Rétablir"))}{action(t("Copier la configuration"), t("Matériel et variables du prochain lancement."), Copy, () => void navigator.clipboard.writeText(JSON.stringify({ hardware: model.hardware, settings: model.settings, environment: model.environment }, null, 2)).then(() => toast(t("Configuration copiée."))), t("Copier"))}{action(t("Calibrer les performances"), t("Le jeu redémarre plusieurs fois."), Zap, () => setTuneDialog(true), t("Calibrer"))}{action(t("Sauvegarde prédéfinie"), t("Choisir dans saves/presets."), Database, () => void choose('ImportSave', 'file', t("Choisir un preset"), `${model.root}/saves/presets`), t("Choisir"))}</>}</div>}</Panel></div>}

      {page === 'benchmark' && <Benchmark settings={model.settings} ready={model.engineReady && model.gameReady} mode={modded ? 'Modded' : 'Story'} disabled={!!busy || running} flush={flush} onError={message => toast(message, true)}/>}

      {page === 'logs' && <div className="logs-layout"><div className="log-toolbar"><div><Badge size="sm" variant="light" color={running ? 'green' : 'gray'}>{running ? t("MOTEUR ACTIF") : 'EN ATTENTE'}</Badge><span>{logFile || t("Aucune session")}</span></div><div className="row-buttons"><Button variant="default" leftSection={<FolderOpen size={13}/>} onClick={() => folder('logs')}>{t("Dossier")}</Button><Button variant="default" leftSection={<Copy size={13}/>} onClick={() => void navigator.clipboard.writeText(log).then(() => toast(t("Journal copié.")))}>{t("Copier")}</Button></div></div><pre className="full-log">{log || t("Aucun journal pour cette installation.\n\nLancez une session pour afficher les messages du moteur ici.")}</pre><div className="log-summary"><span>{t("PROCHAIN LANCEMENT")}</span><p>{localizeMessage(model.summary)}</p></div></div>}

      </>}

      </div>

      <footer className="launch-footer"><div className="footer-status"><span className={`status-dot ${error ? 'warning' : running ? 'running' : ''}`}/><div><b>{busy || (!loaded ? t("Connexion au moteur…") : running ? t("Moteur en cours") : !native ? t("Aperçu navigateur") : model.engineReady && model.gameReady ? t("Prêt à jouer") : !model.engineReady ? t("Installation du moteur requise") : t("Choisissez votre jeu"))}</b><small>{saving ? 'Enregistrement…' : busy ? t("L’opération s’exécute en arrière-plan.") : !native ? t("Interface HTML · aucun fichier du jeu chargé") : !model.engineReady ? t("Copiez ce pack dans votre installation complète de ValProject.") : !model.gameReady ? 'Dossier contenant MicrosoftGame.Config' : `${profileName} · ${model.settings.Resolution === 'Profile' ? t("Résolution du profil") : model.settings.Resolution}`}</small></div></div><div className="footer-actions"><Tooltip label={t("Actualiser les réglages")}><ActionIcon aria-label={t("Actualiser")} variant="default" onClick={() => void refresh()} disabled={!!busy || !native}><RefreshCw size={14}/></ActionIcon></Tooltip><Tooltip label={running ? (sessionControl.canStop ? t("Sauvegarder et fermer le jeu") : localizeMessage(sessionControl.stopReason) || t("Contrôle de sauvegarde indisponible")) : t("Lancer la partie")}><Button className={`play-button ${running ? 'stop-button' : ''}`} color={running ? 'red' : undefined} leftSection={busy ? <Loader size={14} color="dark"/> : running ? <Square size={15} fill="currentColor"/> : <Play size={15} fill="currentColor"/>} onClick={() => {
            if (running) {
                if (sessionControl.canStop)
                    setStopConfirm({ id: sessionControl.sessionId, pid: sessionControl.sessionPid });
            }
            else if (!model.gameReady) {
                setSetupOffer(true);
            }
            else if (!model.engineReady) {
                go('launch');
                toast(t("Choisissez votre installation complète de ValProject et le dossier du jeu."));
                pathRef.current?.focus();
            }
            else
                prepareLaunch();
        }} disabled={!!busy || !loaded || (running && !sessionControl.canStop) || !native}>{busy === t('Sauvegarde et fermeture') ? t("SAUVEGARDE…") : running ? t("STOP") : busy ? t("PRÉPARATION") : t("JOUER")}</Button></Tooltip></div></footer>

    </main>

    <Modal opened={setupOffer} onClose={() => setSetupOffer(false)} title={t("Fichiers du jeu absents")} size="md"><p className="modal-description">{t("Aucune installation complète n’est sélectionnée. Tu peux choisir un dossier existant ou ouvrir l’assistant illustré pour préparer qBittorrent et ajouter ton lien magnet.")}</p><div className="modal-actions"><Button variant="default" onClick={() => setSetupOffer(false)}>{t("Plus tard")}</Button><Button variant="default" leftSection={<FolderOpen size={13}/>} onClick={() => { setSetupOffer(false); void pickGame(); }}>{t("Choisir un dossier")}</Button><Button leftSection={<Download size={13}/>} onClick={() => { setSetupOffer(false); setTorrentOpen(true); }}>{t("Ouvrir l’assistant")}</Button></div></Modal>
    <TorrentGuide opened={torrentOpen} onClose={() => setTorrentOpen(false)} onSelectFolder={() => { setTorrentOpen(false); void pickGame(); }} onError={message => toast(message, true)}/>

    <Modal opened={savePicker} onClose={() => !busy && setSavePicker(false)} title={t("Choisir une sauvegarde · {0}", gameSaves.mode === 'Story' ? t("Mode histoire") : t("Partie moddée"))} size={740} className="save-picker-modal"><p className="save-picker-note">{t("Sélectionnez la partie à lancer. La progression et le nom de mission viennent de la dernière sauvegarde du jeu.")}</p><SaveSlots list={gameSaves} selected={selectedSave} onSelect={setSelectedSave} onRename={renameGameSave} disabled={!!busy || saveLoading || running}/><div className="modal-actions">{gameSaves.mode === 'Modded' && <Button variant="default" disabled={!!busy || running || saveLoading} onClick={() => { setSavePicker(false); setScenarioOpen(true); }}>{t("Point de départ et équipement")}</Button>}<Button variant="default" onClick={() => setSavePicker(false)} disabled={!!busy}>{t("Annuler")}</Button><Button leftSection={<Play size={13}/>} disabled={!!busy || running || saveLoading} onClick={() => { setSavePicker(false); void run('Launch', String(selectedSave)); }}>{gameSaves.slots.find(slot => slot.number === selectedSave)?.empty ? t("Commencer la partie") : t("Charger cette sauvegarde")}</Button></div></Modal>

    <ModScenario opened={scenarioOpen} slot={selectedSave} onClose={() => { setScenarioOpen(false); setSavePicker(true); }} onList={async () => native ? ((await rpc('modscenario', { action: 'list', number: selectedSave })).service as {
            choices: ScenarioChoice[];
        }).choices : scenarioChoices} onPrepare={prepareScenario}/>

    <Modal opened={!!stopConfirm} onClose={() => setStopConfirm(null)} title={t("Sauvegarder et fermer le jeu ?")} size="sm"><p className="modal-description">{t("La partie sera sauvegardée dans son emplacement actuel, puis le jeu se fermera automatiquement. Si la sauvegarde ne peut pas être confirmée, aucune fermeture ne sera forcée.")}</p><div className="modal-actions"><Button variant="default" data-autofocus onClick={() => setStopConfirm(null)}>{t("Non")}</Button><Button color="red" onClick={() => {
            const session = stopConfirm;
            setStopConfirm(null);
            if (session)
                void stopGame(session);
        }}>{t("Oui")}</Button></div></Modal>

    <Modal opened={!!confirm} onClose={() => setConfirm(null)} title={confirm?.title} size="sm"><p className="modal-description">{confirm?.body}</p><div className="modal-actions"><Button variant="default" onClick={() => setConfirm(null)}>{t("Annuler")}</Button><Button onClick={() => { const fn = confirm?.run; setConfirm(null); fn?.(); }}>{t("Confirmer")}</Button></div></Modal>

    <Modal opened={preferences} onClose={() => setPreferences(false)} title={t("Préférences du lanceur")} size="sm"><div className="preference-copy language-info"><b>{t("Langue du lanceur")} : {languageNames[language]}</b><p>{t("Détectée automatiquement depuis Windows. Anglais si la langue n’est pas prise en charge.")}</p></div><div className="preference-copy"><b>{t("Accent de l’interface")}</b><p>{t("Les couleurs de l’overlay en jeu se règlent dans Graphismes → Moteur.")}</p></div><SegmentedControl fullWidth data={[{ value: 'vice', label: t("Rose Vice") }, { value: 'violet', label: t("Violet") }, { value: 'peach', label: t("Pêche") }]} value={accent} onChange={setAccent}/><div className="about"><b>{t("ValProject · by Squirr")}</b><p>{t("Interface HTML / React / Mantine · Tauri 2")}</p><p>{t("ValProject Engine · Interface inspirée de Americas Launcher.")}</p><p>{t("Outil de sauvegarde adapté, version modifiée non officielle.")}</p><p>{t("Based on Save Garage by NotHGM (")}<a href="https://github.com/NotHGM/save-garage">{t("https://github.com/NotHGM/save-garage")}</a>)</p></div></Modal>

    <Modal opened={tuneDialog} onClose={() => setTuneDialog(false)} title={t("Calibrage des performances")} size="sm"><p className="modal-description">{t("Le tuner lance le jeu et peut le redémarrer plusieurs fois, pendant 25 minutes au maximum. Choisissez la fréquence cible.")}</p><Select aria-label={t("Fréquence cible")} value={tuneFps} onChange={v => v && setTuneFps(v)} data={['30', '40', '45', '50', '60', '75', '90', '120'].map(value => ({ value, label: value + ' FPS' }))}/><div className="modal-actions"><Button variant="default" onClick={() => setTuneDialog(false)}>{t("Annuler")}</Button><Button onClick={() => { setTuneDialog(false); void run('Tune', tuneFps); }}>{t("Lancer le calibrage")}</Button></div></Modal>

    <Modal opened={bindingEditor} onClose={() => setBindingEditor(false)} title={t("Touches clavier et souris")} size={840} className="binding-modal"><KeyBindings text={bindings} onChange={setBindings} labels={bindingLabels}/><div className="modal-actions"><Button variant="default" onClick={() => setBindingEditor(false)}>{t("Annuler")}</Button><Button disabled={!native || !!busy} onClick={() => void saveBindings()}>{t("Enregistrer")}</Button></div></Modal>

    {busy && <div className="operation-progress"><Progress value={100} animated size={2}/></div>}

  </div>;
}
createRoot(document.getElementById('root')!).render(<MantineProvider theme={theme} forceColorScheme="dark"><App /></MantineProvider>);
