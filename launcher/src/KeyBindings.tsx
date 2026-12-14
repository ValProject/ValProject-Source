import { t, language, localizeCatalog, localizeMessage } from './i18n';
import { useEffect, useMemo, useState } from 'react';
import { ActionIcon, Button, SegmentedControl, Textarea, Tooltip } from '@mantine/core';
import { Plus, X } from 'lucide-react';
import controlsData from './control-catalog.json';
const controls = localizeCatalog(controlsData);
export function keyboardBinding(e: KeyboardEvent): string | null {
    if (/^Key[A-Z]$/.test(e.code))
        return e.code.slice(3);
    if (/^Digit[0-9]$/.test(e.code))
        return e.code.slice(5);
    if (/^F([1-9]|1\d|2[0-4])$/.test(e.code))
        return e.code;
    if (/^Numpad[0-9]$/.test(e.code))
        return '0x' + (96 + Number(e.code.slice(6))).toString(16).toUpperCase();
    const keys: Record<string, string> = { Space: 'Space', Enter: 'Enter', NumpadEnter: 'Enter', Backspace: 'Backspace', Tab: 'Tab', ShiftLeft: 'Shift', ShiftRight: 'Shift', ControlLeft: 'Ctrl', ControlRight: 'Ctrl', AltLeft: 'Alt', AltRight: 'Alt', CapsLock: 'CapsLock', ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right', Home: 'Home', End: 'End', PageUp: 'PageUp', PageDown: 'PageDown', Insert: 'Insert', Delete: 'Delete', NumpadMultiply: '0x6A', NumpadAdd: '0x6B', NumpadSubtract: '0x6D', NumpadDecimal: '0x6E', NumpadDivide: '0x6F', Semicolon: '0xBA', Equal: '0xBB', Comma: '0xBC', Minus: '0xBD', Period: '0xBE', Slash: '0xBF', Backquote: '0xC0', BracketLeft: '0xDB', Backslash: '0xDC', BracketRight: '0xDD', Quote: '0xDE', IntlBackslash: '0xE2' };
    return keys[e.code] || null;
}
export function bindingValues(text: string): Record<string, string> {
    const values: Record<string, string> = {};
    for (const line of text.split(/\r?\n/)) {
        const m = /^\s*(\w+)\s*=\s*(.*?)\s*$/.exec(line);
        if (m)
            values[m[1].toLowerCase()] = m[2];
    }
    return values;
}
export function setBinding(text: string, key: string, value: string): string {
    const pattern = new RegExp('^\\s*' + key + '\\s*=.*$', 'im');
    return pattern.test(text) ? text.replace(pattern, `${key} = ${value}`) : text.trimEnd() + `\n${key} = ${value}\n`;
}
const names: Record<string, string> = { Space: t("Espace"), Enter: t("Entrée"), Backspace: t("Retour"), Shift: t("Maj"), Ctrl: t("Ctrl"), CapsLock: t("Verr. maj."), Up: t("↑"), Down: t("↓"), Left: t("←"), Right: t("→"), WheelUp: t("Molette ↑"), WheelDown: t("Molette ↓"), Mouse1: t("Clic gauche"), Mouse2: t("Clic droit"), Mouse3: t("Clic molette"), Mouse4: t("Souris 4"), Mouse5: t("Souris 5"), none: t("Non assigné") };
export function KeyBindings({ text, onChange, labels = {} }: {
    text: string;
    onChange: (text: string) => void;
    labels?: Record<string, string>;
}) {
    const [category, setCategory] = useState('move'), [advanced, setAdvanced] = useState(false);
    const [listening, setListening] = useState<{
        key: string;
        append: boolean;
    } | null>(null), [note, setNote] = useState('');
    const values = useMemo(() => bindingValues(text), [text]);
    const value = (key: string) => values[key.toLowerCase()] ?? controls.find(c => c.key === key)?.default ?? 'none';
    useEffect(() => {
        if (!listening)
            return;
        const accept = (key: string) => {
            if (listening.key === 'DpadModifier' && /^(Mouse|Wheel)/.test(key)) {
                setNote(t("Cette commande attend un modificateur du clavier, par exemple Alt ou Maj."));
                return;
            }
            const previous = value(listening.key).split(',').map(s => s.trim()).filter(s => s && s !== 'none');
            const next = listening.append ? [...new Set([...previous, key])].join(', ') : key;
            onChange(setBinding(text, listening.key, next));
            setListening(null);
            setNote(t("Touche attribuée. Cliquez sur Enregistrer pour la conserver."));
        };
        const keyboard = (e: KeyboardEvent) => {
            e.preventDefault();
            e.stopImmediatePropagation();
            if (e.key === 'Escape') {
                setListening(null);
                return;
            }
            const key = keyboardBinding(e);
            if (key)
                accept(key);
            else
                setNote(t("Cette touche n’est pas reconnue. Choisissez une autre touche."));
        };
        const mouse = (e: MouseEvent) => {
            if ((e.target as HTMLElement).closest('[data-bind-ignore]'))
                return;
            e.preventDefault();
            e.stopImmediatePropagation();
            const key = ['Mouse1', 'Mouse3', 'Mouse2', 'Mouse4', 'Mouse5'][e.button];
            if (key)
                accept(key);
        };
        const wheel = (e: WheelEvent) => {
            e.preventDefault();
            e.stopImmediatePropagation();
            if (e.deltaY)
                accept(e.deltaY < 0 ? 'WheelUp' : 'WheelDown');
        };
        window.addEventListener('keydown', keyboard, true);
        window.addEventListener('mousedown', mouse, true);
        window.addEventListener('wheel', wheel, { passive: false, capture: true });
        return () => { window.removeEventListener('keydown', keyboard, true); window.removeEventListener('mousedown', mouse, true); window.removeEventListener('wheel', wheel, true); };
    }, [listening, text, onChange]);
    return <div className="binding-config" onContextMenu={e => e.preventDefault()}>
    <div className="binding-toolbar"><SegmentedControl size="xs" value={category} onChange={v => { setCategory(v); setListening(null); }} data={[{ value: 'move', label: t("Déplacement") }, { value: 'actions', label: t("Actions") }, { value: 'vehicle', label: t("Véhicules") }, { value: 'menus', label: t("Menus") }]}/><Button data-bind-ignore variant="subtle" onClick={() => { setAdvanced(!advanced); setListening(null); }}>{advanced ? t("Configuration") : t("Avancé")}</Button></div>
    <div className={'binding-note ' + (listening ? 'listening' : '')} role="status">{note || (listening ? t("Appuyez sur une touche, un bouton de souris ou la molette. Échap annule.") : t("Cliquez sur une touche pour la remplacer. + ajoute une autre touche à la même action."))}</div>
    {advanced ? <Textarea aria-label={t("Contenu de bindings.ini")} className="bindings-editor" value={text} onChange={e => onChange(e.currentTarget.value)} rows={13} spellCheck={false}/> : <div className="binding-grid">{controls.filter(c => c.category === category).map(control => <div className={'binding-row ' + (listening?.key === control.key ? 'selected' : '')} key={control.key}><label>{control.label}</label><Button variant="default" aria-label={t("Attribuer : {0}", control.label)} onClick={() => { setNote(''); setListening({ key: control.key, append: false }); }}>{listening?.key === control.key ? 'En attente…' : value(control.key).split(',').map(s => { s = s.trim(); return names[s] || labels[s] || s; }).join(' / ')}</Button><Tooltip label={t("Ajouter une autre touche")}><ActionIcon data-bind-ignore variant="subtle" aria-label={t("Ajouter : {0}", control.label)} onClick={() => { setNote(''); setListening({ key: control.key, append: true }); }}><Plus size={12}/></ActionIcon></Tooltip><Tooltip label={t("Retirer la touche")}><ActionIcon data-bind-ignore variant="subtle" aria-label={t("Effacer : {0}", control.label)} onClick={() => { setListening(null); onChange(setBinding(text, control.key, 'none')); }}><X size={12}/></ActionIcon></Tooltip></div>)}</div>}
    <p className="binding-help">{t("AZERTY/QWERTY : les lettres suivent la position physique du clavier. Les icônes du jeu sont recalculées au prochain démarrage ; F10 → Controls permet aussi de réattribuer les commandes en jeu.")}</p>
  </div>;
}
