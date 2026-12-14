# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import copy
import re
from collections import defaultdict

import featurelib as fl
import guns
import items
import money
import weaponawards
import weaponunlocks

FEATURE = 'gungear'
SEC = money.SEC_INV
M32 = fl.M32
NTH, NAME, CHARACTERS = guns.NTH, guns.NAME, guns.CHARACTERS
F = money.K_FLAG
CAMO_SLOT = 0x06ff21b4
 
GAME_MAX_KITS, GAME_MAX_PARTS, GAME_MAX_PER_SLOT = items.GAME_MAX_KITS, items.GAME_MAX_PARTS, items.GAME_MAX_PER_SLOT    


def _name(h):
     
    n = items._gun_name(h)
    return _INTERNAL.get(h, n) if n == '0x%08X' % h else n


def _internal():
    import itemnames
    return {money.joaat(n): n for n in itemnames.ITEM_NAMES}


_INTERNAL = _internal()


def _gun_rows(st, w):
     
    return sorted((r for r in st.view['rows'] if r['list'] == 3 and r['item'] == w), key=lambda r: r['pos'])


def _gun_key(w, i):
     
    return fl.hexid(w) + ('#%d' % (i + 1) if i else '')


def _parse_gun(x):
     
    if not isinstance(x, str) or not re.fullmatch(r'(?:0x)?[0-9a-fA-F]{8}(?:#[1-9][0-9]?)?', x):
        raise fl.FeatureError('bad_request')
    h, _, n = x.partition('#')
    return items._hex(h), (int(n) - 1 if n else 0)


def _kind(h):
    e = items.ITEMS.get(h) or {}
    return e.get('k') if e.get('k') in items.PART_KINDS else 'part'


def _award_kits(inv):
     
    aw = guns._award_ids(inv, missing_ok=True)
    have = set(aw[0]) if aw else set()
    return {k for k, (award, _, _) in weaponawards.AWARDS.items() if award in have}


class _Gun:
     

    def __init__(self, st, w, awards, row):
        self.st, self.w = st, w
        self.row = row
        self.kits = sorted((k for k in st.kids[self.row['guid']] if k['list'] == 1), key=lambda r: r['pos'])
        rec = items.GUNS.get(w) or {}
        self.std_item = int(rec['kit'], 16) if rec.get('kit') else None
        self.factory = {int(p, 16): int(s, 16) for p, s in rec.get('p', [])}
        self.std = next((k for k in self.kits if k['item'] == self.std_item), None)
        self.award = {k['guid'] for k in self.kits if k['item'] in awards and k is not self.std}
        self._factory = None

    def kids(self, guid):
        return sorted(self.st.kids[guid], key=lambda r: (r['list'], r['pos']))

    def tree(self, r):
         
        out, todo = [], [r]
        while todo:
            x = todo.pop()
            out.append(x)
            todo += self.st.kids[x['guid']]
        return out

    def factory_rows(self):
         
        if self._factory is None:
            seen, self._factory = set(), set()
            for c in self.kids(self.std['guid']) if self.std else ():
                if c['item'] in self.factory and c['item'] not in seen:
                    seen.add(c['item'])
                    self._factory.add(c['guid'])
        return self._factory

    def why_not_kit(self, k):
        if k is self.std:
            return 'standard_kit'
        if k['guid'] in self.award:
            return 'award'
        if len(self.kits) == 1:
            return 'last_kit'
        if self.st.eq.get(k['guid']) is True and self.std is None:
            return 'no_standard_kit'
        return None

    def why_not_part(self, k, c):
        if k is not self.std:
            return 'with_kit'
        if c['guid'] in self.factory_rows():
            return 'factory'
        return None


