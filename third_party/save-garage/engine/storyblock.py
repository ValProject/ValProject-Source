# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import featurelib as fl
import garmentnames
import guns
import itemcatalog
import items
import money
import tasks
import weaponunlocks
import weapontypes

FEATURE = 'storyBlock'
CHARACTERS = ('lucia', 'jason')

 
GEARUP_GUNS = (
    0x01b42dd9,    
    0x13a8dc79,    
    0x1cdd313e,    
    0x1fef3cbd,    
    0x218cbd7d,    
    0x298d4e30,    
    0x2e40179c,    
    0x2f824957,    
    0x3a7f4de1,    
    0x3db03763,    
    0x5694b416,    
    0x5dd5e66d,    
    0x62315124,    
    0x6ee185ac,    
    0x7115d13a,    
    0x73c0e6bd,    
    0x77080f3e,    
    0x8a47693c,    
    0x9a605b86,    
    0xa4c51aae,    
    0xacbf3e81,    
    0xb371b958,    
    0xc4e9d4ed,    
    0xcf339c0d,    
    0xd1882243,    
    0xd20c3144,    
    0xdd26fa33,    
    0xe685e32f,    
    0xf238661c,    
    0xf2fb85f4,    
    0xf6a49c8c,    
    0xf6f083a9,    
)

 
 
 
MISSIONS = (
    {'id': 'gearup', 'title': 'Gear Up', 'chapter': 1, 'done': (0x5cb7db5c,), 'how': 'sells', 'kind': 'guns',
     'who': ('jason',), 'guns': GEARUP_GUNS},
    {'id': 'thrillbillies', 'title': 'Thrillbillies', 'chapter': 2, 'done': (0x03cdad54,), 'how': 'sells',
     'kind': 'clothing', 'notes': ('Sold at the Mud Club merch stall',)},
    {'id': 'creditcheck', 'title': 'Credit Check', 'chapter': 3, 'done': (0x75c603d9,), 'how': 'gives',
     'kind': 'clothing', 'notes': ('Credit Check (Chapter 3) gives',)},
    {'id': 'hiddencharges', 'title': 'Hidden Charges', 'chapter': 3, 'done': (0x6bf5fc36, 0x373641d7), 'how': 'before',
     'kind': 'clothing', 'notes': ('Given in Chapter 2 or 3, after Slam Dunk and before Hidden Charges',)},
    {'id': 'toomuchbaggage', 'title': 'Too Much Baggage', 'chapter': 4, 'done': (0xc9bb6db9,), 'how': 'before',
     'kind': 'clothing', 'notes': ('Given early in Chapter 4, after Hidden Charges and before Too Much Baggage',)},
    {'id': 'freshevidence', 'title': 'Fresh Evidence', 'chapter': 4, 'done': (0x71431e6f,), 'how': 'gives',
     'kind': 'clothing', 'notes': ('Fresh Evidence gives',)},
    {'id': 'bird', 'title': 'Bird in the Hand', 'chapter': 5, 'done': (0x5f04e6e1,), 'how': 'gives', 'kind': 'clothing',
     'marks': True,                              
     'notes': ('Bird in the Hand (Chapter 5, first mission) gives',
               'Given at the end of Chapter 4 or the start of Chapter 5, just before Bird in the Hand')},
)
BY_ID = {m['id']: m for m in MISSIONS}
ROOM = money.ITEM_RESERVE                        


def _garments(m):
     
    out = {w: [] for w in CHARACTERS}
    for e in itemcatalog.ITEMS:
        if e['k'] != 'clothing' or 'story' not in e['tg'] or not any((e.get('sn') or '').startswith(n) for n in m['notes']):
            continue
        for w in CHARACTERS:
            if items.WHO_CODE[w] in e['c']:
                out[w].append(int(e['id'], 16))
    return out


def mission_items(m):
     
    if m['kind'] == 'guns':
        return {w: list(m['guns']) if w in m['who'] else [] for w in CHARACTERS}
    return _garments(m)


ITEMS = {m['id']: mission_items(m) for m in MISSIONS}


