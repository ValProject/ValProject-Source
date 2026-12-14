import { t, language, localizeCatalog, localizeMessage } from './i18n';
import { useEffect, useState } from 'react';
import { Badge, Button, Modal, Textarea } from '@mantine/core';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { Check, ChevronLeft, ChevronRight, Copy, Download, ExternalLink, FolderOpen, RefreshCw } from 'lucide-react';
export const suppliedMagnet = 'magnet:?xt=urn:btih:465d6a0eac381e68ca77115f44f19f0c968b9590&dn=GTA6.Xbox.v1.0.2.1-CYBERLEEK&xl=223880932870&tr=udp%3A%2F%2Fopen.tracker.cl%3A1337%2Fannounce';
type Client = {
    installed: boolean;
    path: string;
    version?: string;
};
type InstallJob = {
    id?: string;
    status: string;
    message?: string;
    client?: Client | null;
};
type Setup = {
    client: Client;
    otherClient?: {
        name: string;
        installed: boolean;
    } | null;
    wingetAvailable: boolean;
    job: InstallJob;
};
const installing = (job: InstallJob) => ['preparing', 'installing', 'checking'].includes(job.status);
export function magnetInfo(value: string) {
    try {
        const url = new URL(value.trim());
        if (url.protocol !== 'magnet:')
            return null;
        const xt = url.searchParams.get('xt') || '';
        if (!/^urn:btih:(?:[a-f0-9]{40}|[a-z2-7]{32})$/i.test(xt))
            return null;
        const size = Number(url.searchParams.get('xl'));
        return { name: url.searchParams.get('dn') || 'Lien magnet', size: Number.isFinite(size) && size > 0 ? size : null };
    }
    catch {
        return null;
    }
}
function GuidePicture({ step }: {
    step: number;
}) {
    return <svg className="torrent-picture" viewBox="0 0 640 260" role="img" aria-label={[t("Repère : installer qBittorrent depuis le lanceur"), t("Repère : Ajouter un lien torrent dans qBittorrent"), t("Repère : choisir le dossier de téléchargement")][step]}>
  <rect x="1" y="1" width="638" height="258" rx="8" fill="#141923" stroke="#435064"/>
  <rect x="1" y="1" width="638" height="32" rx="8" fill="#25324a"/><circle cx="18" cy="17" r="8" fill="#4a83c7"/><text x="14" y="21" fill="white" fontSize="12">{t("q")}</text><text x="35" y="22" fill="#e6edf9" fontSize="12">{step === 0 ? 'ValProject · qBittorrent' : step === 1 ? 'qBittorrent · ajouter un lien' : t("qBittorrent · nouveau téléchargement")}</text>
  {step === 0 ? <><text x="32" y="72" fill="#f2f4fa" fontSize="18" fontWeight="600">{t("Préparer le client torrent")}</text><text x="32" y="100" fill="#b2bdcd" fontSize="12">{t("Le lanceur vérifie d’abord si qBittorrent est présent.")}</text><rect x="32" y="123" width="338" height="46" rx="4" fill="#25324a" stroke="#f577b4" strokeWidth="2"/><text x="49" y="151" fill="#ffb5d8" fontSize="14">{t("Installer qBittorrent")}</text><path d="M500 145 H398 M416 133 L398 145 L416 157" fill="none" stroke="#f577b4" strokeWidth="4"/><text x="398" y="186" fill="#ffd2e6" fontSize="12">{t("Clique ici dans ValProject")}</text><text x="32" y="222" fill="#93a6c1" fontSize="11">{t("Une autorisation Windows peut apparaître pendant l’installation.")}</text></> :
            step === 1 ? <><text x="21" y="57" fill="#d5deec" fontSize="12">{t("Fichier")}</text><text x="88" y="57" fill="#9daec6" fontSize="12">{t("Édition Affichage Outils Aide")}</text><rect x="16" y="68" width="46" height="36" rx="4" fill="#32445d" stroke="#f577b4" strokeWidth="2"/><g fill="none" stroke="#a9d8ff" strokeWidth="3"><rect x="26" y="80" width="19" height="10" rx="5" transform="rotate(-35 35 85)"/><rect x="34" y="84" width="19" height="10" rx="5" transform="rotate(-35 43 89)"/></g><text x="80" y="91" fill="#ffbddb" fontSize="13">{t("Ajouter un lien torrent…")}</text><text x="390" y="91" fill="#d0dcf0" fontSize="12">{t("Ctrl + Maj + O")}</text><rect x="21" y="121" width="597" height="77" rx="4" fill="#202b3c" stroke="#6b83a6"/><text x="37" y="146" fill="#aabbd2" fontSize="11">{t("Colle le lien complet avec Ctrl + V")}</text><text x="37" y="175" fill="#b8ddff" fontFamily="monospace" fontSize="12">{t("magnet:?xt=urn:btih:…")}</text><rect x="470" y="213" width="148" height="30" rx="4" fill="#77415f"/><text x="488" y="233" fill="#ffe4f2" fontSize="12">{t("Télécharger / Suivant")}</text></> :
                <><text x="25" y="70" fill="#d5deec" fontSize="13">{t("Enregistrer dans :")}</text><rect x="25" y="87" width="511" height="36" rx="3" fill="#202b3c" stroke="#6b83a6"/><text x="37" y="110" fill="#c2d5ee" fontSize="12">{t("D:\\Jeux\\Téléchargements")}</text><rect x="549" y="87" width="62" height="36" rx="3" fill="#32445d" stroke="#f577b4" strokeWidth="2"/><text x="565" y="110" fill="#ffd4e9" fontSize="14">…</text><text x="25" y="159" fill="#c5d0e0" fontSize="12">{t("Choisis le dossier où conserver les fichiers.")}</text><text x="25" y="184" fill="#95a7c0" fontSize="11">{t("L’état, la vitesse et le temps restant se lisent dans qBittorrent.")}</text><rect x="437" y="212" width="174" height="31" rx="4" fill="#77415f"/><text x="453" y="233" fill="#ffe4f2" fontSize="12">{t("Valider le téléchargement")}</text></>}
 </svg>;
}
export function TorrentGuide({ opened, onClose, onSelectFolder, onError }: {
    opened: boolean;
    onClose: () => void;
    onSelectFolder: () => void;
    onError: (message: string) => void;
}) {
    const native = isTauri();
    const [step, setStep] = useState(0), [link, setLink] = useState(suppliedMagnet), [copied, setCopied] = useState(false), [sending, setSending] = useState(false);
    const [setup, setSetup] = useState<Setup>({ client: { installed: false, path: '' }, wingetAvailable: false, job: { status: 'idle' } });
    const info = magnetInfo(link), active = installing(setup.job);
    async function request(action: 'status' | 'install' | 'open') {
        if (!native)
            return;
        setSending(true);
        try {
            const reply = await invoke<{
                service: Setup;
            }>('request', { operation: 'downloads', payload: { action } });
            setSetup(reply.service);
        }
        catch (error) {
            const message = String(error);
            setSetup(previous => ({ ...previous, job: { status: 'failed', message } }));
            onError(message);
        }
        finally {
            setSending(false);
        }
    }
    useEffect(() => {
        if (opened) {
            setStep(0);
            setCopied(false);
            void request('status');
        }
    }, [opened]);
    useEffect(() => {
        if (!opened || !native)
            return;
        let mounted = true;
        const timer = setInterval(() => {
            void invoke<InstallJob>('download_state').then(job => {
                if (mounted && job.status !== 'idle')
                    setSetup(previous => ({ ...previous, job, client: job.client?.installed ? job.client : previous.client }));
            }).catch(() => { });
        }, 2000);
        return () => { mounted = false; clearInterval(timer); };
    }, [opened, native]);
    async function copy() {
        if (!info)
            return;
        try {
            await navigator.clipboard.writeText(link.trim());
            setCopied(true);
        }
        catch (error) {
            onError(String(error));
        }
    }
    async function source(kind: 'download' | 'help') {
        if (native)
            try {
                await invoke('setup_source', { kind });
            }
            catch (error) {
                onError(String(error));
            }
    }
    return <Modal opened={opened} onClose={onClose} title={t("Assistant de téléchargement")} size={820} className="torrent-modal">
  <div className="torrent-steps">{[t("Préparer le client"), t("Coller le lien"), t("Choisir les fichiers")].map((title, index) => <button key={title} className={index === step ? 'selected' : ''} onClick={() => setStep(index)}><b>{index + 1}</b>{title}</button>)}</div>
  <div className="torrent-guide-body"><div className="torrent-guide-picture"><GuidePicture step={step}/><small>{t("Schéma de repérage · l’apparence peut varier selon la version.")}</small></div>
  {step === 0 ? <div className="torrent-copy"><h3>{setup.client.installed ? t("qBittorrent est prêt") : t("Préparer qBittorrent")}</h3><Badge color={setup.client.installed ? 'teal' : 'gray'}>{setup.client.installed ? t("Détecté {0}", setup.client.version || '') : t("Non détecté")}</Badge><p>{t("Le client gère le téléchargement. ValProject retrouvera ensuite les fichiers du jeu sur ton disque.")}</p>{setup.otherClient && <p className="torrent-other">{setup.otherClient.name}{t(" est déjà présent. Tu peux conserver ton client et suivre l’étape du lien, ou installer qBittorrent pour utiliser ce guide.")}</p>}
   <div className="row-buttons"><Button leftSection={setup.client.installed ? <Check size={13}/> : <Download size={13}/>} disabled={!native || sending || active || (!setup.client.installed && !setup.wingetAvailable)} onClick={() => void request(setup.client.installed ? 'open' : 'install')}>{setup.client.installed ? t("Ouvrir qBittorrent") : active ? 'Installation en cours…' : t("Installer qBittorrent")}</Button><Button aria-label={t("Actualiser la détection torrent")} variant="default" disabled={!native || sending} onClick={() => void request('status')}><RefreshCw size={13}/></Button></div>
   {active && <div className="torrent-install-pulse" role="progressbar" aria-label={t("Installation de qBittorrent en cours")}/>}<p role="status" className={setup.job.status === 'failed' ? 'torrent-failure' : 'torrent-status'}>{localizeMessage(setup.job.message || "") || (!setup.wingetAvailable && !setup.client.installed ? t("WinGet est indisponible : utilise le site officiel ci-dessous.") : t("L’installation ne démarre qu’après ton clic."))}</p><button className="text-link" onClick={() => void source('download')} disabled={!native}>{t("Site officiel qBittorrent ")}<ExternalLink size={11}/></button></div> :
            step === 1 ? <div className="torrent-copy"><h3>{t("Ajouter un lien torrent")}</h3><p>{t("Dans qBittorrent, clique sur l’icône en forme de chaîne, ou ouvre ")}<b>{t("Fichier → Ajouter un lien torrent")}</b>{t(". Raccourci : ")}<kbd>{t("Ctrl")}</kbd> + <kbd>{t("Maj")}</kbd> + <kbd>{t("O")}</kbd>.</p><Textarea label={t("Lien magnet à copier")} aria-label={t("Lien magnet à copier")} value={link} onChange={event => { setLink(event.currentTarget.value); setCopied(false); }} rows={3}/><small className="torrent-link-info">{info ? `${info.name}${info.size ? t(" · {0} Go annoncés", (info.size / 1e9).toLocaleString(language, { maximumFractionDigits: 1 })) : ''}` : 'Entre un lien magnet contenant un identifiant BitTorrent valide.'}</small><div className="row-buttons"><Button leftSection={copied ? <Check size={13}/> : <Copy size={13}/>} disabled={!info} onClick={() => void copy()}>{copied ? t("Lien copié") : t("Copier le lien")}</Button><Button variant="default" disabled={!native || !setup.client.installed || sending} onClick={() => void request('open')}>{t("Ouvrir qBittorrent")}</Button></div><p>{t("Colle le lien dans le client avec ")}<kbd>{t("Ctrl")}</kbd> + <kbd>{t("V")}</kbd>{t(", puis valide. Le nom et la taille affichés ici viennent du lien fourni.")}</p></div> :
                <div className="torrent-copy"><h3>{t("Choisir le dossier, puis retrouver le jeu")}</h3><p>{t("Dans la fenêtre d’ajout du torrent, choisis le dossier avec ")}<b>{t("Enregistrer dans")}</b>{t(", puis valide. Laisse qBittorrent terminer le téléchargement ; il affiche la vitesse et le temps restant.")}</p><p>{t("Lorsque les fichiers sont prêts, sélectionne dans ValProject le dossier complet contenant ")}<b>{t("MicrosoftGame.Config")}</b>{t(" et l’exécutable du jeu. Si tu as obtenu des archives, prépare d’abord les fichiers avec les instructions de leur source.")}</p><Button leftSection={<FolderOpen size={13}/>} onClick={onSelectFolder}>{t("Sélectionner le dossier du jeu")}</Button><button className="text-link" disabled={!native} onClick={() => void source('help')}>{t("Aide officielle qBittorrent ")}<ExternalLink size={11}/></button></div>}
  </div><div className="torrent-guide-footer"><Button variant="default" leftSection={<ChevronLeft size={13}/>} disabled={step === 0} onClick={() => setStep(previous => previous - 1)}>{t("Précédent")}</Button><Button variant="subtle" onClick={onClose}>{active ? t("Fermer l’assistant") : 'Plus tard'}</Button>{step < 2 ? <Button rightSection={<ChevronRight size={13}/>} onClick={() => setStep(previous => previous + 1)}>{t("Suivant")}</Button> : <Button onClick={onClose}>{t("Terminer")}</Button>}</div>
 </Modal>;
}