def _plan(gun, removes, reset, uses=()):
     
    st = gun.st
    eq = dict((r['guid'], st.eq.get(r['guid'])) for k in gun.kits for r in gun.tree(k))
    drop, touched = {}, set()                             
    in_use_gone = False

    def take(r):
        nonlocal in_use_gone
        for x in gun.tree(r):
            drop[x['guid']] = x
        if r['parent_guid'] == gun.row['guid'] and eq.get(r['guid']) is True:
            in_use_gone = True
        touched.add(r['parent_guid'])
    label = items._what(gun.w)
    if reset:
        if gun.std is None:
            raise fl.FeatureError('not_offered', "%s: no standard kit to reset to" % label)
        for k in gun.kits:
            if k is not gun.std and k['guid'] not in gun.award:
                take(k)
        keep = gun.factory_rows()
        for c in gun.kids(gun.std['guid']):
            if c['guid'] not in keep:
                take(c)
        touched.add(gun.std['guid'])
    for kit, item in removes:
        if kit is None:
            rows = [k for k in gun.kits if k['item'] == item]
            if not rows:
                continue                                  
            for k in rows:
                why = gun.why_not_kit(k)
                if why and not (reset and k['guid'] in drop):
                    raise fl.FeatureError('not_offered', "%s on %s can't be removed (%s)" % (items._what(item), label, why))
                take(k)
            if len(drop) and all(k['guid'] in drop for k in gun.kits):
                raise fl.FeatureError('not_offered', "%s would be left with no kit" % label)
        else:
            ks = [k for k in gun.kits if k['item'] == kit]
            for k in ks:
                for c in gun.kids(k['guid']):
                    if c['item'] != item or c['guid'] in drop:
                        continue
                    why = gun.why_not_part(k, c)
                    if why:
                        raise fl.FeatureError('not_offered', "%s on %s can't be removed (%s)" % (items._what(item), label, why))
                    take(c)
    flags = {}
    kept_kits = [k for k in gun.kits if k['guid'] not in drop]
    if reset or in_use_gone:                              
        if gun.std is not None:
            for k in kept_kits:
                flags[k['guid']] = k is gun.std
    if reset:
        for g in gun.factory_rows():
            flags[g] = True
     
     
    for kit, item in uses:
        if kit is None:
            rows = [k for k in kept_kits if k['item'] == item]
            if not rows and any(k['item'] == item for k in gun.kits):
                raise fl.FeatureError('not_offered', "%s on %s is taken out in this edit, so it can't be put in use" % (items._what(item), label))
            for k in kept_kits if rows else ():
                flags[k['guid']] = k is rows[0]
            continue
        for k in (k for k in kept_kits if k['item'] == kit):
            kids = [c for c in gun.kids(k['guid']) if c['guid'] not in drop]
            cand = [c for c in kids if c['item'] == item]
            if not cand:
                if any(c['item'] == item for c in gun.kids(k['guid'])):
                    raise fl.FeatureError('not_offered', "%s on %s is taken out in this edit, so it can't be fitted" % (items._what(item), label))
                continue
            for c in kids:
                if c['slot'] == cand[0]['slot']:
                    flags[c['guid']] = c is cand[0]
            touched.add(k['guid'])
     
     
    for kg in touched:
        if kg in drop or kg == gun.row['guid']:
            continue
        per = defaultdict(list)
        for c in gun.kids(kg):
            if c['guid'] not in drop:
                per[c['slot']].append(c)
        for slot, rows in per.items():
            on = [c for c in rows if flags.get(c['guid'], eq.get(c['guid'])) is True]
            if len(on) == 1:
                continue
            pick = on[0] if on else next((c for c in rows if c['item'] in gun.factory and gun.factory[c['item']] == slot), rows[0])
            for c in rows:
                flags[c['guid']] = c is pick
    flags = {g: v for g, v in flags.items() if g not in drop and eq.get(g) is not v}
    return drop, flags


def _odd(gun):
     
    st, out = gun.st, set()
    if len(gun.kits) > items.kit_max(gun.w):                      
        out.add('many_kits')
    if sum(1 for k in gun.kits if st.eq.get(k['guid']) is True) > 1:
        out.add('two_kits_in_use')
    for k in gun.kits:
        kids = gun.kids(k['guid'])
        if len(kids) > GAME_MAX_PARTS:
            out.add('many_parts')
        per = defaultdict(list)
        for c in kids:
            per[c['slot']].append(st.eq.get(c['guid']) is True)
        for slot, fl_ in per.items():
            n = sum(fl_)
            if n == 0:
                out.add('nothing_fitted')
            elif n > 1:
                out.add('two_fitted')
            if slot == CAMO_SLOT and len(fl_) > 1:
                out.add('many_camos')
            elif len(fl_) > GAME_MAX_PER_SLOT:
                out.add('many_in_slot')
    return sorted(out)


def _states(b):
     
    t = fl.Save(b).text(SEC)
    top, invs = guns._inventories(t)
    out = {}
    for who, _, nth in CHARACTERS:
        try:
            st = items._State(invs[nth], who)
            out[who] = (invs[nth], st, _award_kits(invs[nth]))
        except (fl.FeatureError, money.SaveError, KeyError, TypeError, IndexError, ValueError) as e:
            out[who] = str(e) if isinstance(e, fl.FeatureError) else 'items_layout'
    return t, top, invs, out


