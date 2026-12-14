# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
import re

import featurelib as fl
import gamelabels
import gamewardrobeitems
import garmentdata
import guns
import items
import money
import outfitdata as D
import tryonpieces

FEATURE = 'outfits'
SEC = 0x9653b39d
K_PLAYERS = '$0x32fe6867'                                        
K_OUTFITS = '$0x05d6ce7c'                                        
ENTRY_KEYS = ('$key', K_OUTFITS, '$0x6a7e136d', '$0x8272bc03', '$0x5e8a4ee1', '$0x65be54f8', '$0x80f2b967', '$0xcabbe057',
              '$0x86a96822', '$0xfb82c1d0', '$0x3d5b2169')      
ENTRIES = (('jason', 0x072b3ff4), ('lucia', 0xd058819f))        
NAME = guns.NAME
NTH = guns.NTH
ITEM_LIMIT, ITEM_MAX, ITEM_HEADROOM = money.ITEM_LIMIT, money.ITEM_MAX, money.ITEM_HEADROOM
SLOTS = tuple(int(x, 16) for x in D.SLOTS)
OUTFIT_SLOTS = frozenset(int(x, 16) for x in D.OUTFIT_SLOTS)
OUTFIT_ORDER = tuple(s for s in SLOTS if s in OUTFIT_SLOTS)     
OUTFIT_LABEL = 0xcbe62f7c                                        
HIDDEN = 0xa1205245                                              
LISTED = tuple(s for s in OUTFIT_ORDER if s != HIDDEN)           
LIMIT = 10                                                       
BY_ID = {o['id']: o for o in D.OUTFITS}
ORDER = {who: [o['id'] for o in D.OUTFITS if o['who'] == who] for who, _ in ENTRIES}
 
 
 
RETIRED = {'l-ca6379ea': ('lucia', 'Officer XXX')}             
GEAR = ('weapon', 'weapon_kit') + items.PART_KINDS
_KIT = rb'\{"\$0x65121749":\{"\$data":"0x[0-9a-f]{8}"\},"\$0x3eaddcd7":\{"\$data":"0x[0-9a-f]{8}"\}\}'
RECORD = re.compile(rb'\{"\$key":"0x([0-9a-f]{8})","\$0xfb5bb20d":\[((?:' + _KIT + rb'(?:,' + _KIT + rb')*)?)\],'
                    rb'"\$0x890aca98":\[\],"\$0xce95106e":\{"\$data":"0x([0-9a-f]{8})"\},"\$0xd690d968":([0-9]+)\}')
KEY_LEN = len(b'{"$key":"0x00000000"')                           


 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
TRUNK_SLOT = 0x31ef8d0c                                          
TRUNK_KINDS = re.compile(r'masks[a-z]*|wrapbalaclava|wrapneckgaiter|wrapbandana|backpacktank')    
 
 
 
 
TRUNK_COSTUME = frozenset({0x6fa0a94b, 0x796bab68, 0xcbab7572}) | tryonpieces.TRUNK
 
 
 
 
NO_TRUNK_MODELS = frozenset(p['model'] for p in tryonpieces.PIECES if not p['trunk'])


def _kind(g):
     
    e = items.ITEMS.get(g) or {}
    name = e.get('n') or (garmentdata.FOUND.get('%08x' % g) or [None])[0] or D.NAMES.get('%08x' % g) or ''
    m = re.match(r'garment_s01_([a-z]+)_', name)
    if m:
        return m.group(1), None
    p = tryonpieces.BY_ID.get('%08x' % g)
    if p:
        return p['model'].split('_')[0], p['model']
    v = items.FAMILIES_PAGE['vars'].get('%08x' % g)
    m = re.match(r'^[LJ]:(([a-z]+)_(?:fr1|mr1)_\d{3})', items.FAMILIES_PAGE['keys'][v[0]]) if v else None
    return (m.group(2), m.group(1)) if m else (None, None)


def trunk_piece(g):
     
    g = int(g, 16) if isinstance(g, str) else g
    if g in TRUNK_COSTUME:
        return True
    if '%08x' % g in tryonpieces.BY_ID:
        return False                                             
    e = items.ITEMS.get(g) or {}
    if e.get('s') and int(e['s'], 16) == TRUNK_SLOT:
        return True
    kind, model = _kind(g)
    return bool(kind and TRUNK_KINDS.fullmatch(kind) and model not in NO_TRUNK_MODELS)


