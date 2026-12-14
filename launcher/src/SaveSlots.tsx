import { t, language, localizeCatalog, localizeMessage } from './i18n';
import { useEffect, useState } from 'react';
import { Badge, Button, Progress, TextInput } from '@mantine/core';
import { Database, Plus, Save, RotateCcw, Check } from 'lucide-react';
export type SaveProfile = {
    number: number;
    mode: 'Story' | 'Modded';
    name: string;
    label: string;
    empty: boolean;
    percent: number | null;
    mission: string;
    saved: string | null;
};
export type SaveList = {
    mode: 'Story' | 'Modded';
    slots: SaveProfile[];
};
export function emptyProfiles(mode: 'Story' | 'Modded'): SaveList {
    return { mode, slots: [1, 2].map(number => ({ number, mode, name: '', label: t("{0} {1}", mode === 'Story' ? t("Histoire") : t("Partie moddée"), number), empty: true, percent: 0, mission: '', saved: null })) };
}
export function SaveSlots({ list, selected, onSelect, onRename, onReset, disabled = false }: {
    list: SaveList;
    selected: number;
    onSelect: (number: number) => void;
    onRename: (number: number, name: string) => Promise<void>;
    onReset?: (number: number) => void;
    disabled?: boolean;
}) {
    const [names, setNames] = useState<Record<number, string>>({});
    useEffect(() => setNames(Object.fromEntries(list.slots.map(slot => [slot.number, slot.name]))), [list]);
    return <div className="save-profile-grid">{list.slots.map(slot => {
            const active = selected === slot.number;
            const label = slot.name || `${t(list.mode === "Story" ? t("Histoire") : t("Partie moddée"))} ${slot.number}`;
            const percent = slot.percent === null ? t("Indisponible") : `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(slot.percent)} %`;
            const date = slot.saved ? new Date(slot.saved).toLocaleString(language, { dateStyle: 'short', timeStyle: 'short' }) : t("Aucune sauvegarde en jeu");
            return <article className={`save-profile ${active ? 'selected' : ''}`} key={slot.number} data-save-slot={slot.number}>
      <button className="save-profile-choice" type="button" aria-pressed={active} aria-label={t("Choisir {0}", label)} disabled={disabled} onClick={() => onSelect(slot.number)}>
        <div className="save-profile-heading"><span className="save-profile-icon">{slot.empty ? <Plus size={19}/> : <Database size={19}/>}</span><Badge variant="light" color={slot.empty ? 'gray' : 'pink'} size="xs">{slot.empty ? t("NOUVELLE PARTIE") : t("EMPLACEMENT 0{0}", slot.number)}</Badge><span className="save-selected">{active && <Check size={16}/>}</span></div>
        <strong>{label}</strong><p>{slot.empty ? t("Commencer une nouvelle partie") : slot.mission || t("Sauvegarde du jeu")}</p>
        <div className="save-percentage"><span>{t("PROGRESSION")}</span><b>{percent}</b></div>
        <Progress aria-label={t("Progression de {0}", label)} value={slot.percent ?? 0} size={4} color="pink"/>
        <small>{date}</small>
      </button>
      <div className="save-profile-name"><TextInput aria-label={t("Nom de l’emplacement {0}", slot.number)} maxLength={48} placeholder={t("Nom personnalisé (facultatif)")} value={names[slot.number] ?? slot.name} disabled={disabled} onChange={event => { const value = event.currentTarget.value; setNames(previous => ({ ...previous, [slot.number]: value })); }}/><Button aria-label={t("Enregistrer le nom {0}", slot.number)} variant="default" disabled={disabled || (names[slot.number] ?? slot.name) === slot.name} onClick={() => void onRename(slot.number, names[slot.number] ?? slot.name)}><Save size={13}/></Button></div>
      {onReset && !slot.empty && <Button className="save-reset" size="compact-xs" variant="subtle" leftSection={<RotateCcw size={11}/>} disabled={disabled} onClick={() => onReset(slot.number)}>{t("Recommencer cet emplacement")}</Button>}
    </article>;
        })}</div>;
}