def read(b):
     
    try:
        _, _, _, states = _states(b)
    except (fl.FeatureError, money.SaveError, KeyError, TypeError, IndexError, ValueError):
        return {w: {'problem': 'items_layout'} for w, _, _ in CHARACTERS}
    out = {}
    for who, _, _ in CHARACTERS:
        s = states[who]
        if isinstance(s, str):
            out[who] = {'problem': s}
            continue
        inv, st, awards = s
        gl = {}
        for w, i, row in ((w, i, row) for w in sorted(st.guns) for i, row in enumerate(_gun_rows(st, w))):
            gun = _Gun(st, w, awards, row)
            if not gun.kits:
                continue
            factory = gun.factory_rows()
            kits = []
            for k in gun.kits:
                parts = []
                for c in gun.kids(k['guid']):
                    parts.append({'item': fl.hexid(c['item']), 'name': _name(c['item']), 'slot': fl.hexid(c['slot']),
                                  'kind': 'camo' if c['slot'] == CAMO_SLOT else _kind(c['item']),
                                  'equipped': st.eq.get(c['guid']) is True,
                                  'factory': c['guid'] in factory, 'remove': gun.why_not_part(k, c)})
                kits.append({'item': fl.hexid(k['item']), 'name': _name(k['item']), 'equipped': st.eq.get(k['guid']) is True,
                             'standard': k is gun.std, 'award': k['guid'] in gun.award, 'remove': gun.why_not_kit(k),
                             'parts': parts})
            if gun.std is None:
                reset = {'ok': False, 'why': 'no_standard_kit', 'rows': 0, 'flags': 0}
            else:
                drop, flags = _plan(gun, [], True)
                reset = {'ok': bool(drop or flags), 'why': None if drop or flags else 'done', 'rows': len(drop), 'flags': len(flags)}
            gl[_gun_key(w, i)] = {'weapon': fl.hexid(w), 'row': i, 'standard': fl.hexid(gun.std_item) if gun.std_item else None, 'kits': kits, 'reset': reset,
                               'odd': _odd(gun)}
        out[who] = {'guns': gl}
    return out


def _choice(choice):
     
    if not isinstance(choice, dict) or set(choice) - {'remove', 'reset', 'use'}:
        raise fl.FeatureError('bad_request')
    if not all(isinstance(choice.get(k) or [], list) for k in ('remove', 'reset', 'use')):
        raise fl.FeatureError('bad_request')
    out = defaultdict(lambda: defaultdict(lambda: {'reset': False, 'remove': [], 'use': []}))
    for e in choice.get('reset') or []:
        if not isinstance(e, dict) or set(e) != {'owner', 'gun'} or e['owner'] not in NTH:
            raise fl.FeatureError('bad_request')
        out[e['owner']][_parse_gun(e['gun'])]['reset'] = True
    for key in ('remove', 'use'):
        for e in choice.get(key) or []:
            if not isinstance(e, dict) or not {'owner', 'gun', 'item'} <= set(e) or set(e) - {'owner', 'gun', 'item', 'kit'} \
                    or e['owner'] not in NTH:
                raise fl.FeatureError('bad_request')
            kit = items._hex(e['kit']) if e.get('kit') is not None else None
            pick = (kit, items._hex(e['item']))
            g = out[e['owner']][_parse_gun(e['gun'])]
            if pick not in g[key]:
                g[key].append(pick)
    return out


def _flag_edit(t, nth, flags_by_pos, old_flags):
     
    for pos, v in sorted(flags_by_pos.items()):
        t = money._set(t, guns._flag_span(t, nth), pos, 'true' if old_flags[pos] else 'false', 'true' if v else 'false')
    return t