def mask_piece(g):
     
    g = int(g, 16) if isinstance(g, str) else g
    p = tryonpieces.BY_ID.get('%08x' % g)
    if p is not None and p['trunk'] and p['sub'] != 'masks':
        return False                                     
    return trunk_piece(g) and _kind(g)[0] != 'backpacktank'


def trunk_pieces(kits):
     
    out = []
    for k in kits:
        g = k[0] if isinstance(k, (list, tuple)) else k
        h = g if isinstance(g, str) else '%08x' % g
        if trunk_piece(h) and h not in out:
            out.append(h)
    return out


_TRUNK_IDS = None
_MASK_IDS = None


def trunk_ids():
     
    global _TRUNK_IDS
    if _TRUNK_IDS is None:
        cand = (set(items.ITEMS) | {int(x, 16) for x in garmentdata.FOUND} | {int(x, 16) for x in D.NAMES} | TRUNK_COSTUME
                | {int(x, 16) for x in items.FAMILIES_PAGE['vars']})
        _TRUNK_IDS = sorted('%08x' % g for g in cand if trunk_piece(g))
    return _TRUNK_IDS


def mask_ids():
     
    global _MASK_IDS
    if _MASK_IDS is None:
        _MASK_IDS = [h for h in trunk_ids() if mask_piece(h)]
    return _MASK_IDS


 
 
 
 
 
 
 
 
def armour_piece(g):
     
    g = int(g, 16) if isinstance(g, str) else g
    kind, _ = _kind(g)
    return bool(kind and kind.startswith('armortorso') and kind != 'armortorsomilitary')


_ARMOUR_IDS = None


def armour_ids():
     
    global _ARMOUR_IDS
    if _ARMOUR_IDS is None:
        cand = (set(items.ITEMS) | {int(x, 16) for x in garmentdata.FOUND} | {int(x, 16) for x in D.NAMES}
                | {int(x, 16) for x in items.FAMILIES_PAGE['vars']})
        _ARMOUR_IDS = sorted('%08x' % g for g in cand if armour_piece(g))
    return _ARMOUR_IDS


def record_text(slot, kits, label, flag):
     
    k = b','.join(b'{"$0x65121749":{"$data":"0x%08x"},"$0x3eaddcd7":{"$data":"0x%08x"}}' % (g, s) for g, s in kits)
    return (b'{"$key":"0x%08x","$0xfb5bb20d":[' % slot + k
            + b'],"$0x890aca98":[],"$0xce95106e":{"$data":"0x%08x"},"$0xd690d968":%d}' % (label, flag))


def empty_text(slot):
    return record_text(slot, (), 0, 0)


def outfit_text(o, slot=None, drop=()):
     
    return record_text(int(o['slot'], 16) if slot is None else slot,
                       [(int(g, 16), int(s, 16)) for g, s in o['kits'] if g not in drop], int(o['label'], 16), o['flag'])


def _bodies(o):
     
    return {_body(outfit_text(o)), _body(outfit_text(o, drop=OWNED_ONLY.get(o['id'], ())))}


def _body(rec):
     
    return rec[KEY_LEN:]


def _catalog(g, who):
     
    e = items.ITEMS.get(int(g, 16))
    if e and int(g, 16) in items.OWNER_ONLY:
        return None                                      
    return e if e and items.WHO_CODE[who] in e['c'] and e['k'] not in GEAR else None


def owned_only(g, who):
     
    h = g if isinstance(g, str) else '%08x' % g
    return (h in gamewardrobeitems.GAME_ITEMS and _catalog(h, who) is None
            and ((gamewardrobeitems.NOT_OFFERED.get(h) or (None, None))[1] == 'garment' or int(h, 16) in items.OWNER_ONLY))


 
OWNED_ONLY = {o['id']: tuple(g for g, _ in o['kits'] if owned_only(g, o['who'])) for o in D.OUTFITS}
OWNED_ONLY = {i: gs for i, gs in OWNED_ONLY.items() if gs}


def left_out(o, have):
     
    return [g for g in OWNED_ONLY.get(o['id'], ()) if have is None or int(g, 16) not in have]


