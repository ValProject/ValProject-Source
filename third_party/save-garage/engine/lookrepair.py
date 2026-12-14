# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
import re

import equip
import featurelib as fl
import garmentdata
import items
import money
import outfitdata as D
import player as P
import storyhair as H

FEATURE = 'lookrepair'
PIERCING = re.compile(r'^garment_s01_piercing')
 
 
 
HEADS = frozenset({0x9b098d4e})
 
 
 
 
STORY_PIERCINGS = {'lucia': frozenset({0x4f4a1246, 0x1d5192cc, 0xff72b62f, 0x5d171207}), 'jason': frozenset()}


def is_piercing(h):
     
    e = items.ITEMS.get(h)
    if e and e['k'] == 'piercing':
        return True
    n = (e or {}).get('n') or (garmentdata.FOUND.get('%08x' % h) or [''])[0]
    return bool(PIERCING.match(n or ''))


def _entry(t, who):
    s, _ = fl.walk(t, fl.CODE, fl.key(H.LOOKS), H.K_OUTFITS)
    mine = []
    for a, _ in fl.elements(t, s):
        if t[a] != ord('{'):
            continue
        m = {k: (vs, ve) for k, vs, ve in fl.members(t, a)}
        if '$key' in m and t[slice(*m['$key'])] == b'"0x%08x"' % P.OUTFIT_KEY[who]:
            mine.append(m)
    if len(mine) != 1:
        raise H._layout('entry_missing' if not mine else 'entry_twice')
    return mine[0]


def _face_only(t, ra, slot):
     
    if slot is None or slot in H.OUTFIT_SLOTS or t[ra] != ord('{'):
        return None
    rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)}
    if H.K_KITS not in rm or t[rm[H.K_KITS][0]] != ord('['):
        return None
    return slot, None, None, None


def _saved_outfit(t, ra):
     
    if t[ra] != ord('{'):
        return None
    rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)}
    key = re.fullmatch(rb'"0x([0-9a-f]{8})"', t[slice(*rm.get('$key', (0, 0)))])
    if not key or int(key.group(1), 16) not in H.OUTFIT_SLOTS or H.K_KITS not in rm or t[rm[H.K_KITS][0]] != ord('['):
        return None
    return int(key.group(1), 16), None, None, None


def story_piercings(who):
     
    return STORY_PIERCINGS.get(who, frozenset()) | {int(k, 16) for o in D.OUTFITS if o['who'] == who and not o.get('story') for k, _ in o['kits']
                                                     if is_piercing(int(k, 16))}


def plan(t, inv_txt, who='lucia'):
     
    m = _entry(t, who)
    if H.K_SAVED not in m or t[m[H.K_SAVED][0]] != ord('['):
        raise H._layout('records_layout')
    act = re.fullmatch(rb'\{"\$data":"0x([0-9a-f]{8})"\}', t[slice(*m[P.K_ACTIVE])]) if P.K_ACTIVE in m else None
    act = int(act.group(1), 16) if act else None
    try:
        rows = equip._wardrobes(inv_txt).get(who, (None, []))[1]
    except fl.FeatureError as e:
        raise fl.FeatureError('items_layout') from e
    worn, owned, story = {i for i, _, f in rows if f}, {i for i, _, _ in rows}, story_piercings(who)
    recs, active, act_where = [], set(), None
    for ra, _ in fl.elements(t, m[H.K_SAVED][0]):
        try:
            r, hair_ok = H._record(t, ra), True
        except fl.FeatureError as e:
            r, hair_ok = _face_only(t, ra, getattr(e, 'slot', None)), False    
        if r is None and hair_ok:
            r, hair_ok = _saved_outfit(t, ra), None                           
        if r is None:
            continue
        rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)}
        kits = [(t[ka:kz], H.KIT.fullmatch(t[ka:kz])) for ka, kz in fl.elements(t, rm[H.K_KITS][0])]
        names = {int(k.group(1), 16) for _, k in kits if k}
        if (hair_ok and (r[1] or r[2] or r[3])) or names & HEADS:      
            where = 'look'
        elif hair_ok is not False:                                    
            where = 'outfit'                                          
        else:
            where = None                                              
        if r[0] == act:
            active, act_where = set(names), where
        if where:
            recs.append((r[0], rm[H.K_KITS], kits, hair_ok, where))

    def stray(h):                                                     
        return is_piercing(h) and h not in owned and h not in worn and h not in story
    if act_where == 'outfit':                                         
        active = {h for h in active if not stray(h)}
    out = []
    for slot, (va, vz), kits, hair_ok, where in recs:
        keep, changes = [], []
        for text, k in kits:
            h, st = (int(k.group(1), 16), int(k.group(2), 16)) if k else (None, None)
            if k and where == 'outfit' and stray(h):
                changes.append((h, st, 'removed'))
            elif k and where == 'look' and is_piercing(h) and h not in active and h not in worn:
                changes.append((h, st, 'removed'))
            elif k and where == 'look' and hair_ok and h in H.STYLE_IDS and st != H.BASE:
                changes.append((h, st, 'base'))
                keep.append(text[:-len(b'%08x"}}' % 0)] + b'%08x"}}' % H.BASE)
            else:
                keep.append(text)
        if changes and where == 'look' and not hair_ok and any(k is None for _, k in kits):
            continue                                        
        if changes:
            if any(k is None for _, k in kits):             
                raise fl.FeatureError('look_layout', '%08x' % slot)
            out.append((slot, (va, vz), b'[' + b','.join(keep) + b']', changes, where))
    return out, act