def apply(b, choice):
     
    want = _choice(choice)
    if not want:
        return b, []
    s = fl.Save(b)
    t, top, invs, states = _states(b)
    plans = {}
    for who, per_gun in want.items():
        st_ = states[who]
        if isinstance(st_, str):
            raise fl.FeatureError(st_)
        inv, st, awards = st_
        drop, flags, done, kits = {}, {}, {'reset': 0, 'removed': 0, 'used': 0, 'guns': []}, set()
        for (w, i), g in per_gun.items():
            rows = _gun_rows(st, w)
            if i >= len(rows):
                raise fl.FeatureError('gun_not_owned', '%s (%s)' % (items._what(w), NAME[who]))
            gun = _Gun(st, w, awards, rows[i])
            d, f = _plan(gun, g['remove'], g['reset'], g['use'])
            kits |= {k['guid'] for k in gun.kits}
            if d or f:
                drop.update(d)
                flags.update(f)
                if w not in done['guns']:
                    done['guns'].append(w)
                done['reset'] += 1 if g['reset'] else 0
                done['removed'] += len(d)
                done['used'] += len(g['use'])
        if drop or flags:
            if any(r['list'] != 1 for r in drop.values()):
                raise fl.FeatureError('items_layout')
            plans[who] = (inv, st, drop, flags, done, kits)
    if not plans:
        return b, []
    t2 = t
    expected = {}
    for who in sorted(plans, key=lambda w: -NTH[w]):              
        inv, st, drop, flags, _, kits = plans[who]
        nth = NTH[who]
        old_flags = items._column(inv[money.K_MAIN][F])
        by_pos = {st.view['by_guid'][g]['pos']: v for g, v in flags.items()}
        if any(st.view['by_guid'][g]['list'] != 1 for g in flags):
            raise fl.FeatureError('items_layout')
        t2 = _flag_edit(t2, nth, by_pos, old_flags)
        flagged = copy.deepcopy(inv)                              
        nf = list(old_flags)
        for pos, v in by_pos.items():
            nf[pos] = v
        if isinstance(flagged[money.K_MAIN][F], list):
            flagged[money.K_MAIN][F] = nf
        else:
            flagged[money.K_MAIN][F]['$data'] = nf
        pos = {r['pos'] for r in drop.values()}
        dropped = set(drop)
        parents = st.view['parents']
        still = {r['parent'] for r in st.view['rows'] if r['guid'] not in dropped}
        if any(r['parent_guid'] in dropped for r in st.view['rows'] if r['guid'] not in dropped):
            raise fl.FeatureError('verify_failed')                 
        parent_drop = {i for i in range(len(parents)) if i not in still}
        if any(parents[i] not in dropped and parents[i] not in kits for i in parent_drop):
            raise fl.FeatureError('items_layout')                 
        drop_map = {1: pos} if pos else {}
        if drop_map:
            t2 = items._drop_edit(t2, nth, flagged, drop_map, parent_drop)
        expected[who] = (flagged, drop_map, parent_drop)
    top2, invs2 = guns._inventories(t2)
    if len(invs2) != len(invs) or {k: v for k, v in top2.items() if k != guns.K_INVS} != {k: v for k, v in top.items() if k != guns.K_INVS}:
        raise fl.FeatureError('verify_failed')
    log = []
    for i, (a, z) in enumerate(zip(invs, invs2)):
        who = next((w for w, n in NTH.items() if n == i), None)
        if who not in plans:
            if a != z:
                raise fl.FeatureError('verify_failed')
            continue
        flagged, drop_map, parent_drop = expected[who]
        items._drop_verify(flagged, z, who, drop_map, parent_drop)
        inv, st, drop, flags, done, _ = plans[who]
        n_old = len(items._column(a[money.K_ITEMS]))
        names = sorted({items._gun_name(w) for w in done['guns']}, key=str.lower)
        if done['reset']:
            log.append({'what': 'items', 'label': 'Guns reset to the standard kit (%s)' % NAME[who], 'from': '',
                        'to': done['reset'], 'character': who, 'step': 'gun_reset', 'names': names})
        if done['used']:
            log.append({'what': 'items', 'label': 'Gun items put back in use (%s)' % NAME[who], 'from': '',
                        'to': done['used'], 'character': who, 'step': 'gun_use', 'names': names})
        if drop:
            log.append({'what': 'items', 'label': 'Gun items removed (%s)' % NAME[who], 'from': '', 'to': len(drop),
                        'character': who, 'step': 'gun_items', 'removed': len(drop), 'refitted': len(flags),
                        'guns': [fl.hexid(w) for w in sorted(done['guns'])], 'names': names,
                        'rows': len(drop), 'items': [n_old, n_old - len(drop)]})
    s.set_text(SEC, t2)
    out = s.build()
     
     
     
    out, ulog = weaponunlocks.after_removal(out)
    log += ulog
    log[0]['bytes'] = len(out) - len(b)
    return out, log