def _have(b, who):
     
    try:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
        return items._State(invs[NTH[who]], who).have
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return None


 
def slot_words(slot):
     
    if slot in OUTFIT_SLOTS:
        return 'outfit slot %d (%08x)' % (OUTFIT_ORDER.index(slot) + 1, slot)
    return 'game slot %08x' % slot


def _unknown(rec):
     
    m = RECORD.fullmatch(rec)
    if not m or m.group(3) != b'00000000':
        return False
    return bool(m.group(2)) or m.group(4) != b'0'


def unknown_slots(recs):
     
    return {slot: len(_KITS.findall(rec)) for slot, rec in recs.items() if _unknown(rec)}


def _bad(detail):
     
    e = fl.FeatureError('outfits_layout')
    e.detail = detail
    return e


def _layout(t):
     
    try:
        try:
            s, _ = fl.walk(t, fl.CODE, fl.key(SEC), K_PLAYERS)
        except (fl.FeatureError, ValueError, IndexError, KeyError, TypeError) as e:
            raise _bad('PlayerSavedOutfits ($0x32fe6867) is not in the PlayerAppearance section: this save has no saved-outfit data yet '
                       '(or the game wrote it in another layout)') from e
        entries = fl.elements(t, s)
        if len(entries) != len(ENTRIES):
            raise _bad('PlayerSavedOutfits holds %d character entries, expected %d (Jason, Lucia)' % (len(entries), len(ENTRIES)))
        out = {}
        for (who, h), (a, _) in zip(ENTRIES, entries):
            mem = fl.members(t, a)
            keys = tuple(k for k, _, _ in mem)
            if keys != ENTRY_KEYS:
                raise _bad('%s: the entry has keys %s, expected %s' % (who, [k for k in keys if k not in ENTRY_KEYS] or 'in another order',
                                                                       [k for k in ENTRY_KEYS if k not in keys] or 'the same keys'))
            if t[mem[0][1]:mem[0][2]] != b'"0x%08x"' % h:
                raise _bad('%s: the entries are not in the order Jason, Lucia' % who)
            recs = fl.elements(t, mem[1][1])
            if len(recs) != len(SLOTS):
                raise _bad('%s: %d saved-outfit slots, expected %d' % (who, len(recs), len(SLOTS)))
            spans = {}
            for slot, (ra, rz) in zip(SLOTS, recs):
                m = RECORD.fullmatch(t[ra:rz])
                if not m:
                    raise _bad('%s: %s is not a record of the expected shape (kits, WardrobeName, flag)' % (who, slot_words(slot)))
                if int(m.group(1), 16) != slot:
                    raise _bad('%s: slot %08x is where %s was expected (the slots are in another order)' % (who, int(m.group(1), 16), slot_words(slot)))
                kits, named = bool(m.group(2)), m.group(3) != b'00000000'
                 
                 
                if slot not in OUTFIT_SLOTS and named:
                    raise _bad('%s: game slot %08x is named (this save uses a slot Save Garage treats as the game\'s own)' % (who, slot))
                if slot not in OUTFIT_SLOTS and not kits and not named and m.group(4) != b'0':
                    raise _bad('%s: game slot %08x is empty but its flag is set' % (who, slot))
                spans[slot] = (ra, rz)
            out[who] = spans
        return out
    except (fl.FeatureError, ValueError, IndexError, KeyError, TypeError) as e:
        if isinstance(e, fl.FeatureError) and hasattr(e, 'detail'):
            raise
        err = fl.FeatureError('outfits_layout')
        err.detail = 'the section could not be read (%s)' % type(e).__name__
        raise err from e


 
 
_layout = fl.TextMemo(_layout, copy=lambda spans: {who: dict(v) for who, v in spans.items()})


def _slots(t, spans):
     
    return {slot: t[spans[slot][0]:spans[slot][1]] for slot in OUTFIT_ORDER}


def _at(recs, o):
     
    bodies = _bodies(o)
    return next((slot for slot, rec in recs.items() if _body(rec) in bodies), None)


def _leftover(slot, rec):
     
    m = RECORD.fullmatch(rec)
    return bool(m) and not m.group(2) and m.group(3) not in (b'00000000', b'%08x' % OUTFIT_LABEL)


def _vacant(slot, rec):
     
    return rec == empty_text(slot) or _leftover(slot, rec)


