# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
from collections import defaultdict

import challenges
import featurelib as fl
import guns
import itemcatalog
import money

FEATURE = 'variant_unlock'
OWNED = 15                                                       
K_IDS, K_STATES = challenges.K_UNLOCK_IDS, challenges.K_UNLOCK_STATES      
_KEYS = challenges._UNLOCK_KEYS
 
 
PS5_CONFIRMED = frozenset({0xd6587a06, 0x520e3438})
LABEL = 'Weapon variants made equippable'
GARMENT_LABEL = 'Owned garments shown in the wardrobe'
 
 
VARIANT_KITS = frozenset(int(e['id'], 16) for e in itemcatalog.ITEMS if e['k'] == 'weapon_kit' and not e.get('b'))
 
 
GARMENTS = frozenset(int(e['id'], 16) for e in itemcatalog.ITEMS if e['k'] == 'clothing')
 
GAME_UNHELD = frozenset({0xfa12e791})
STALE_LABEL = 'Weapon variants no longer held, no longer marked owned'


def _lists(s):
     
    found, lists = {}, {}
    try:
        for n, (e, t) in enumerate(zip(s.ents, s.secs)):
            if not any(k in t for k in _KEYS):
                continue
            if any(t.count(k) != 1 for k in _KEYS):
                raise fl.FeatureError('unlock_layout')
            mem = {k: a for k, a, _ in fl.members(t, fl.walk(t, fl.CODE, fl.key(e[0]))[0])}
            _, ids = challenges._typed(t, mem[K_IDS], 'int_array')
            span, states = challenges._typed(t, mem[K_STATES], 'char_array')
            if len(ids) != len(states):
                raise fl.FeatureError('unlock_layout')
            for i, tok in enumerate(ids):
                if not challenges._INT.fullmatch(tok) or not -0x80000000 <= int(tok) <= fl.M32:
                    raise fl.FeatureError('unlock_layout')
                u = int(tok) & fl.M32
                if u in found or not challenges._BYTE.fullmatch(states[i]) or int(states[i]) > 255:
                    raise fl.FeatureError('unlock_layout')
                found[u] = (n, i, int(states[i]))
            lists[n] = (span, states)
    except (fl.FeatureError, KeyError, ValueError, IndexError, TypeError):
        raise fl.FeatureError('unlock_layout')
    return found, lists


def owned(s):
     
    out = defaultdict(list)
    try:
        _, invs = guns._inventories(s.text(money.SEC_INV))
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return {}
    for who, _, nth in guns.CHARACTERS:
        try:
            rows = guns._view(invs[nth], who)['rows']
        except (fl.FeatureError, IndexError, KeyError, TypeError):
            continue
        for k in sorted({r['item'] for r in rows} & (VARIANT_KITS | GARMENTS)):
            out[k].append(who)
    return {k: tuple(v) for k, v in out.items()}


def held(s):
     
    try:
        _, invs = guns._inventories(s.text(money.SEC_INV))
        out = set()
        for inv in invs:
            for L in guns.LISTS:
                if not isinstance(inv, dict) or L not in inv:
                    continue
                col = inv[L][money.K_ITEM]
                vals = col if isinstance(col, list) else col.get('$data', [])
                out |= {int(v) & fl.M32 for v in vals}
        return out
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError, AttributeError):
        return None


def _stale(found, s, have):
     
    cand = [k for k, (_, _, v) in found.items() if k in VARIANT_KITS and k not in GAME_UNHELD and k not in have
            and v & OWNED == OWNED]
    if not cand:
        return {}
    rows = held(s)
    if rows is None:
        return {}
    return {k: found[k][:2] + (found[k][2], found[k][2] & ~OWNED) for k in cand if k not in rows}


def _plan(s):
     
    have = owned(s)
    if not have:                                     
        try:
            found, lists = _lists(s)
        except fl.FeatureError:
            return have, {}, [], {}
        stale = _stale(found, s, have)
        return have, stale, [], lists if stale else {}
    found, lists = _lists(s)
    todo, unlisted = {}, []
    for k in sorted(have):
        if k not in found:
            if k in VARIANT_KITS:                    
                unlisted.append(k)
            continue
        n, pos, old = found[k]
        new = old | OWNED if k in VARIANT_KITS else (OWNED if old == 0 else old)
        if new != old:
            todo[k] = (n, pos, old, new)
    todo.update(_stale(found, s, have))
    return have, todo, unlisted, lists


