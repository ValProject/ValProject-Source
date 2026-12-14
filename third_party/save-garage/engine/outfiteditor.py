# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
import re

import equip
import featurelib as fl
import gamelabels
import garmentdata
import garmentdrops
import garmentnames
import items
import money
import npcpieces
import outfitdata as D
import outfits as O
import tryonpieces
import wearstates

FEATURE = 'outfit_editor'
SEC = O.SEC
WHO = ('lucia', 'jason')
GENERIC = 0xcbe62f7c                                             
BASE = equip.BASE
WORN_RECORD = 0x9d26590d                                          
 
 
 
 
 
 
MAX_KITS = 60
EXPORT_FORMAT, EXPORT_VERSION = 'save-garage-outfit', 1
ENTRY = dict(O.ENTRIES)
BUNDLED_LABELS = {}
for _o in D.OUTFITS:
    if _o['name']:
        BUNDLED_LABELS.setdefault(int(_o['label'], 16), _o['name'])
BUNDLED = {w: [o for o in D.OUTFITS if o['who'] == w and not o.get('story')] for w in WHO}
 
 
STORY = {w: [o for o in D.OUTFITS if o['who'] == w and o.get('story')] for w in WHO}
 
 
 
 
 
 
 
BARE = {}
for _o in D.OUTFITS:
    if _o.get('name') == 'Nudist' and not _o.get('flag') and _o['who'] in WHO:
        BARE.setdefault(_o['who'], {'kits': [[g, s] for g, s in _o['kits']], 'label': _o['label']})
 
 
 
 
 
 
BARE_PIECES = sorted({g for _o in D.OUTFITS if _o.get('name') == 'Nudist' and _o['who'] in WHO for g, _ in _o['kits']})
 
 
PS5_SEEN = {'jason': {(0xf8511dd0, 0x7374b376), (0xfbb41b17, 0xcf0f312f), (0x6fa0a94b, 0x44e21c90), (0x7b3dc03d, 0x44e21c90),
                      (0xbe0ca13f, 0x44e21c90)}, 'lucia': set()}
 
 
SLOT_LOWER = 0x7b3af719                                          
SLOT_UNDER_LOWER = 0x75eb6957                                    
SLOT_SOCKS = 0x74b680fb                                          
LAYERS = (frozenset((SLOT_LOWER, SLOT_UNDER_LOWER)), frozenset((SLOT_LOWER, SLOT_SOCKS)))
 
 
TIGHTS = frozenset((0x5d61ba5b,))
 
UNDIES = frozenset((
    0xb31b16de, 0xa0bb721b, 0x97885fb5, 0x69318308, 0xad9d1171, 0xe78d82f5,   
    0xe24dd101, 0x2f146a8d, 0x65efd847, 0x3cc685f5, 0xe6756d72,   
    0xa4e57279, 0x989459d7, 0x4651b553, 0x341810e0, 0xd888d9bb, 0x8770378f, 0x741290d4, 0x2324eef2,   
    0xb6ba92d3, 0x1db460c5, 0x0f85c468,
    0x33c695c7, 0x5ea4eb83, 0x50724f1e, 0x7a49a2cc, 0x6c1c0671, 0xf0ec9058, 0x03a335c5, 0xd4ffd87f,   
    0xe7097c92, 0x178e531f,
    0x478f0b66, 0x77eeec25, 0x2b21528b, 0x5dda37fc, 0x41197e7b, 0xf85b6d00, 0xe23a40be, 0x07110953,   
    0x395aede6))
ACK_CODES = ('unknown_state', 'unknown_label')
ALLOWED_CODES = ('unwritten_garment', 'untested_state')   
                                                           
HARD_CODES = ('not_compatible', 'hides_outfit', 'bad_state', 'unverified_garment', 'garment_dropped', 'unowned_garment',
              'not_shown')                                 
HIDES_ANY = frozenset(g for v in equip.HIDES.values() for g in v)


 
 
 
_FAMILY = None