def read(b):
     
    s = fl.Save(b)
    try:
        inv = s.text(money.SEC_INV)
    except money.SaveError:
        return {'problem': 'items_layout', 'detail': None, 'lucia': []}        
    try:
        found, act = plan(s.text(H.LOOKS), inv)
    except fl.FeatureError as e:
        return {'problem': str(e), 'detail': getattr(e, 'detail', None), 'lucia': []}
    return {'problem': None, 'detail': None, 'lucia': [{'record': '%08x' % sl, 'kit': '%08x' % h, 'state': '%08x' % st, 'action': a,
                                                        'where': w, 'worn': sl == act}
                                                       for sl, _, _, ch, w in found for h, st, a in ch]}


def _expected(t, found, who):
     
    doc = json.loads(t)
    e = next(x for x in doc[fl.CODE][fl.key(H.LOOKS)][H.K_OUTFITS] if x.get('$key') == '0x%08x' % P.OUTFIT_KEY[who])
    by = {sl: ch for sl, _, _, ch, _ in found}
    for r in e[H.K_SAVED]:
        for h, st, a in by.get(int(r['$key'], 16), []):
            k = next(k for k in r[H.K_KITS] if int(k[P.K_KIT]['$data'], 16) == h and int(k[P.K_KIT_STATE]['$data'], 16) == st)
            if a == 'removed':
                r[H.K_KITS].remove(k)
            else:
                k[P.K_KIT_STATE]['$data'] = '0x%08x' % H.BASE
    return doc


def apply(b, who='lucia'):
     
    s = fl.Save(b)
    t = s.text(H.LOOKS)
    try:
        inv = s.text(money.SEC_INV)
    except money.SaveError as e:
        raise fl.FeatureError('items_layout') from e
    found, _ = plan(t, inv, who)
    if not found:
        return b, []
    t2 = t
    for sl, (x, y), new, _, _ in sorted(found, key=lambda f: -f[1][0]):
        t2 = t2[:x] + new + t2[y:]
    try:
        ok = json.loads(t2) == _expected(t, found, who)
    except ValueError:
        ok = False
    if ok:                                           
        try:                                         
            ok = plan(t2, inv, who)[0] == []
        except fl.FeatureError:
            ok = False
    if not ok:
        raise fl.FeatureError('verify_failed')
    s.set_text(H.LOOKS, t2)
    out = s.build()
    s2, s0 = fl.Save(out), fl.Save(b)
    if len(s0.secs) != len(s2.secs) or any(x != y for i, (x, y) in enumerate(zip(s0.secs, s2.secs)) if i != s0.index(H.LOOKS)):
        raise fl.FeatureError('verify_failed')
    rem = [(sl, h) for sl, _, _, ch, w in found for h, _, a in ch if a == 'removed' and w == 'look']
    rem_o = [(sl, h) for sl, _, _, ch, w in found for h, _, a in ch if a == 'removed' and w == 'outfit']
    base = [(sl, h) for sl, _, _, ch, _ in found for h, _, a in ch if a == 'base']
    log = []
    if rem:
        log.append({'what': FEATURE, 'feature': FEATURE, 'character': who, 'label': 'Piercings taken out of her looks (%s)' % P.NAME[who],
                    'from': len(rem), 'to': 0, 'kits': sorted({'%08x' % h for _, h in rem}), 'records': sorted({'%08x' % sl for sl, _ in rem})})
    if rem_o:                                        
        log.append({'what': FEATURE, 'feature': FEATURE, 'character': who, 'label': 'Piercings taken out of her outfits (%s)' % P.NAME[who],
                    'from': len(rem_o), 'to': 0, 'kits': sorted({'%08x' % h for _, h in rem_o}), 'records': sorted({'%08x' % sl for sl, _ in rem_o})})
    if base:
        log.append({'what': FEATURE, 'feature': FEATURE, 'character': who, 'label': 'Story hairstyle back to its base state (%s)' % P.NAME[who],
                    'from': len(base), 'to': 0, 'records': sorted({'%08x' % sl for sl, _ in base})})
    return out, log


