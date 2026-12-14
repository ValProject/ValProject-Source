# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import charlooks as L
import charlooksdata as C
import equip
import featurelib as fl
import garmentdrops
import items
import jsonedit as je
import money
import outfitdata as D
import player as P
import tryonpieces

FEATURE = 'npcdress'
WHO = L.WHO
WORN = L.WORN
MAX_KITS = 60
 
 
LOOK_CLOTHES = frozenset(k for p in L.PRESETS.values() for k, _ in p.get('outfit') or []) | L.CW_OUTFIT | L.PIECE_KITS
BUNDLED = frozenset(g for o in D.OUTFITS for g, _ in o['kits'])
VESTS = frozenset('%08x' % v for v in P.VEST.values())
 
 
LOOK_PIECES = frozenset((L.WORN_KITS - LOOK_CLOTHES) | L.CW_LOOK)


def is_piece(who, kit):
     
    return kit in LOOK_PIECES and kit not in C.OWN[who] and not L.grooming(who, kit)


def is_clothes(who, kit):
     
    if is_piece(who, kit):
        return False
    try:
        e = items.ITEMS.get(int(kit, 16))
    except (TypeError, ValueError):
        return False
    if (e and e.get('k') == 'clothing') or kit in LOOK_CLOTHES or kit in VESTS:
        return True
     
    return kit in BUNDLED and kit not in C.OWN[who] and L.group_of(who, kit) is None


def pieces(who, kits):
     
    return [(k, s) for k, s in kits if is_piece(who, k)]


def _state(t, who):
     
    try:
        st = L.worn_state(t, who)
    except fl.FeatureError:
        return None, None
    if not st['kits'] or st['kits'][1] is None:
        return st, None
    return st, st['kits'][1]


def look_now(t, who):
     
    st, kits = _state(t, who)
    if kits is None:
        return None
    mine = pieces(who, kits)
    on = len(st['ptr']) == 2 and all(v == '%08x' % WORN for _, v in st['ptr'].values())
    if not mine or not on:
        return None
    entries = {}
    if st['cache']:
        for e in st['cache'][1]:
            try:
                k = L._kitid(e)
            except fl.FeatureError:
                continue
            if k in {x for x, _ in mine}:
                entries.setdefault(k, e)
    return {'pieces': mine, 'entries': entries, 'ptr': on}


def read(b):
     
    out = {}
    try:
        t = fl.Save(b).text(L.LOOKS)
    except Exception:
        t = None
    for who in WHO:
        st, kits = _state(t, who) if t is not None else (None, None)
        on = look_now(t, who) if t is not None else None
        out[who] = {'on': bool(on), 'pieces': [k for k, _ in on['pieces']] if on else [],
                    'clothes': [[k, s] for k, s in kits or [] if is_clothes(who, k)] if on else []}
    return out


 
def hold(b):
     
    try:
        t = fl.Save(b).text(L.LOOKS)
    except Exception:
        return {}
    out = {}
    for who in WHO:
        x = look_now(t, who)
        if x:
            out[who] = x
    return out


def rekeep(b, held):
     
    if not held:
        return b, []
    s = fl.Save(b)
    t = t0 = s.text(L.LOOKS)
    log = []
    for who, h in held.items():
        st, kits = _state(t, who)
        if kits is None:
            continue
        have = {k for k, _ in kits}
        lost = [x for x in h['pieces'] if x[0] not in have]
        new = kits + lost
        cuts = []
        if lost:
            cuts.append((st['kits'][0][0], st['kits'][0][1], L._text(new)))
        lost_entries = []
        if st['cache'] and h['entries']:
            try:
                ids = {L._kitid(e) for e in st['cache'][1]}
            except fl.FeatureError:
                ids = None
            if ids is not None:
                lost_entries = [k for k in h['entries'] if k not in ids]
                if lost_entries and len(st['cache'][1]) >= L.CACHE_N:
                    got = L.cache_for(st['cache'][1], [x for x in new if x[0] in L.ALL_CACHE and is_piece(who, x[0])], who)
                    if got != st['cache'][1]:
                        cs = st['cache'][0]
                        cuts.append((cs[0], cs[1], b'[' + b','.join(got) + b']'))
        ptr = [k for k, (_, v) in st['ptr'].items() if v != '%08x' % WORN]
        for k in ptr:
            sp = st['ptr'][k][0]
            cuts.append((sp[0], sp[1], b'{"$data":"0x%08x"}' % WORN))
        if not cuts:
            continue
        for x, y, nb in sorted(cuts, key=lambda c: -c[0]):
            t = t[:x] + nb + t[y:]
        log.append({'what': FEATURE, 'feature': FEATURE, 'step': 'kept', 'character': who, 'experimental': True,
                    'label': 'NPC look kept in the outfit %s has on (%s)' % (P.NAME[who], ', '.join(
                        x for x in ('%d look pieces' % len(lost) if lost else '', '%d drawing entries' % len(lost_entries)
                                    if lost_entries else '', 'outfit pointers' if ptr else '') if x)),
                    'pieces': [k for k, _ in lost], 'entries': lost_entries, 'pointers': len(ptr)})
    if t == t0:
        return b, []
    try:
        json.loads(t)
    except ValueError as e:
        raise fl.FeatureError('verify_failed') from e
    s.set_text(L.LOOKS, t)
    return s.build(), log


 
