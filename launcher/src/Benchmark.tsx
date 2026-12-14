import { t, language, localizeCatalog, localizeMessage } from './i18n';
import { useEffect, useRef, useState } from 'react';
import { Badge, Button, Progress, Select, Tooltip } from '@mantine/core';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import { Activity, BarChart3, Check, Download, Play, Square, Timer, TriangleAlert } from 'lucide-react';
import { BenchmarkSettings, benchmarkSettings, benchmarkSummary, benchmarkSettingLabel, benchmarkSettingValue, type BenchSettings } from './BenchmarkSettings';
import valprojectLogo from './assets/valproject.svg';
type Metrics = {
    frames: number;
    seconds: number;
    avgFps: number;
    low1Fps: number;
    medianMs: number;
    p90Ms: number;
    p95Ms: number;
    p99Ms: number;
    longestMs: number;
    over50: number;
    over100: number;
    under50Percent: number;
    between50And100Percent: number;
    over100Percent: number;
};
type Run = {
    number: number;
    status: string;
    reason?: string;
    elapsedSeconds: number;
    metrics: Metrics | null;
    resources?: {
        samples: number;
        cpuPercent: number;
        preparingMs: number;
        ramPeakMB: number;
        vramPeakMB: number;
    } | null;
    visualReview: string;
};
type Report = {
    id: string;
    version: string;
    status: string;
    score: number | null;
    performancePercent: number | null;
    stabilityPercent: number | null;
    reliabilityPercent: number;
    graphicsPercent: number | null;
    visualReview: string;
    visualRatedPasses?: number;
    target: number;
    plannedPasses: number;
    completedPasses: number;
    created: string;
    finished: string;
    hardware: {
        Gpu: string;
        Cpu: string;
        VramGB: number;
        RamGB: number;
    };
    metrics: Metrics | null;
    runs: Run[];
    settings?: BenchSettings;
    requestedSettings?: BenchSettings;
    method: {
        score: string;
        filter: string;
        statistics: string;
        graphics: string;
    };
    error?: string;
};
type Job = {
    id?: string;
    status: string;
    progress: number;
    pass?: number;
    passes?: number;
    message?: string;
    elapsedSeconds?: number;
    samples?: number;
    report?: Report | null;
};
const active = (s: string) => ['preparing', 'loading', 'warmup', 'measuring', 'closing'].includes(s);
const fmt = (n: number | null | undefined, d = 1) => n === null || n === undefined || !Number.isFinite(n) ? '—' : new Intl.NumberFormat(language, { maximumFractionDigits: d }).format(n);
const percent = (n: number | null | undefined) => n === null || n === undefined ? '—' : `${fmt(n)} %`;
const statusNames: Record<string, string> = { idle: t("PRÊT"), preparing: t("PRÉPARATION"), loading: t("CHARGEMENT"), warmup: t("PRÉCHAUFFAGE"), measuring: t("MESURE"), closing: t("FERMETURE"), completed: t("TERMINÉ"), failed: t("INCOMPLET"), cancelled: t("ANNULÉ") };
export function Benchmark({ ready, mode, settings, disabled, flush, onError }: {
    settings: BenchSettings;
    ready: boolean;
    mode: 'Story' | 'Modded';
    disabled: boolean;
    flush: () => Promise<void>;
    onError: (s: string) => void;
}) {
    const [job, setJob] = useState<Job>({ status: 'idle', progress: 0 }), [passes, setPasses] = useState('3'), [duration, setDuration] = useState('60'), [target, setTarget] = useState('60'), [slot, setSlot] = useState('1'), [sourceMode, setSourceMode] = useState<'Story' | 'Modded' | 'Legacy'>(mode), [sending, setSending] = useState(false), [tab, setTab] = useState('summary');
    const [configuration, setConfiguration] = useState(() => {
        try {
            return benchmarkSettings({ ...settings, ...JSON.parse(localStorage.getItem('valproject-benchmark-settings') || '{}') });
        }
        catch {
            return benchmarkSettings(settings);
        }
    }), [settingsOpen, setSettingsOpen] = useState(false);
    const mounted = useRef(true);
    const native = isTauri(), running = active(job.status), report = job.report, metrics = report?.metrics;
    const rpc = async (payload: Record<string, unknown>) => (await invoke<{
        service: Job;
    }>('request', { operation: 'benchmark', payload })).service;
    useEffect(() => {
        mounted.current = true;
        const poll = async () => {
            if (!native)
                return;
            try {
                const next = await invoke<Job>('benchmark_state');
                if (mounted.current)
                    setJob(next);
            }
            catch { }
        };
        void poll();
        const timer = setInterval(() => void poll(), 1000);
        return () => { mounted.current = false; clearInterval(timer); };
    }, []);
    async function start() {
        if (!native)
            return;
        setSending(true);
        try {
            await flush();
            setJob(await rpc({ action: 'start', mode: sourceMode, number: Number(slot), passes: Number(passes), duration: Number(duration), target: Number(target), settings: configuration }));
        }
        catch (e) {
            onError(String(e));
        }
        finally {
            setSending(false);
        }
    }
    async function stop() {
        setSending(true);
        try {
            setJob(await rpc({ action: 'cancel' }));
        }
        catch (e) {
            onError(String(e));
        }
        finally {
            setSending(false);
        }
    }
    async function review(number: number, value: string) {
        if (!report)
            return;
        setSending(true);
        try {
            setJob(await rpc({ action: 'review', id: report.id, number, review: value }));
        }
        catch (e) {
            onError(String(e));
        }
        finally {
            setSending(false);
        }
    }
    async function exportReport(format: 'json' | 'csv') {
        if (!report || !native)
            return;
        const path = await save({ title: t("Exporter le benchmark"), defaultPath: `ValProject-benchmark-${report.id.slice(0, 8)}.${format}`, filters: [{ name: format === 'json' ? 'Rapport JSON' : 'Mesures par image', extensions: [format] }] });
        if (path)
            try {
                await rpc({ action: 'export', id: report.id, path, format });
            }
            catch (e) {
                onError(String(e));
            }
    }
    const avgResource = (key: 'cpuPercent' | 'preparingMs') => { const values = report?.runs.filter(run => run.resources).map(run => ({ value: run.resources![key], samples: run.resources!.samples || 1 })) || []; return values.length ? values.reduce((a, b) => a + b.value * b.samples, 0) / values.reduce((a, b) => a + b.samples, 0) : null; };
    const maxResource = (key: 'ramPeakMB' | 'vramPeakMB') => { const values = report?.runs.filter(run => run.resources).map(run => run.resources![key]) || []; return values.length ? Math.max(...values) : null; };
    return <><div className="benchmark-page">
  <div className="benchmark-heading"><div className="benchmark-brand"><img src={valprojectLogo} alt=""/><div><h2>{t("ValProject ")}<span>{t("Benchmark ")}{report?.version || '2.8.0'}</span></h2><p>{report ? `${report.hardware.Gpu} · ${new Date(report.finished).toLocaleString(language)}` : t("Plusieurs passes, une sauvegarde copiée, des mesures par image.")}</p></div></div><Badge color={running ? 'pink' : job.status === 'completed' ? 'teal' : 'gray'} variant="light">{statusNames[job.status] || job.status}</Badge></div>
  <div className="benchmark-toolbar"><div className="benchmark-tabs">{[['summary', t("Résumé")], ['details', 'Temps par image'], ['runs', t("Passes et matériel")]].map(([value, label]) => <button key={value} className={tab === value ? 'selected' : ''} onClick={() => setTab(value)}>{label}</button>)}</div><div className="row-buttons"><Button variant="default" size="compact-xs" disabled={!report} leftSection={<Download size={12}/>} onClick={() => void exportReport('json')}>{t("JSON")}</Button><Button variant="default" size="compact-xs" disabled={!metrics} onClick={() => void exportReport('csv')}>{t("CSV")}</Button></div></div>
  <div className="benchmark-content">
  {tab === 'summary' ? <><div className="benchmark-scores">{[{ label: t("SCORE GLOBAL"), value: percent(report?.score), note: t("Objectif FPS, régularité et passes terminées") }, { label: t("FPS MOYENS"), value: fmt(metrics?.avgFps), note: t("Objectif {0} FPS · images générées exclues", report?.target || target) }, { label: t("STABILITÉ"), value: percent(report?.stabilityPercent), note: t("Images présentées en 50 ms ou moins") }, { label: t("GRAPHISMES"), value: percent(report?.graphicsPercent), note: report?.graphicsPercent === null || !report ? t("Contrôle visuel à renseigner dans Passes") : t("{0} passe(s) évaluée(s) · avis manuel", report?.visualRatedPasses || 0) }].map(card => <div className="benchmark-score" key={card.label}><span>{card.label}</span><b>{card.value}</b><small>{card.note}</small></div>)}</div>
   <div className="benchmark-method"><Check size={14}/><p>{localizeMessage(report?.method.score || "") || t("Score : 50 % objectif FPS + 30 % images ≤50 ms + 20 % passes terminées.")}<br />{t("Les pourcentages sont calculés sur les mesures. Le contrôle visuel reste manuel.")}</p></div>
   {report?.settings && <details className="benchmark-report-settings"><summary>{t("Configuration du rapport : ")}{benchmarkSummary(report.settings)}</summary><div>{Object.entries(report.settings).filter(([key]) => key === 'Profile' || Object.keys(configuration).includes(key)).map(([key, value]) => <p key={key}><b>{benchmarkSettingLabel(key)}</b><span>{benchmarkSettingValue(key, value)}</span></p>)}</div></details>}
   {report?.error && <div className="benchmark-error"><TriangleAlert size={14}/>{localizeMessage(report.error || "")}</div>}
   <div className="benchmark-config"><div className="benchmark-custom"><div><b>{t("Configuration dédiée")}</b><small>{benchmarkSummary(configuration)}</small></div><Button variant="light" disabled={running || sending} onClick={() => setSettingsOpen(true)}>{t("Configurer le benchmark")}</Button></div><div className="benchmark-fields"><Select label={t("Source")} aria-label={t("Mode source du benchmark")} value={sourceMode} onChange={v => v && setSourceMode(v as 'Story' | 'Modded' | 'Legacy')} data={[{ value: 'Story', label: t("Histoire") }, { value: 'Modded', label: t("Moddée") }, { value: 'Legacy', label: t("Ancien Launcher") }]} disabled={running || sending}/><Select label={t("Sauvegarde")} aria-label={t("Sauvegarde du benchmark")} value={slot} onChange={v => v && setSlot(v)} data={['1', '2'].map(value => ({ value, label: t("Emplacement {0}", value) }))} disabled={running || sending || sourceMode === 'Legacy'}/><Select label={t("Passes")} aria-label={t("Passes du benchmark")} value={passes} onChange={v => v && setPasses(v)} data={['2', '3', '4', '5']} disabled={running || sending}/><Select label={t("Mesure / passe")} aria-label={t("Durée par passe")} value={duration} onChange={v => v && setDuration(v)} data={['30', '60', '120', '180'].map(value => ({ value, label: t("{0} s", value) }))} disabled={running || sending}/><Select label={t("Objectif")} aria-label={t("Objectif du benchmark")} value={target} onChange={v => v && setTarget(v)} data={['30', '40', '45', '60', '75', '90', '120'].map(value => ({ value, label: t("{0} FPS", value) }))} disabled={running || sending}/></div><p>{t("Le jeu sera relancé à chaque passe, avec une copie de la sauvegarde. « Ancien Launcher » permet de tester une progression existante sans remplir tes emplacements histoire. Préchauffage de 15 s, puis mesure avec la configuration dédiée ci-dessus. Les FPS mesurés excluent les images générées. La caméra tourne automatiquement ; laisse le jeu travailler.")}</p></div>
  </> : tab === 'details' ? <><div className="benchmark-section-title"><Activity size={14}/><b>{t("STABILITÉ DES TEMPS PAR IMAGE")}</b><span>{fmt(metrics?.frames, 0)}{t(" images · ")}{fmt(metrics?.seconds)}{t(" s mesurées")}</span></div><div className="frame-distribution" role="img" aria-label={t("Répartition des temps par image")}><i className="fast" style={{ width: `${metrics?.under50Percent || 0}%` }}/><i className="slow" style={{ width: `${metrics?.between50And100Percent || 0}%` }}/><i className="stutter" style={{ width: `${metrics?.over100Percent || 0}%` }}/></div><div className="frame-legend"><span className="fast">{t("≤50 ms · ")}{percent(metrics?.under50Percent)}</span><span className="slow">{t("50–100 ms · ")}{percent(metrics?.between50And100Percent)}</span><span className="stutter">{t(">100 ms · ")}{percent(metrics?.over100Percent)}</span></div><div className="frame-metrics">{[[t("MÉDIANE"), `${fmt(metrics?.medianMs)} ms`], ['IMAGES >50 MS', fmt(metrics?.over50, 0)], ['IMAGES >100 MS', fmt(metrics?.over100, 0)], ['PLUS LONGUE SACCADE', `${fmt(metrics?.longestMs)} ms`], ['P90 / P95', `${fmt(metrics?.p90Ms)} / ${fmt(metrics?.p95Ms)} ms`], ['P99', `${fmt(metrics?.p99Ms)} ms`], ['1 % BAS', `${fmt(metrics?.low1Fps)} FPS`], ['PERFORMANCE / OBJECTIF', percent(report?.performancePercent)]].map(([label, value]) => <div key={label}><span>{label}</span><b>{value}</b></div>)}</div><p className="benchmark-footnote">{localizeMessage(report?.method.filter || "") || t("Entrée en scène : 20 images avec ≥1 000 dessins ; ensuite seuil de 100 dessins pour filtrer les menus. AFK non détecté.")}{t(" Les pics de compilation rencontrés pendant la mesure restent comptés.")}</p></> : <><div className="benchmark-resource-grid">{[['CPU MOYEN', `${fmt(avgResource('cpuPercent'))} %`], [t("PRÉPARATION CPU"), `${fmt(avgResource('preparingMs'))} ms`], ['RAM AU PLUS HAUT', `${fmt(maxResource('ramPeakMB'), 0)} Mo`], ['VRAM AU PLUS HAUT', `${fmt(maxResource('vramPeakMB'), 0)} Mo`]].map(([label, value]) => <div key={label}><span>{label}</span><b>{value}</b></div>)}</div><div className="benchmark-runs">{report?.runs.map(run => <div className="benchmark-run" key={run.number}><b>0{run.number}</b><div><strong>{run.status === 'completed' ? t("Passe terminée") : run.status === 'cancelled' ? t("Annulée") : t("Incomplète")}</strong><small title={localizeMessage(localizeMessage(run.reason || "") || "")}>{run.metrics ? `${fmt(run.metrics.frames, 0)} images · ${fmt(run.metrics.avgFps)} FPS · P99 ${fmt(run.metrics.p99Ms)} ms` : localizeMessage(run.reason || "") || t("Aucune mesure de jeu enregistrée")}</small></div><Select aria-label={t("Contrôle visuel de la passe {0}", run.number)} value={run.visualReview || 'unrated'} onChange={value => value && void review(run.number, value)} disabled={running || sending || !run.metrics} data={[{ value: 'unrated', label: t("Visuel non vérifié") }, { value: 'clean', label: t("Aucun défaut observé") }, { value: 'minor', label: t("Défauts mineurs") }, { value: 'major', label: t("Défauts importants") }]}/></div>) || <p className="benchmark-empty">{t("Le détail des passes apparaîtra après les premières mesures.")}</p>}</div><p className="benchmark-footnote">{t("Fiabilité : ")}{percent(report?.reliabilityPercent)}{t(" de passes terminées. Graphismes : part des passes évaluées manuellement sans défaut signalé ; cela ne certifie pas tous les shaders ou toutes les scènes.")}</p></>}
  </div>
  <div className="benchmark-bottom"><div><Progress value={job.progress || 0} animated={running} color="pink" size={4}/><p>{localizeMessage(job.message || "") || t("Sélectionne une sauvegarde déjà enregistrée en jeu.")}{running && ` · passe ${job.pass || 1}/${job.passes || passes} · ${job.progress} %`}</p></div>{running ? <Button color="red" variant="light" leftSection={<Square size={12}/>} disabled={sending} onClick={() => void stop()}>{t("Arrêter")}</Button> : <Tooltip label={!ready ? t("Sélectionnez une installation complète du jeu.") : t("Lancer plusieurs passes sur une copie de sauvegarde")}><Button leftSection={sending ? <Timer size={13}/> : <Play size={13}/>} disabled={disabled || sending || !ready || !native} onClick={() => void start()}>{t("Lancer le benchmark")}</Button></Tooltip>}</div>
 </div>{settingsOpen && <BenchmarkSettings opened initial={configuration} current={settings} onClose={() => setSettingsOpen(false)} onApply={value => { setConfiguration(value); localStorage.setItem('valproject-benchmark-settings', JSON.stringify(value)); setSettingsOpen(false); }}/>}</>;
}