def take_out(b, who, ids):
     
    ids = set(ids) - story_piercings(who)
    if not ids:
        return b, []
    s = fl.Save(b)
    try:
        t = s.text(H.LOOKS)
    except Exception as e:                                        
        raise H._layout('records_layout') from e
    try:
        m = _entry(t, who)
    except fl.FeatureError as e:
        if getattr(e, 'detail', None) == 'entry_missing':
            return b, []
        raise
    if H.K_SAVED not in m or t[m[H.K_SAVED][0]] != ord('['):
        raise H._layout('records_layout')
    hexes = [b'%08x' % h for h in ids]
    found, gone = [], []
    for ra, rz in fl.elements(t, m[H.K_SAVED][0]):
        holds = any(x in t[ra:rz] for x in hexes)
        if not holds:
            continue
        rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)} if t[ra] == ord('{') else {}
        key = re.fullmatch(rb'"0x([0-9a-f]{8})"', t[slice(*rm.get('$key', (0, 0)))])
        if not key or H.K_KITS not in rm or t[rm[H.K_KITS][0]] != ord('['):
            raise fl.FeatureError('look_layout', key.group(1).decode() if key else None)
        slot, keep, drop = int(key.group(1), 16), [], []
        for ka, kz in fl.elements(t, rm[H.K_KITS][0]):
            k = H.KIT.fullmatch(t[ka:kz])
            if k and int(k.group(1), 16) in ids:
                drop.append(int(k.group(1), 16))
            elif not k and any(x in t[ka:kz] for x in hexes):
                raise fl.FeatureError('look_layout', '%08x' % slot)
            else:
                keep.append(t[ka:kz])
        if drop:
            found.append((rm[H.K_KITS], b'[' + b','.join(keep) + b']'))
            gone += [(slot, h) for h in drop]
    if not found:
        return b, []
    t2 = t
    for (x, y), new in sorted(found, key=lambda f: -f[0][0]):
        t2 = t2[:x] + new + t2[y:]
    try:                                                          
        exp, got = json.loads(t), json.loads(t2)
        e = next(x for x in exp[fl.CODE][fl.key(H.LOOKS)][H.K_OUTFITS] if x.get('$key') == '0x%08x' % P.OUTFIT_KEY[who])
        for r in e[H.K_SAVED]:
            if isinstance(r, dict) and isinstance(r.get(H.K_KITS), list):
                r[H.K_KITS] = [k for k in r[H.K_KITS] if not (isinstance(k, dict) and set(k) == {P.K_KIT, P.K_KIT_STATE}
                                                              and int(k[P.K_KIT]['$data'], 16) in ids)]
        ok = exp == got and not take_out_left(t2, who, ids)
    except (ValueError, KeyError, TypeError, StopIteration):
        ok = False
    if not ok:
        raise fl.FeatureError('verify_failed')
    s.set_text(H.LOOKS, t2)
    out = s.build()
    s2, s0 = fl.Save(out), fl.Save(b)
    if len(s0.secs) != len(s2.secs) or any(x != y for i, (x, y) in enumerate(zip(s0.secs, s2.secs)) if i != s0.index(H.LOOKS)):
        raise fl.FeatureError('verify_failed')
    return out, gone


def take_out_left(t, who, ids):
     
    doc = json.loads(t)
    e = next(x for x in doc[fl.CODE][fl.key(H.LOOKS)][H.K_OUTFITS] if x.get('$key') == '0x%08x' % P.OUTFIT_KEY[who])
    return [(r.get('$key'), k[P.K_KIT]['$data']) for r in e[H.K_SAVED] if isinstance(r, dict) and isinstance(r.get(H.K_KITS), list)
            for k in r[H.K_KITS] if isinstance(k, dict) and P.K_KIT in k and int(k[P.K_KIT]['$data'], 16) in ids]