def _worn(t):
     
    out = {}
    for e in json.loads(t)[fl.CODE][fl.key(SEC)][K_PLAYERS]:
        for who, h in ENTRIES:
            if e.get('$key') == '0x%08x' % h:
                out[who] = int(e[ENTRY_KEYS[2]]['$data'], 16)
    return out


def _in_use(recs):
     
    return sum(1 for slot, rec in recs.items() if not _vacant(slot, rec))


_KITS = re.compile(rb'"\$0x65121749":\{"\$data":"0x([0-9a-f]{8})"\},"\$0x3eaddcd7":\{"\$data":"0x([0-9a-f]{8})"\}')
LABEL_NAMES = {}                                                 
for _o in D.OUTFITS:
    if _o['name']:
        LABEL_NAMES.setdefault(int(_o['label'], 16), _o['name'])


def label_name(label):
     
    if label == OUTFIT_LABEL:
        return 'Outfit'
    return LABEL_NAMES.get(label) or gamelabels.OWNER_LABELS.get(label)


def _what(rec):
     
    m = RECORD.fullmatch(rec)
    if not m:
        return None, None, []
    return int(m.group(3), 16), int(m.group(4)), [(g.decode(), st.decode()) for g, st in _KITS.findall(m.group(2))]


def _state(recs, o):
     
    if _at(recs, o) is not None:
        return 'has'
    room = _in_use(recs) < LIMIT and any(_vacant(slot, recs[slot]) for slot in LISTED)
    return 'add' if room else 'slot_in_use'


def _plan(recs, adds, clears, places, have=None):
     
    target = {slot: empty_text(slot) for slot in clears}
    vacant = [slot for slot in OUTFIT_ORDER if slot in clears or _vacant(slot, recs[slot])]    
    odd = unknown_slots(recs)                                       
    free = [slot for slot in vacant if slot != HIDDEN and slot not in odd]    
    held = {_body(rec) for slot, rec in recs.items() if slot not in clears and not _vacant(slot, rec)}    
    states, where, chosen = {}, {}, set(places.values())
    filled = len(OUTFIT_ORDER) - len(vacant)                        

    def put(i, slot):
        nonlocal filled
        o = BY_ID[i]
        free.remove(slot)
        filled += 1
        rec = outfit_text(o, slot, left_out(o, have))
        held.add(_body(rec))
        target[slot] = rec
        states[i], where[i] = 'add', slot
    for i in [i for i in adds if i in places]:                      
        slot = places[i]
        replace = not _vacant(slot, recs[slot])                     
        if _bodies(BY_ID[i]) & held:
            states[i] = 'has'
        elif slot in free and (replace or filled < LIMIT):
            put(i, slot)
        else:
            states[i] = 'slot_in_use'
    for i in [i for i in adds if i not in places]:                  
        avail = [s for s in free if s not in chosen]
        if _bodies(BY_ID[i]) & held:
            states[i] = 'has'
        elif avail and filled < LIMIT:
            put(i, avail[0])
        else:
            states[i] = 'slot_in_use'
    return target, states, where


 