def _norm(edit):
    if not isinstance(edit, dict) or set(edit) - {'experimental', 'lucia', 'jason'}:
        raise fl.FeatureError('bad_request')
    if edit.get('experimental') is not True:
        raise fl.FeatureError('experimental_off')
    out = {}
    for who in WHO:
        c = edit.get(who)
        if c is None:
            continue
        if not isinstance(c, dict) or set(c) != {'kits'} or not isinstance(c['kits'], list) or len(c['kits']) > MAX_KITS:
            raise fl.FeatureError('bad_request', who)
        kits = []
        for x in c['kits']:
            if not (isinstance(x, list) and len(x) == 2 and all(isinstance(y, str) and L.HEX.match(y) for y in x)):
                raise fl.FeatureError('bad_request', who)
            if x[0] in {k for k, _ in kits}:
                raise fl.FeatureError('bad_request', who)
            kits.append((x[0], x[1]))
        out[who] = kits
    if not out:
        raise fl.FeatureError('bad_request')
    return out


def _slot(kit, rowmap):
    try:
        h = int(kit, 16)
    except ValueError:
        return None
    return equip._kit_slot(h, rowmap)


def plan(t, inv, who, want):
     
    st, kits = _state(t, who)
    if kits is None:
        raise fl.FeatureError('looks_layout', '%08x' % WORN)
    if not look_now(t, who):
        raise fl.FeatureError('no_npc_look', who)
    wds = equip._wardrobes(inv)
    if who not in wds:
        raise fl.FeatureError('equip_layout')
    rows = wds[who][1]
    rowmap = equip._row_slots(rows)
    owned = {i for i, _, _ in rows}
    now = {k: s for k, s in kits}
    recs = equip._records(t, who)
    other = next(w for w in WHO if w != who)
    put, add = [], []
    for k, s in want:
        if k in now and not is_clothes(who, k):
            continue                                           
        h = int(k, 16)
        if h in equip.HIDES.get(who, {}):
            raise fl.FeatureError('hides_outfit', k)
        if not (k in now or L.slot_wearable(who, k)):
            raise fl.FeatureError('not_compatible' if L.slot_wearable(other, k) else 'npc_only', k)
        if h in garmentdrops.DROPPED and k not in now:
            raise fl.FeatureError('garment_dropped', k)
        if k in tryonpieces.NO_SHOW_IDS.get(who, ()) and k not in now:
            raise fl.FeatureError('not_shown', k)
        sh = int(s, 16)
        if not (s == now.get(k) or sh in equip.STATES or any(g == h and x == sh for g, x in recs)):
            raise fl.FeatureError('bad_state', k)
        put.append((k, s))
        if L.slot_wearable(who, k) and h not in owned:
            add.append(k)
    if equip_slot_clash(put, rowmap):
        raise fl.FeatureError('slot_clash')
    first = next((i for i, (k, _) in enumerate(kits) if is_clothes(who, k)), 0)
    stay = kept_pieces(who, kits, put)
    keep = [(i, x) for i, x in enumerate(kits) if not is_clothes(who, x[0]) or x[0] in stay]
    new = [x for i, x in keep if i < first] + put + [x for i, x in keep if i >= first]
    flags = {}
    for k, _ in put:
        if L.slot_wearable(who, k):
            flags[int(k, 16)] = True
    for k, _ in kits:
        if is_clothes(who, k) and k not in {x for x, _ in put} and L.slot_wearable(who, k):
            flags.setdefault(int(k, 16), False)
    return st['kits'][0], kits, new, add, flags


def kept_pieces(who, kits, put):
     
    code = items.WHO_CODE[who]
    taken = set()
    for k, _ in put:
        try:
            e = items.ITEMS.get(int(k, 16))
        except ValueError:
            e = None
        if e and code in e.get('c', ''):
            taken.add(e.get('s'))
    out = set()
    for (w, _), d in L.LOOK_PIECES.items():
        if w == who and not taken & set(d.get('slots', ())):
            out |= {k for k, _ in d['kits']}
    return {k for k, _ in kits if k in out} - {k for k, _ in put}