def _family(g):
     
    global _FAMILY
    if _FAMILY is None:
        names = {}
        for i, e in items.ITEMS.items():
            if e.get('n'):
                names[i] = e['n']
        for h, v in garmentdata.FOUND.items():
            names.setdefault(int(h, 16), v[0])
        fam = {}
        for i, n in names.items():
            m = re.match(r'(garment_s01_[a-z0-9]+_[a-z0-9]+_\d+)_\d+$', n)
            if m:
                fam.setdefault(m.group(1), []).append(i)
        _FAMILY = {i: tuple(v) for v in fam.values() for i in v}
    return _FAMILY.get(g, ())


def _one_body():
     
    by = {}
    for o in D.OUTFITS:
        for g, _ in o['kits']:
            by.setdefault(int(g, 16), set()).add(o['who'])
    return {g: next(iter(w)) for g, w in by.items() if len(w) == 1 and g not in items.ITEMS}


ONE_BODY = _one_body()


def _body(g):
     
    return ONE_BODY.get(g)


def _hex(v):
    return '%08x' % v


def _entry(doc, who):
    return next(e for e in doc[fl.CODE][fl.key(SEC)][O.K_PLAYERS] if e.get('$key') == '0x%08x' % ENTRY[who])


def _recs(entry):
     
    out = {}
    for r in entry[O.K_OUTFITS]:
        out[int(r['$key'], 16)] = ([(int(k[equip.K_KIT]['$data'], 16), int(k[equip.K_STATE]['$data'], 16)) for k in r[equip.K_KITS]],
                                   int(r['$0xce95106e']['$data'], 16), r['$0xd690d968'])
    return out


 
 
_parsed = fl.TextMemo(json.loads, size=3)