def read(b):
     
    s = fl.Save(b)
    detail = None
    try:
        t = s.text(SEC)
        spans = _layout(t)
        problem = None
    except (fl.FeatureError, money.SaveError) as e:
        t, spans, problem = None, None, 'outfits_layout'
        detail = getattr(e, 'detail', 'the PlayerAppearance section (9653b39d) is missing from this save')
    try:
        _, invs = guns._inventories(s.text(money.SEC_INV))
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        invs = None
    chars = []
    for who, name, nth in guns.CHARACTERS:
        c = {'key': who, 'name': name, 'problem': problem, 'problemDetail': detail, 'itemsProblem': None, 'items': None, 'itemsFree': None,
             'free': None, 'empty': None, 'inUse': None, 'over': None, 'leftovers': None, 'unknownSlots': None, 'outfitSlots': None,
             'outfits': []}
        have = None
        try:
            if invs is None:
                raise fl.FeatureError('items_layout')
            st = items._State(invs[nth], who)
            have = st.have
            c['items'] = len(st.view['items'])
            c['itemsFree'] = money.item_cap(c['items'], ITEM_MAX, ITEM_HEADROOM) - c['items']
        except fl.FeatureError as e:
            c['itemsProblem'] = str(e)
        recs = _slots(t, spans[who]) if spans else None
        worn = _worn(t).get(who) if recs else None
        if recs:
            empty = {slot for slot, rec in recs.items() if _vacant(slot, rec)}           
            leftover = {slot for slot, rec in recs.items() if _leftover(slot, rec)}
            c['inUse'], c['empty'] = len(OUTFIT_SLOTS) - len(empty), len(empty - {HIDDEN})      
            c['leftovers'] = len(leftover)
            c['free'] = max(0, min(c['empty'], LIMIT - c['inUse']))      
            c['over'] = c['inUse'] > LIMIT
            odd = unknown_slots(recs)                                 
            c['unknownSlots'] = [{'slot': '%08x' % slot, 'number': OUTFIT_ORDER.index(slot) + 1, 'pieces': n}
                                 for slot, n in odd.items()]
        for n, oid in enumerate(ORDER[who], 1):
            o = BY_ID[oid]
            garments, gone = [], left_out(o, have)
            for g, st_ in o['kits']:
                if g in gone:                                
                    continue
                cat = _catalog(g, who) is not None
                garments.append({'id': g, 'state': st_, 'catalog': cat, 'owned': None if have is None else int(g, 16) in have,
                                 'n': D.NAMES.get(g)})
            at = _at(recs, o) if recs else None
            c['outfits'].append({'id': oid, 'name': o['name'], 'variant': o.get('variant'), 'number': n, 'label': o['label'], 'flag': o['flag'],
                                 'slot': o['slot'], 'src': o['src'], 'tested': o['src'] == 'leonida' or bool(o.get('tested')),
                                 'notes': list(o.get('notes', ())), 'gameOutfit': o.get('gameOutfit'),
                                 **({'story': True, 'title': o['title'], 'group': o['group'], 'mission': o['mission'],
                                     'chapter': o['chapter'], 'grade': o['grade'], 'look': o['look'], 'descIds': o['descIds'],
                                     'descWords': o['descWords'], 'storyNumber': o['number']} if o.get('story') else
                                    {'group': o['group'], 'chapter': o.get('chapter')} if o.get('group') else {}),
                                 'state': _state(recs, o) if recs else None, 'at': None if at is None else '%08x' % at,
                                 'trunkPieces': trunk_pieces(o['kits']), 'leftOut': gone, 'garments': garments})
        if recs:                                             
            has_by_slot = {}
            for o in c['outfits']:
                if o['at'] is not None:
                    has_by_slot.setdefault(o['at'], o['id'])
            c['outfitSlots'] = []
            for n, slot in enumerate(OUTFIT_ORDER, 1):
                label, flag, kits = _what(recs[slot])
                c['outfitSlots'].append({'slot': '%08x' % slot, 'number': n, 'empty': slot in empty, 'has': has_by_slot.get('%08x' % slot),
                                         'listed': slot != HIDDEN, 'leftover': slot in leftover, 'worn': slot == worn,
                                         'unknown': slot in odd, 'pieces': len(kits),
                                         'label': None if label is None else '%08x' % label,
                                         'labelName': label_name(label) if label else None, 'flag': flag,
                                         'trunkPieces': trunk_pieces(kits), 'kits': [{'id': g, 'state': st} for g, st in kits]})
        chars.append(c)
    return {'feature': FEATURE, 'characters': chars, 'types': D.TYPES, 'slots': len(OUTFIT_SLOTS), 'limit': LIMIT, 'itemLimit': ITEM_LIMIT,
            'itemMax': ITEM_MAX, 'itemSeen': money.ITEM_SEEN, 'itemHeadroom': ITEM_HEADROOM, 'risk': 'experimental'}


 
def _slot_key(sk):
     
    if not isinstance(sk, str):
        raise fl.FeatureError('bad_request')
    try:
        si = int(sk, 16)
    except ValueError as e:
        raise fl.FeatureError('bad_request') from e
    if si not in OUTFIT_SLOTS:
        raise fl.FeatureError('not_offered')
    return si