def equip_slot_clash(put, rowmap):
    import outfiteditor
    return outfiteditor.slot_clash([(int(k, 16), _slot(k, rowmap)) for k, _ in put])


def _flag_rows(inv, who, flags):
     
    nth, rows = equip._wardrobes(inv)[who]
    changed = []
    for h, on in flags.items():
        e = items.ITEMS.get(h)
        if not e:
            continue
        slot = int(e['s'], 16)
        for i, (ih, sl, f) in enumerate(rows):
            new = None
            if ih == h and sl == slot:
                new = on
            elif on and sl == slot and f and ih != h and flags.get(ih) is not True:
                new = False
            if new is not None and f != new:
                inv = je.put(inv, equip._items_path(nth, i), b'true' if new else b'false')
                rows[i] = (ih, sl, new)
                changed.append((i, new))
    return inv, changed


def apply(b, edit):
     
    want = _norm(edit)
    s = fl.Save(b)
    try:
        t, inv = s.text(L.LOOKS), s.text(money.SEC_INV)
    except Exception as e:
        raise fl.FeatureError('looks_layout', 'section') from e
    plans = {who: plan(t, inv, who, kits) for who, kits in want.items()}
    log = []
    add = [{'owner': who, 'item': k} for who, p in plans.items() for k in p[3]]
    if add:                                              
        b, ilog = items.apply(b, {'add': add})
        log += ilog
        s = fl.Save(b)
        t, inv = s.text(L.LOOKS), s.text(money.SEC_INV)
        plans = {who: plan(t, inv, who, kits) for who, kits in want.items()}
    t0, inv0 = t, inv
    done = {}
    for who, (span, old, new, _add, flags) in sorted(plans.items(), key=lambda x: -x[1][0][0]):
        if new != old:
            t = t[:span[0]] + L._text(new) + t[span[1]:]
        inv, rows = _flag_rows(inv, who, flags)
        if new != old or rows:
            done[who] = (old, new, rows)
    if not done:
        return b, log
     
    try:
        exp, got = json.loads(t0), json.loads(t)
        json.loads(inv)
    except ValueError as e:
        raise fl.FeatureError('verify_failed') from e
    for who, (old, new, _rows) in done.items():
        e = next(x for x in exp[fl.CODE][fl.key(L.LOOKS)][L.K_OUTFITS] if x.get('$key') == '0x%08x' % P.OUTFIT_KEY[who])
        r = next(r for r in e[L.K_SAVED] if isinstance(r, dict) and r.get('$key') == '0x%08x' % WORN)
        r[L.K_KITS] = [{L.K_KIT: {'$data': '0x' + k}, L.K_STATE: {'$data': '0x' + st}} for k, st in new]
        if pieces(who, old) != pieces(who, new):
            raise fl.FeatureError('verify_failed')
    if exp != got:
        raise fl.FeatureError('verify_failed')
    s.set_text(L.LOOKS, t)
    s.set_text(money.SEC_INV, inv)
    out = s.build()
    s0, s2 = fl.Save(b), fl.Save(out)
    edited = {s0.index(L.LOOKS), s0.index(money.SEC_INV)}
    if len(s0.secs) != len(s2.secs) or any(x != y for i, (x, y) in enumerate(zip(s0.secs, s2.secs)) if i not in edited):
        raise fl.FeatureError('verify_failed')
    again = fl.Save(out)
    t2, inv2 = again.text(L.LOOKS), again.text(money.SEC_INV)
    for who, kits in want.items():                      
        p = plan(t2, inv2, who, kits)
        if p[3] or p[2] != p[1] or _flag_rows(inv2, who, p[4])[1]:
            raise fl.FeatureError('verify_failed')
    for who, (old, new, rows) in done.items():
        on = [k for k, _ in new if is_clothes(who, k)]
        off = [k for k, _ in old if is_clothes(who, k) and k not in on]
        log.append({'what': FEATURE, 'feature': FEATURE, 'step': 'wear', 'character': who, 'experimental': True,
                    'label': 'Clothes worn now over the NPC look (%s): %d on, %d taken off' % (
                        P.NAME[who], len([k for k in on if k not in {x for x, _ in old}]), len(off)),
                    'from': len(old), 'to': len(new), 'on': on, 'off': off, 'flags': len(rows),
                    'pieces': [k for k, _ in pieces(who, new)]})
    return out, log