class _Evidence:
     

    def __init__(self, t, inv_txt, who):
        self.who = who
        self.t = t
        doc = _parsed(t)
        self.entry = _entry(doc, who)
        self.recs = _recs(self.entry)
        self.states = {}
        self.whole = set()                                       
        self.whole_kits = set()                                  
         
         
        self.unknown = {slot for slot, (kits, label, flag) in self.recs.items()
                        if slot in O.OUTFIT_SLOTS and not label and (kits or flag)}
        for slot, (kits, label, flag) in self.recs.items():
            if slot in self.unknown:
                continue
            for g, s in kits:
                self.states.setdefault(g, set()).add(s)
            self.whole.add((tuple(kits), label, flag))
            self.whole_kits.add(frozenset(g for g, _ in kits))
        for o in BUNDLED[who]:
            kits = [(int(g, 16), int(s, 16)) for g, s in o['kits']]
            for g, s in kits:
                self.states.setdefault(g, set()).add(s)
            self._add_whole(o, kits)
        self.story_states = {}                                   
        for o in STORY[who]:
            kits = [(int(g, 16), int(s, 16)) for g, s in o['kits']]
            for g, s in kits:
                self.story_states.setdefault(g, set()).add(s)
            self._add_whole(o, kits)
         
         
        self.known_states = (set(equip.STATES) | {x for v in self.states.values() for x in v} | {st for _, st in PS5_SEEN[who]}
                             | {x for _, sts in wearstates.GAME[who].values() for x in sts}
                             | {x for v in self.story_states.values() for x in v})
        self.labels = {GENERIC: 'Outfit'}
        for lab, name in BUNDLED_LABELS.items():
            self.labels.setdefault(lab, name)
        for slot, (kits, label, flag) in self.recs.items():
            if label:
                self.labels.setdefault(label, O.label_name(label))       
        try:
            self.rows = equip._wardrobes(inv_txt).get(who, (None, []))[1]
            self.inv_ok = who in equip._wardrobes(inv_txt)
        except fl.FeatureError:
            self.rows, self.inv_ok = [], False
        self.rowmap = equip._row_slots(self.rows)
        self.owned = {i for i, _, _ in self.rows}
        self.worn = {i for i, _, f in self.rows if f}

    def _add_whole(self, o, kits):
         
        drop = {int(g, 16) for g in O.OWNED_ONLY.get(o['id'], ())}
        for ks in ([kits, [k for k in kits if k[0] not in drop]] if drop else [kits]):
            self.whole.add((tuple(ks), int(o['label'], 16), o['flag']))
            self.whole_kits.add(frozenset(g for g, _ in ks))

    def catalog(self, g):
         
        e = items.ITEMS.get(g)
        if not e or e['l'] != 4:
            return None
        return 'mine' if items.WHO_CODE[self.who] in e['c'] else 'other'

    def ownable(self, g):
         
        return not self.inv_ok or g in self.owned or (self.catalog(g) == 'mine' and g not in items.OWNER_ONLY)

    def garment(self, g, s, allow=False, whole=False, untested=False):
         
        if g in equip.HIDES.get(self.who, {}):           
            return ['hides_outfit']
        if s not in self.known_states:
            return ['bad_state']
        if (g, s) in PS5_SEEN[self.who]:
            return []
        cat = self.catalog(g)
        seen = self.states.get(g)
        story = self.story_states.get(g, ())
        if cat == 'other' and not seen and not story:
            return ['not_compatible']
         
         
        tw = items.TRY_ON.get(_hex(g), {}).get('who') or (tryonpieces.BY_ID.get(_hex(g)) or {}).get('who')
        if tw not in (None, self.who) and not seen and not story:
            return ['not_compatible']
        if cat is None and _body(g) not in (None, self.who) and g not in HIDES_ANY and not seen and not story:
            return ['not_compatible']                    
        if g in tryonpieces.NO_SHOW_INT:                 
            return ['not_shown']
        out = []
        if cat is None and not seen and not story:
            if not allow:
                return ['unverified_garment']
            if g in HIDES_ANY:
                return ['hides_outfit']
            if g in garmentdrops.DROPPED and g not in tryonpieces.DROPPED_OK:    
                return ['garment_dropped']
            return ['unwritten_garment']                 
        if not whole and not self.ownable(g):            
            if not allow:
                return ['unowned_garment']
            out.append('unwritten_garment')
        if s in story:                                   
            pass
        elif seen:
            if s not in seen and s not in self.kind_states(g):   
                out.append('unknown_state')
        else:
            slot = equip._kit_slot(g, self.rowmap)
            st = None
            if slot is not None:
                st, _ = equip.state_for(self.t, self.who, g, slot, self.rowmap)
            if st != s and self.family_state(g) != s and s not in self.game_states(g) and s not in self.kind_states(g):
                out.append('untested_state' if untested and cat == 'mine' and s in (self.guess(g), BASE) else 'unknown_state')
        return out

    def game_states(self, g):
         
        k, sts = wearstates.GAME[self.who].get(g, (None, ()))
        return sts if k == 'item' else sts[:1] if k == 'model' else ()

    def kind_states(self, g):
         
        return equip.kind_states(self.who, g) if equip.no_base(self.who, g) else ()

    def guess(self, g):
         
        c = {}
        k, sts = wearstates.GAME[self.who].get(g, (None, ()))
        for i, st in enumerate(sts if k else ()):
            c[st] = c.get(st, 0) + len(sts) - i
        for x in _family(g):
            if x != g:
                for st in self.states.get(x, ()):
                    c[st] = c.get(st, 0) + 1
        c = {st: n for st, n in c.items() if st in self.known_states}
        if not c and self.kind_states(g):                
            return self.kind_states(g)[0]
        return max(sorted(c), key=lambda st: (c[st], st == BASE)) if c else BASE

    def untested(self):
         
        recs = equip._records(self.t, self.who)
        by_slot = {}
        for k, st in recs:
            by_slot.setdefault(equip._kit_slot(k, self.rowmap), set()).add(st)
        code, ps5 = items.WHO_CODE[self.who], {x for x, _ in PS5_SEEN[self.who]}
        out = []
        for g, e in items.ITEMS.items():
            if e['l'] != 4 or code not in e['c'] or g in self.states or g in ps5:
                continue
            slot = equip._kit_slot(g, self.rowmap)
            if slot is not None:
                seen = by_slot.get(slot, set()) | {int(x, 16) for x in equip.STATES_SEEN_BY.get(self.who, {}).get(slot, {})}
                if seen <= {BASE}:
                    continue
            if self.family_state(g) is None and not self.game_states(g) and not self.kind_states(g):
                out.append(_hex(g))
        return sorted(out)

    def guesses(self):
         
        return {h: _hex(self.guess(int(h, 16))) for h in self.untested()}

    def model_states(self):
         
        code, out = items.WHO_CODE[self.who], {}
        for g, e in items.ITEMS.items():
            if e['l'] == 4 and code in e['c'] and g not in self.states:
                st = self.family_state(g)
                if st is None and self.game_states(g):
                    st = self.game_states(g)[0]
                if st is None and self.kind_states(g):       
                    st = self.kind_states(g)[0]
                if st is not None:
                    out[_hex(g)] = _hex(st)
        return out

    def family_state(self, g):
         
        sts = {st for x in _family(g) if x != g for st in self.states.get(x, ())}
        sts |= {st for x, st in PS5_SEEN[self.who] if x != g and x in _family(g)}
        return next(iter(sts)) if len(sts) == 1 else None

    def component(self, g, s):
         
        e = items.ITEMS.get(g) or {}
        slot = equip._kit_slot(g, self.rowmap)
        n = None if e else npcpieces.info(g)
        return {'id': _hex(g), 'state': _hex(s), 'name': e.get('t') or e.get('n') or D.NAMES.get(_hex(g)) or equip.EXTRA_NAMES.get(g),
                'label': garmentnames.label(g) or (n and n['name']), 'labelParts': garmentnames.parts(g),
                'slot': _hex(slot) if slot else None, 'slotName': equip.SLOT_NAME.get(slot) if slot else None,
                'cat': e['cat'] if e else None, 'catalog': self.catalog(g), 'owned': (g in self.owned) if self.inv_ok else None,
                'worn': (g in self.worn) if self.inv_ok else None, 'seen': g in self.states, **({'npc': n} if n else {})}

    def shown(self):
         
        out = {g: set(s) for g, s in self.states.items()}
        for g, s in PS5_SEEN[self.who]:
            out.setdefault(g, set()).add(s)
        return {_hex(g): sorted(map(_hex, s)) for g, s in sorted(out.items())}


 