def _choice(choice):
     
    if not isinstance(choice, dict) or set(choice) - set(ORDER):
        raise fl.FeatureError('bad_request')
    adds, clears, places = {}, {}, {}
    for who, _ in sorted(ENTRIES, key=lambda x: NTH[x[0]]):        
        spec = choice.get(who)
        if spec is None:
            continue
        if isinstance(spec, dict):
            if set(spec) - {'add', 'clear', 'place'}:
                raise fl.FeatureError('bad_request')
            add, clear, place = spec.get('add'), spec.get('clear'), spec.get('place')
        else:
            add, clear, place = spec, None, None
        ids = []
        if add == 'all':
            ids = [i for i in ORDER[who] if not BY_ID[i].get('story')]      
        elif add is not None:
            if not isinstance(add, list) or not all(isinstance(x, str) for x in add):
                raise fl.FeatureError('bad_request')
            for x in add:
                if x in RETIRED and RETIRED[x][0] == who:
                    continue                                     
                if BY_ID.get(x, {}).get('who') != who:
                    o = BY_ID.get(x)
                    raise fl.FeatureError('not_offered', "Saved outfit %s can't be given to %s" % (
                        "'%s' (%s)" % (o['name'] or 'Outfit', x) if o else x, NAME[who]))
            ids = [i for i in ORDER[who] if i in set(add)]
        if ids:
            adds[who] = ids
        if clear is not None:
            if not isinstance(clear, list):
                raise fl.FeatureError('bad_request')
            slots = [_slot_key(sk) for sk in clear]
            if slots:
                clears[who] = sorted(set(slots), key=OUTFIT_ORDER.index)
        if place is not None:
            if not isinstance(place, dict) or not all(isinstance(i, str) for i in place):
                raise fl.FeatureError('bad_request')
            pl = {i: _slot_key(sk) for i, sk in place.items() if i not in RETIRED}
            hid = [i for i, sk in pl.items() if sk == HIDDEN]
            if hid:
                o = BY_ID.get(hid[0])
                raise fl.FeatureError('not_offered', "Saved outfit %s can't go in outfit slot 0x%08x, which the game's wardrobe doesn't list" % (
                    "'%s' (%s)" % (o['name'] or 'Outfit', hid[0]) if o else hid[0], HIDDEN))
            if set(pl) - set(ids) or len(set(pl.values())) != len(pl):     
                raise fl.FeatureError('bad_request')
            if pl:
                places[who] = pl
    return adds, clears, places


def retired_picks(choice):
     
    out = {}
    if not isinstance(choice, dict):
        return out
    for who, spec in choice.items():
        add = spec.get('add') if isinstance(spec, dict) else spec
        if isinstance(add, list):
            names = [RETIRED[x][1] for x in add if isinstance(x, str) and RETIRED.get(x, ('',))[0] == who]
            if names:
                out[who] = names
    return out


def classify(b, choice):
     
    adds, _clears, _places = _choice(choice)
    entries = [(who, i) for who in sorted(adds, key=lambda w: NTH[w]) for i in adds[who]]
    if not entries:
        return entries, []
    t = fl.Save(b).text(SEC)
    spans = _layout(t)
    states = {who: _plan(_slots(t, spans[who]), adds[who], (), {})[1] for who in adds}
    return entries, [states[who][i] for who, i in entries]


def _verify(t, t2, writes):
     
    spans = _layout(t2)
    old, new = json.loads(t), json.loads(t2)
    entries = old[fl.CODE][fl.key(SEC)][K_PLAYERS]
    for who, h in ENTRIES:
        e = next(x for x in entries if x['$key'] == '0x%08x' % h)
        for slot, rec in writes.get(who, {}).items():
            if slot not in OUTFIT_SLOTS:
                raise fl.FeatureError('verify_failed')
            e[K_OUTFITS][SLOTS.index(slot)] = json.loads(rec)
            if t2[spans[who][slot][0]:spans[who][slot][1]] != rec:
                raise fl.FeatureError('verify_failed')
    if new != old:
        raise fl.FeatureError('verify_failed')