def _done(b):
     
    try:
        return {h for h, _ in tasks.records(fl.Save(b))}
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError, AttributeError):
        return None


def _name(h):
     
    w = weapontypes.WEAPONS.get(h)
    if w and w[2]:
        return w[2]
    e = items.ITEMS.get(h) or {}
    return e.get('t') or e.get('n') or '%08x' % h


def _label(h):
     
    return (garmentnames.parts(h) or [None])[0] or _name(h)


def _holdings(b):
     
    out = {w: None for w in CHARACTERS}
    try:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return out
    for who in CHARACTERS:
        try:
            inv = invs[items.NTH[who]]
            st = items._State(inv, who)
            flags = items._column(inv[items.K_WARDROBE][items.F])
            worn = {r['item'] for r in st.view['rows'] if r['list'] == 4 and r['pos'] < len(flags) and flags[r['pos']] is True}
            locs = items._column(inv[items.K_WEAPONS][guns.LOCATIONS])
            carried = {}
            for r in st.view['rows']:
                if r['list'] == 3:
                    carried[r['item']] = carried.get(r['item'], False) or (r['pos'] < len(locs) and locs[r['pos']] != 0)
            out[who] = (st.have, worn, carried)
        except (fl.FeatureError, IndexError, KeyError, TypeError):
            out[who] = None
    return out


def _marked(b, ms, hold):
     
    ids = {i for m in ms if m.get('marks') for w in CHARACTERS for i in ITEMS[m['id']][w]}
    if not ids or any(hold[w] is None for w in CHARACTERS):
        return {}
    try:
        return weaponunlocks.garments_marked_given(fl.Save(b), ids)
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return {}


def read(b):
     
    done = _done(b)
    out = {'feature': FEATURE, 'known': done is not None, 'missions': [], 'pending': {w: [] for w in CHARACTERS},
           'unreadable': [], 'room': ROOM, 'roomCap': items.ITEM_MAX - ROOM, 'risk': 'experimental'}
    if done is None:
        return out
    hold = _holdings(b)
    out['unreadable'] = [w for w in CHARACTERS if hold[w] is None]
    marked = _marked(b, [m for m in MISSIONS if not any(r in done for r in m['done'])], hold)
    pend = {w: set() for w in CHARACTERS}
    for m in MISSIONS:
        its = ITEMS[m['id']]
        is_done = any(r in done for r in m['done'])
        x = {'id': m['id'], 'title': m['title'], 'chapter': m['chapter'], 'how': m['how'], 'kind': m['kind'], 'done': is_done,
             'items': {w: ['%08x' % h for h in its[w]] for w in CHARACTERS}, 'owned': {w: [] for w in CHARACTERS},
             'marked': {w: [] for w in CHARACTERS}, 'canFix': False}
        if not is_done:
            for w in CHARACTERS:
                pend[w].update(its[w])
                h = hold[w]
                if h is None:
                    continue
                have, worn, carried = h
                for i in its[w]:
                    if m['kind'] == 'guns':
                        if i in carried:
                            x['owned'][w].append({'id': '%08x' % i, 'name': _label(i), 'carried': carried[i]})
                    elif i in have:
                        x['owned'][w].append({'id': '%08x' % i, 'name': _label(i), 'worn': i in worn})
                    elif m.get('marks') and i in marked:
                        x['marked'][w].append({'id': '%08x' % i, 'name': _label(i), 'state': marked[i]})
            x['canFix'] = any(not (o.get('worn') or o.get('carried')) for w in CHARACTERS for o in x['owned'][w]) \
                or any(x['marked'][w] for w in CHARACTERS)
        out['missions'].append(x)
    out['pending'] = {w: sorted('%08x' % h for h in pend[w]) for w in CHARACTERS}
    return out


def pending(b):
     
    r = read(b)
    return {w: {int(h, 16) for h in r['pending'][w]} for w in CHARACTERS}


def _choice(choice):
    if choice is None:
        return []
    if not isinstance(choice, dict) or set(choice) - {'missions'} or not isinstance(choice.get('missions', []), list):
        raise fl.FeatureError('bad_request')
    ids = choice.get('missions') or []
    if not all(isinstance(x, str) for x in ids):
        raise fl.FeatureError('bad_request')
    if any(x not in BY_ID for x in ids):
        raise fl.FeatureError('not_offered')
    return list(dict.fromkeys(ids))