def _take_off(t, ev, who, worn_elsewhere):
     
    try:
        in_kits = {k for k, _ in equip._active(t, who)[1]}
    except fl.FeatureError:
        return []
    out = []
    for x in worn_elsewhere:
        h = int(x, 16)
        r = equip.resolve(h)
        if not r['known'] or r['kind'] == 'vest' or who not in r['who'] or h in in_kits:
            continue
        slot = int(r['slot'], 16)
        if any(i == h and sl == slot and f for i, sl, f in ev.rows):
            out.append(x)
    return out


def read(b):
     
    s = fl.Save(b)
    try:
        t = s.text(SEC)
    except money.SaveError:
        t = None
    inv = s.text(money.SEC_INV)
    problem = detail = None
    try:
        if t is None:
            raise O._bad('the PlayerAppearance section (9653b39d) is missing from this save')
        O._layout(t)
    except fl.FeatureError as e:
        problem, detail = 'outfits_layout', getattr(e, 'detail', None)
    chars = []
    for who in WHO:
        c = {'key': who, 'problem': problem, 'problemDetail': detail, 'current': None, 'slots': [], 'labels': [], 'states': [], 'shown': {}}
        if t is None:
            chars.append(c)
            continue
        try:
            ev = _Evidence(t, inv, who)
        except (KeyError, ValueError, TypeError, StopIteration, IndexError):
            c['problem'] = c['problem'] or 'outfits_layout'
            chars.append(c)
            continue
        act = int(ev.entry[equip.K_ACTIVE]['$data'], 16)
        pref = int(ev.entry['$0x8272bc03']['$data'], 16)
        kits = ev.recs.get(act, ([], 0, 0))[0]
        c['current'] = {'slot': _hex(act), 'preferred': _hex(pref), 'kits': [ev.component(g, st) for g, st in kits],
                        'wornElsewhere': [_hex(i) for i, _, f in ev.rows if f and i not in {g for g, _ in kits}]}
        c['current']['takeOff'] = _take_off(t, ev, who, c['current']['wornElsewhere'])
         
         
        if act == WORN_RECORD:
            import npcdress
            c['current']['lookPieces'] = [_hex(g) for g in dict.fromkeys(g for g, _ in kits) if npcdress.is_piece(who, _hex(g))]
        for slot in O.SLOTS:
            if slot not in O.OUTFIT_SLOTS:
                continue
            k, label, flag = ev.recs[slot]
            c['slots'].append({'slot': _hex(slot), 'empty': not k and not label and not flag, 'leftover': not k and label not in (0, GENERIC),
                               'unknown': slot in ev.unknown, 'pieces': len(k),
                               'label': _hex(label),
                               'labelName': ev.labels.get(label) if label else None, 'flag': flag,
                               'kits': [ev.component(g, st) for g, st in k], 'listed': slot != O.HIDDEN})
        c['unknownSlots'] = [{'slot': _hex(sl), 'number': n, 'pieces': len(ev.recs[sl][0])}
                             for n, sl in enumerate((x for x in O.SLOTS if x in O.OUTFIT_SLOTS), 1) if sl in ev.unknown]
        c['labels'] = [{'hash': _hex(h), 'name': n} for h, n in sorted(ev.labels.items(), key=lambda x: (x[1] is None, x[1] or '', x[0]))]
        seen = {s for x in ev.states.values() for s in x} | set(equip.STATES)
        c['states'] = [{'hash': _hex(s), 'name': equip.STATES.get(s)} for s in sorted(seen, key=lambda s: (s != BASE, equip.STATES.get(s) or '~', s))]
        c['shown'] = ev.shown()
         
        c['owned'] = sorted(_hex(g) for g in ev.owned) if ev.inv_ok else None
        c['wholeOutfits'] = sorted(sorted(_hex(g) for g in w) for w in ev.whole_kits if w)
        c['untested'] = ev.untested()
        c['modelStates'] = ev.model_states()
        c['guessStates'] = ev.guesses()
        c['barePreset'] = BARE.get(who)              
        c['noShow'] = tryonpieces.NO_SHOW_IDS[who]   
        chars.append(c)
     
    return {'feature': FEATURE, 'characters': chars, 'maxKits': MAX_KITS, 'generic': _hex(GENERIC), 'trunkPieces': O.trunk_ids(), 'maskPieces': O.mask_ids(),
            'armourPieces': O.armour_ids(), 'barePieces': list(BARE_PIECES), 'notShown': tryonpieces.NOT_SHOWN,
            'layers': [sorted(_hex(x) for x in p) for p in LAYERS], 'pieceLayers': [sorted(map(_hex, TIGHTS)), sorted(map(_hex, UNDIES))],
            'risk': 'experimental'}


 