def apply(b, choice):
     
    adds, clears, places = _choice(choice)
    if not adds and not clears:
        return b, []
    t0 = fl.Save(b).text(SEC)
    spans0 = _layout(t0)
    worn, kept = _worn(t0), {}                                      
    for who in list(clears):
        if worn.get(who) in clears[who]:
            kept[who] = worn[who]
            clears[who] = [sl for sl in clears[who] if sl != worn[who]]
     
     
    writes, added = {}, []
    odd_cleared, have = {}, {}                                     
    for who in sorted(set(adds) | set(clears), key=lambda w: NTH[w]):
        recs = _slots(t0, spans0[who])
        odd_cleared[who] = sorted('%08x' % sl for sl in unknown_slots(recs) if sl in clears.get(who, ()))
        have[who] = _have(b, who) if any(i in OWNED_ONLY for i in adds.get(who, ())) else None
        target, _, where = _plan(recs, adds.get(who, []), clears.get(who, ()), places.get(who, {}), have[who])
        for slot, rec in target.items():
            if rec != recs[slot]:
                writes.setdefault(who, {})[slot] = rec
        for i, slot in where.items():
            if target[slot] != recs[slot]:
                added.append((who, BY_ID[i], slot))
    if not writes:
        return b, []
    log_kept = [{'what': 'outfits', 'label': 'Outfit slot %08x kept: it is the outfit %s is wearing' % (sl, NAME[who]), 'from': '',
                 'to': 'kept', 'character': who, 'kept': '%08x' % sl} for who, sl in sorted(kept.items(), key=lambda x: NTH[x[0]])]
    added.sort(key=lambda x: (NTH[x[0]], ORDER[x[0]].index(x[1]['id'])))
     
    plan, need, lacking = {}, {}, {}
    for who, o, _ in added:
        plan.setdefault(who, []).append(o)
    for who, os_ in plan.items():
        gs = []
        for o in os_:
            gs += [g for g, _ in o['kits'] if _catalog(g, who) and g not in gs]
        if gs:
            need[who] = gs
    log, b1 = [], b
    if need:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
        for who, gs in need.items():
            st = items._State(invs[NTH[who]], who)                 
            miss = [g for g in gs if int(g, 16) not in st.have]
            if miss:
                lacking[who] = miss
        if lacking:
            b1, ilog = items.apply(b, {'add': [{'owner': who, 'item': g} for who in sorted(lacking, key=lambda w: NTH[w])
                                               for g in lacking[who]]})
            for x in ilog:
                if x.get('what') == 'items' and x.get('character'):      
                    x['label'] = 'Items added for saved outfits (%s)' % NAME[x['character']]
            log += ilog
     
    s = fl.Save(b1)
    t = s.text(SEC)
    if t != t0:
        raise fl.FeatureError('verify_failed')
    spans = _layout(t)
    t2 = t
    for a, z, new in sorted(((spans[who][slot] + (rec,)) for who, w in writes.items() for slot, rec in w.items()),
                            key=lambda x: -x[0]):
        t2 = t2[:a] + new + t2[z:]
    _verify(t, t2, writes)
    s.set_text(SEC, t2)
    out = s.build()
    first = True
    for who in sorted(set(writes) | set(plan), key=lambda w: NTH[w]):
        cleared = sorted('%08x' % slot for slot, rec in writes.get(who, {}).items() if rec == empty_text(slot))
        if cleared:
            log.append({'what': 'outfits', 'label': 'Saved outfit slots cleared (%s)' % NAME[who], 'from': '',
                        'to': len(cleared), 'character': who, 'cleared': cleared,
                        **({'unknownCleared': odd_cleared[who]} if odd_cleared.get(who) else {}),
                        **({'bytes': len(t2) - len(t)} if first else {})})
            first = False
        os_ = [(o, slot) for w, o, slot in added if w == who]
        if os_:
            gone = {o['id']: left_out(o, have.get(who)) for o, _ in os_ if left_out(o, have.get(who))}
            notitems = sum(1 for o, _ in os_ for g, _ in o['kits'] if not _catalog(g, who) and g not in gone.get(o['id'], ()))
            log.append({'what': 'outfits', 'label': 'Saved outfits added (%s)' % NAME[who], 'from': '', 'to': len(os_),
                        'character': who, 'outfits': [o['id'] for o, _ in os_], 'names': [o['name'] for o, _ in os_],
                        'slots': ['%08x' % slot for _, slot in os_],
                        'garments': sum(len(o['kits']) - len(gone.get(o['id'], ())) for o, _ in os_),
                        'itemsAdded': len(lacking.get(who, [])), 'notItems': notitems,
                        **({'leftOut': gone} if gone else {}),
                        **({'bytes': len(t2) - len(t)} if first else {})})
            first = False
    return out, log + log_kept