def _write(b, s, todo, lists):
     
    per = defaultdict(list)
    for k, (n, pos, old, new) in todo.items():
        per[n].append((pos, old, new))
    expect = {}                                      
    for n, edits in per.items():                     
        txt = s.secs[n]
        span, toks = lists[n]
        if span is None:
            raise fl.FeatureError('verify_failed')
        toks = list(toks)
        doc = json.loads(txt)
        data = doc[fl.CODE][fl.key(s.ents[n][0])][K_STATES]['$data']
        for pos, old, new in edits:
            if toks[pos] != b'%d' % old or data[pos] != old:
                raise fl.FeatureError('verify_failed')
            toks[pos], data[pos] = b'%d' % new, new
        s.secs[n] = txt[:span[0]] + b','.join(toks) + txt[span[1]:]
        expect[n] = doc
    out = s.build()
    challenges._verify(b, out, expect)
    found2, _ = _lists(fl.Save(out))
    if any(found2.get(k, (None, None, None))[2] != new for k, (_, _, _, new) in todo.items()):
        raise fl.FeatureError('verify_failed')
    return out


def garments_marked_given(s, ids):
     
    try:
        found, _ = _lists(s)
    except fl.FeatureError:
        return {}
    cand = {k: found[k][2] for k in ids if k in found and found[k][2] & OWNED}
    if not cand:
        return {}
    rows = held(s)
    if rows is None:
        return {}
    return {k: v for k, v in cand.items() if k not in rows}


def lower_garments(b, ids):
     
    s = fl.Save(b)
    marked = garments_marked_given(s, ids)
    if not marked:
        return b, {}
    found, lists = _lists(s)
    todo = {k: found[k][:2] + (v, v & ~OWNED) for k, v in marked.items()}
    out = _write(b, s, todo, lists)
    return out, {k: v[2:] for k, v in todo.items()}


def status(b):
     
    empty = {'count': 0, 'ids': [], 'owned': 0, 'unlisted': 0, 'garments': 0, 'stale': 0, 'staleIds': []}
    try:
        s = fl.Save(b)
        have, todo, unlisted, _ = _plan(s)
    except fl.FeatureError as e:
        return dict(empty, problem=str(e))
    except (money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return dict(empty, problem='unlock_layout')
    variants = [k for k in todo if k in VARIANT_KITS and todo[k][3] > todo[k][2]]
    stale = [k for k in todo if k in VARIANT_KITS and todo[k][3] < todo[k][2]]
    return {'count': len(variants), 'ids': [fl.hexid(k) for k in variants],
            'owned': sum(1 for k in have if k in VARIANT_KITS), 'unlisted': len(unlisted),
            'garments': len(todo) - len(variants) - len(stale), 'stale': len(stale), 'staleIds': [fl.hexid(k) for k in stale],
            'problem': None}


def apply(b, choice=True):
     
    if choice is not True and choice != {'variants': 'owned'}:
        raise fl.FeatureError('bad_request')
    return _apply(b)


def _apply(b, only_unheld=False):
     
    s = fl.Save(b)
    have, todo, unlisted, lists = _plan(s)
    if only_unheld:
        todo = {k: v for k, v in todo.items() if k in VARIANT_KITS and v[3] < v[2]}
    if not todo:
        return b, []
    out = _write(b, s, todo, lists)
    s2 = fl.Save(out)                                
    _, todo2, _, _ = _plan(s2)
    if only_unheld:
        todo2 = {k: v for k, v in todo2.items() if k in VARIANT_KITS and v[3] < v[2]}
    if todo2:
        raise fl.FeatureError('verify_failed')
    log = []
    for label, part in ((LABEL, [k for k in todo if k in VARIANT_KITS and todo[k][3] > todo[k][2]]),
                        (GARMENT_LABEL, [k for k in todo if k not in VARIANT_KITS]),
                        (STALE_LABEL, [k for k in todo if k in VARIANT_KITS and todo[k][3] < todo[k][2]])):
        if part:
            log.append({'what': 'items', 'step': FEATURE if label != STALE_LABEL else 'variant_unheld', 'label': label,
                        'from': '', 'to': len(part), 'ids': [fl.hexid(k) for k in part],
                        'states': {fl.hexid(k): list(todo[k][2:]) for k in part},
                        'owners': {fl.hexid(k): list(have.get(k, ())) for k in part}})
    log[0]['unlisted'] = [fl.hexid(k) for k in unlisted]
    log[0]['bytes'] = len(out) - len(b)
    return out, log


def after_removal(b):
     
    try:
        return _apply(b, only_unheld=True)
    except fl.FeatureError as e:
        if str(e) != 'unlock_layout':
            raise
        return b, []


def after_edit(b):
     
    try:
        return apply(b)
    except fl.FeatureError as e:
        if str(e) != 'unlock_layout':
            raise
        return b, []