def export(b, who, slot):
     
    if who not in WHO:
        raise fl.FeatureError('bad_request')
    si = equip.parse_hash(slot)
    if si not in O.OUTFIT_SLOTS:
        raise fl.FeatureError('not_offered')
    t = fl.Save(b).text(SEC)
    O._layout(t)
    kits, label, flag = _recs(_entry(json.loads(t), who))[si]
    return {'format': EXPORT_FORMAT, 'version': EXPORT_VERSION, 'character': who, 'slot': _hex(si), 'label': _hex(label),
            'labelName': BUNDLED_LABELS.get(label) or O.label_name(label), 'flag': flag,
            'kits': [[_hex(g), _hex(s)] for g, s in kits]}


def from_export(obj):
     
    if not isinstance(obj, dict) or obj.get('format') != EXPORT_FORMAT or obj.get('version') != EXPORT_VERSION:
        raise fl.FeatureError('bad_export')
    who, slot, kits = obj.get('character'), obj.get('slot'), obj.get('kits')
    if who not in WHO or not isinstance(slot, str) or not isinstance(kits, list):
        raise fl.FeatureError('bad_export')
    try:
        target = _target({'kits': kits, 'label': obj.get('label'), 'flag': obj.get('flag')})
        si = equip.parse_hash(slot)
    except fl.FeatureError as e:
        raise fl.FeatureError('bad_export') from e
    return who, _hex(si), {'kits': [[_hex(g), _hex(s)] for g, s in target[0]], 'label': _hex(target[1]), 'flag': target[2]}


 
