import { t, language, localizeCatalog, localizeMessage } from './i18n';
import { useEffect, useState } from 'react';
import { Alert, Button, Modal, Select, Switch } from '@mantine/core';
export type ScenarioChoice = {
    id: string;
    label: string;
    progress: number;
    note: string;
    unlockAll?: boolean;
    experimental?: boolean;
};
export type ScenarioPick = {
    checkpoint: string;
    wealth: string;
    loadout: string;
};
export function ModScenario({ opened, slot, onClose, onList, onPrepare }: {
    opened: boolean;
    slot: number;
    onClose: () => void;
    onList: () => Promise<ScenarioChoice[]>;
    onPrepare: (pick: ScenarioPick) => Promise<boolean>;
}) {
    const [choices, setChoices] = useState<ScenarioChoice[]>([]), [checkpoint, setCheckpoint] = useState('new'), [wealth, setWealth] = useState(false), [loadout, setLoadout] = useState('None'), [busy, setBusy] = useState(false), [error, setError] = useState(''), [confirm, setConfirm] = useState(false);
    useEffect(() => {
        if (!opened)
            return;
        let alive = true;
        setBusy(true);
        setError('');
        setConfirm(false);
        onList().then(value => {
            if (alive) {
                setChoices(localizeCatalog(value));
                setCheckpoint('new');
                setWealth(false);
                setLoadout('None');
            }
        }).catch(e => {
            if (alive)
                setError(localizeMessage(String(e)));
        }).finally(() => {
            if (alive)
                setBusy(false);
        });
        return () => { alive = false; };
    }, [opened, slot]);
    const choice = choices.find(c => c.id === checkpoint);
    const unlockAll = !!choice?.unlockAll;
    async function prepare() {
        setBusy(true);
        setError('');
        try {
            if (await onPrepare({ checkpoint, wealth: wealth ? 'Billion' : 'Normal', loadout }))
                onClose();
            else
                setConfirm(false);
        }
        catch (e) {
            setError(localizeMessage(String(e)));
            setConfirm(false);
        }
        finally {
            setBusy(false);
        }
    }
    return <Modal opened={opened} onClose={() => !busy && onClose()} title={t("Préparer la partie moddée · emplacement {0}", slot)} size={560}>
  <p className="modal-description">{t("Choisis une nouvelle partie, un point de reprise ou Unlock All pour une partie après la fin de l’histoire.")}</p>
  <Select label={t("Point de départ")} aria-label={t("Point de départ moddé")} value={checkpoint} onChange={v => {
            if (v) {
                setCheckpoint(v);
                if (choices.find(c => c.id === v)?.unlockAll) {
                    setWealth(true);
                    setLoadout('None');
                }
            }
            setConfirm(false);
        }} disabled={busy || confirm} data={choices.map(c => ({ value: c.id, label: c.id === 'new' ? c.label : t("{0} · {1} %{2}", c.label, c.progress.toLocaleString(language), c.experimental ? t(" · expérimental") : '') }))}/>
  {choice && <p className="modal-description">{choice.note}</p>}
  <Switch mt="md" label={t("Banque à 1 milliard $")} description={t("Maintien du solde par ValMod. Les soldes supérieurs sont conservés.")} checked={wealth} onChange={e => setWealth(e.currentTarget.checked)} disabled={busy || confirm || unlockAll}/>
  <Select mt="md" label={t("Équipement au lancement")} aria-label={t("Équipement au lancement")} value={loadout} onChange={v => v && setLoadout(v)} disabled={busy || confirm || unlockAll} data={[{ value: 'None', label: unlockAll ? t("Unlock All · arsenal, camos et accessoires compatibles") : t("Équipement de la sauvegarde") }, { value: 'Street', label: t("Street Starter · 5 armes") }, { value: 'Tactical', label: t("Tactical SWAT · 5 armes") }, { value: 'Heavy', label: t("Heavy Firepower · 5 armes") }, { value: 'Stealth', label: t("Stealth Ops · 5 armes") }]}/>
  <p className="modal-description">{unlockAll ? t("Profil expérimental : histoire terminée, compteurs de complétion à 100 %, armes et finitions référencées pour les deux personnages. Certaines activités secondaires et variantes non identifiées ne sont pas validées. Aucun kit de cinq armes ne remplace cet arsenal.") : t("Les points de reprise conservent leur progression. F5 → ValMod → Arsenal donne aussi accès au catalogue de 106 armes, selon les limites du jeu.")}</p>
  {error && <Alert color="red">{error}</Alert>}
  {confirm && <Alert color="orange" mt="sm">{t("La progression actuelle de l’emplacement moddé ")}{slot}{t(" sera archivée, puis remplacée par « ")}{choice?.label}{t(" ». Les emplacements histoire restent séparés.")}</Alert>}
  <div className="modal-actions"><Button variant="default" disabled={busy} onClick={() => confirm ? setConfirm(false) : onClose()}>{confirm ? t("Retour") : t("Annuler")}</Button><Button disabled={busy || !choice} loading={busy} onClick={() => confirm ? void prepare() : setConfirm(true)}>{confirm ? t("Confirmer la préparation") : t("Préparer cet emplacement")}</Button></div>
  <footer style={{ fontSize: 8, lineHeight: 1.6, marginTop: 12, color: '#aaa', overflowWrap: 'anywhere' }}>{t("Outil de sauvegarde adapté, version modifiée non officielle.")}<br />{t("Based on Save Garage by NotHGM (")}<a href="https://github.com/NotHGM/save-garage">{t("https://github.com/NotHGM/save-garage")}</a>)</footer>
 </Modal>;
}