def apply(b, choice):
     
    ids = _choice(choice)
    if not ids:
        return b, []
    done = _done(b)
    if done is None:
        raise fl.FeatureError('progress_unknown')
    hold = _holdings(b)
    clothes = {w: set() for w in CHARACTERS}
    gunsout = {w: set() for w in CHARACTERS}
    kept = {}
    marks = []                                       
    for mid in ids:
        m = BY_ID[mid]
        if any(r in done for r in m['done']):
            continue
        if m.get('marks'):
            marks.append(mid)
        for w in CHARACTERS:
            h = hold[w]
            if h is None:
                if ITEMS[mid][w]:
                    raise fl.FeatureError('items_layout')
                continue
            have, worn, carried = h
            for i in ITEMS[mid][w]:
                if m['kind'] == 'guns':
                    if i in carried:
                        (kept.setdefault((mid, w), []).append(i) if carried[i] else gunsout[w].add(i))
                elif i in have:
                    (kept.setdefault((mid, w), []).append(i) if i in worn else clothes[w].add(i))
    if not any(clothes.values()) and not any(gunsout.values()):
        out, log = _lower(b, marks, hold)
        return out, log + [_kept_log(mid, w, hs) for (mid, w), hs in kept.items()]
    s = fl.Save(b)
    t = s.text(money.SEC_INV)
    removed_g, removed_w = {}, {}
    if any(clothes.values()):
        t, removed_g = items.remove_garments(t, {w: v for w, v in clothes.items() if v})
    if any(gunsout.values()):
        t, res = items.remove_guns(t, {w: v for w, v in gunsout.items() if v})
        removed_w = {w: r['removed'] for w, r in res.items() if r['removed']}
        for w, r in res.items():
            for i in r['carried']:
                mid = next(x for x in ids if BY_ID[x]['kind'] == 'guns' and i in ITEMS[x][w])
                kept.setdefault((mid, w), []).append(i)
    s.set_text(money.SEC_INV, t)
    log = []
    for mid in ids:
        for w in CHARACTERS:
            mine = set(ITEMS[mid][w])
            gone = [h for h in removed_g.get(w, []) + removed_w.get(w, []) if h in mine]
            if gone:
                log.append({'what': 'completion', 'label': 'Stuck mission fix: %s (%s)' % (BY_ID[mid]['title'], items.NAME[w]),
                            'from': '', 'to': len(gone), 'character': w, 'mission': mid,
                            'items': sorted(_name(h) for h in gone)})
    out, low = _lower(s.build(), marks, hold)
    log += low + [_kept_log(mid, w, hs) for (mid, w), hs in kept.items()]
    return out, log


def _lower(b, mids, hold):
     
    if not mids or any(hold[w] is None for w in CHARACTERS):
        return b, []
    ids = {i for mid in mids for w in CHARACTERS for i in ITEMS[mid][w]}
    out, lowered = weaponunlocks.lower_garments(b, ids)
    log = []
    for mid in mids:
        for w in CHARACTERS:
            mine = [h for h in ITEMS[mid][w] if h in lowered]
            if mine:
                log.append({'what': 'completion', 'label': 'Stuck mission fix: %s (%s), marked not given yet' % (BY_ID[mid]['title'], items.NAME[w]),
                            'from': '', 'to': len(mine), 'character': w, 'mission': mid, 'marked': True,
                            'items': sorted(_name(h) for h in mine),
                            'states': {'%08x' % h: list(lowered[h]) for h in mine}})
    return out, log


def _kept_log(mid, w, hs):
    what = 'carried' if BY_ID[mid]['kind'] == 'guns' else 'worn'
    return {'what': 'completion', 'label': 'Stuck mission fix: %s (%s), kept: %s' % (BY_ID[mid]['title'], items.NAME[w], what),
            'from': '', 'to': 0, 'character': w, 'mission': mid, 'kept': what, 'items': sorted(_name(h) for h in hs)}