def _target(x):
     
    if x is None:
        return (), 0, 0
    if not isinstance(x, dict) or set(x) - {'kits', 'label', 'flag', 'allowUnwritten'}:
        raise fl.FeatureError('bad_request')
    if not isinstance(x.get('allowUnwritten', False), bool):
        raise fl.FeatureError('bad_request')
    kits = x.get('kits', [])
    if not isinstance(kits, list):
        raise fl.FeatureError('bad_request')
    if len(kits) > MAX_KITS:
        raise fl.FeatureError('too_many_kits')
    out = []
    for k in kits:
        if not isinstance(k, (list, tuple)) or len(k) != 2:
            raise fl.FeatureError('bad_request')
        out.append((equip.parse_hash(k[0]), equip.parse_hash(k[1])))
    if len({g for g, _ in out}) != len(out):
        raise fl.FeatureError('bad_request')                     
    label = x.get('label', '0')
    label = 0 if label in (0, '0', '00000000', '0x00000000', None) else equip.parse_hash(label)
    flag = x.get('flag', 0)
    if not isinstance(flag, int) or isinstance(flag, bool) or not 0 <= flag <= 999:
        raise fl.FeatureError('bad_request')
    if out and not label:
        raise fl.FeatureError('unnamed_outfit')
    if not out and flag:
        raise fl.FeatureError('bad_request')                     
    return tuple(out), label, flag


def _norm(edit):
     
    if not isinstance(edit, dict) or set(edit) - set(WHO):
        raise fl.FeatureError('bad_request')
    out = {}
    for who in WHO:
        c = edit.get(who)
        if c is None:
            continue
        if not isinstance(c, dict) or set(c) - {'slots', 'acknowledgeUnverified', 'allowUntested'} or not isinstance(c.get('slots', {}), dict):
            raise fl.FeatureError('bad_request')
        ack, unt = c.get('acknowledgeUnverified', False), c.get('allowUntested', False)
        if not isinstance(ack, bool) or not isinstance(unt, bool):
            raise fl.FeatureError('bad_request')
        slots = {}
        for sk, x in c.get('slots', {}).items():
            si = equip.parse_hash(sk) if isinstance(sk, str) else None
            if si is None:
                raise fl.FeatureError('bad_request')
            if si not in O.OUTFIT_SLOTS:
                raise fl.FeatureError('not_offered')
            slots[si] = _target(x)
        if slots:
            out[who] = (slots, ack, unt)
    return out


def _allowed(edit):
     
    out = {}
    for who, c in (edit or {}).items():
        for sk, x in ((c or {}).get('slots') or {}).items():
            if isinstance(x, dict) and x.get('allowUnwritten') is True and (x.get('kits') or []):
                out.setdefault(who, set()).add(equip.parse_hash(sk))
    return out


def _whole(ev, si, kits):
     
    have = {g for g, _ in kits}
    out = {g for w in ev.whole_kits if w and have.issuperset(w) for g in w}
     
     
    out = {g for g in out if not (ev.inv_ok and g not in ev.owned and O.owned_only(g, ev.who))}
    return out | (have & {g for g, _ in ev.recs.get(si, ((), 0, 0))[0]})


def _where(e, who, si):
     
    e.part, e.field = 'outfitEditor', '%s:%s' % (who, _hex(si))
    return e


def slot_clash(at):
     
    by = {}
    for g, sl in at:
        if sl is not None:
            by.setdefault(sl, []).append(g)
    for sl, gs in by.items():
        if len(gs) < 2:
            continue
        if sl == SLOT_UNDER_LOWER and len(gs) == 2 and len(TIGHTS.intersection(gs)) == 1 and len(UNDIES.intersection(gs)) == 1:
            continue
        return True
    return False


def check(b, edit):
     
    plan = _norm(edit)
    allowed = _allowed(edit)
    s = fl.Save(b)
    t = s.text(SEC)
    O._layout(t)
    inv = s.text(money.SEC_INV)
    out = {}
    for who, (slots, ack, unt) in plan.items():
        ev = _Evidence(t, inv, who)
        worn = equip.parse_hash(ev.entry[O.ENTRY_KEYS[2]]['$data'])          
        res = {}
        for si, (kits, label, flag) in slots.items():
            if si == worn:
                raise _where(fl.FeatureError('slot_worn'), who, si)
            if si in ev.unknown and (kits or label or flag):         
                raise _where(fl.FeatureError('slot_unknown'), who, si)
            probs = []
            whole = _whole(ev, si, kits)
            for g, st in kits:
                p = ev.garment(g, st, si in allowed.get(who, ()), g in whole, unt)
                for hard in HARD_CODES:
                    if hard in p:
                        raise _where(fl.FeatureError(hard, _hex(g)), who, si)
                probs += [x for x in p if x not in probs]
            if slot_clash([(g, equip._kit_slot(g, ev.rowmap)) for g, _ in kits]):    
                raise _where(fl.FeatureError('slot_clash'), who, si)
            if label and label not in ev.labels:
                if label not in gamelabels.OWNER_LABELS:
                    raise _where(fl.FeatureError('bad_label'), who, si)
                probs.append('unknown_label')
            if flag and ev.recs[si][2] != flag and (tuple(kits), label, flag) not in ev.whole:
                raise _where(fl.FeatureError('unverified_flag'), who, si)
            res[_hex(si)] = probs
        out[who] = res
    return out


def check_pieces(b, edit):
     
    plan = _norm(edit)
    allowed = _allowed(edit)
    s = fl.Save(b)
    t = s.text(SEC)
    O._layout(t)
    inv = s.text(money.SEC_INV)
    out = {}
    for who, (slots, ack, unt) in plan.items():
        ev = _Evidence(t, inv, who)
        res = out.setdefault(who, {})
        for si, (kits, label, flag) in slots.items():
            whole = _whole(ev, si, kits)
            res[_hex(si)] = {_hex(g): ev.garment(g, st, si in allowed.get(who, ()), g in whole, unt) for g, st in kits}
    return out


def apply(b, edit):
     
    plan = _norm(edit)
    if not plan:
        return b, []
    problems = check(b, edit)
    for who, (slots, ack, unt) in plan.items():
        for sk, probs in problems[who].items():
            acks = [p for p in probs if p not in ALLOWED_CODES]
            if acks and not ack:
                raise _where(fl.FeatureError(acks[0]), who, int(sk, 16))
    s0 = fl.Save(b)
    t0 = s0.text(SEC)
    spans0 = O._layout(t0)
    writes = {}
    for who, (slots, ack, unt) in plan.items():
        for si, (kits, label, flag) in slots.items():
            rec = O.record_text(si, kits, label, flag)
            if t0[spans0[who][si][0]:spans0[who][si][1]] != rec:
                writes.setdefault(who, {})[si] = rec
    if not writes:
        return b, []
     
    log, b1 = [], b
    add = []
    inv = s0.text(money.SEC_INV)
    for who in WHO:
        if who not in writes:
            continue
        ev = _Evidence(t0, inv, who)
        want = []
        for si in writes[who]:
            for g, _ in plan[who][0][si][0]:
                if ev.catalog(g) == 'mine' and g not in want and g not in items.OWNER_ONLY:    
                    want.append(g)
        if want and not ev.inv_ok:
            raise fl.FeatureError('items_layout')
        add += [{'owner': who, 'item': _hex(g)} for g in want if g not in ev.owned]
    if add:
        b1, ilog = items.apply(b, {'add': add})
        for x in ilog:
             
             
             
            if x.get('what') == 'items' and x.get('character') in O.NAME:
                x['label'] = 'Items added for edited outfits (%s)' % O.NAME[x['character']]
        log += ilog
     
    s = fl.Save(b1)
    t = s.text(SEC)
    if t != t0:
        raise fl.FeatureError('verify_failed')
    spans = O._layout(t)
    t2 = t
    for a, z, new in sorted((spans[who][si] + (rec,) for who, w in writes.items() for si, rec in w.items()), key=lambda x: -x[0]):
        t2 = t2[:a] + new + t2[z:]
    O._verify(t, t2, writes)
    s.set_text(SEC, t2)
    out = s.build()
    old = {who: _recs(_entry(json.loads(t), who)) for who in writes}
    for who in WHO:
        for si, rec in sorted(writes.get(who, {}).items()):
            k, label, flag = plan[who][0][si]
            ok, olabel, _ = old[who][si]
            what = 'cleared' if not k and not label else 'set' if not ok and not olabel else 'edited'
            log.append({'what': 'outfits', 'label': 'Outfit slot %s %s (%s)' % (_hex(si), what, O.NAME[who]),
                        'from': len(ok), 'to': len(k), 'character': who, 'slot': _hex(si), 'garments': len(k),
                        'unverified': problems[who][_hex(si)]})
    return out, log
