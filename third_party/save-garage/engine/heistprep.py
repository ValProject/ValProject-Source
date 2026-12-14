# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import featurelib as fl

FEATURE = 'heistPrep'
SEC = 0xe9bcf3c7                                    
SCRIPT, INNER = '$0x24d043f2', '$0x45a134ec'
K_UNLOCKS = '$0x13d56f77'                           
K_ACTIVE = '$0xa68c48d1'                            
K_HEIST, K_UNLOCK = '$0x6af8802a', '$0x7f8ac802'    
K_ID = '$0xe30a73b2'
BANK, AIRPORT = 0xcab3254f, 0xcd6c768e
COMPLETE = 0x4367d27f
TOWERS = (0x57837023, 0x69d514c6, 0x7bac3874)        
CHARGES = (0x8cafa4ca, 0xa36b473f, 0xe16f897c)       
MISSING_LINK, INTEL = 0xd27a069b, 0xfa0ce8b8          

 
HEISTS = [
    {'key': 'bank', 'id': BANK, 'name': 'The Cartel Heist (bank)',
     'steps': [('plan1', 0x7835c38e, True), ('towers', None, True), ('plan3', 0x82a7d7b1, False), ('plan4', 0xf452267f, False)],
     'finale': (0x18b477ff, 0x52635a90),
     'all': (0x7835c38e, 0x57837023, 0x69d514c6, 0x7bac3874, 0x82a7d7b1, 0x730dab74, 0xf452267f, 0x18b477ff, 0x9005659c,
             0xd27a069b, 0xfa0ce8b8, 0x8cafa4ca, 0xa36b473f, 0xe16f897c, 0x52635a90, 0x946f6da1, 0x3ca70c7d)},
    {'key': 'airport', 'id': AIRPORT, 'name': 'The airport heist',
     'steps': [('plan1', 0x6fcbf3cf, True), ('plan2', 0x5aeb2b8c, True), ('plan3', 0xfea3d954, True), ('plan4', 0x38892a36, False)],
     'finale': (0x4b58f3fb, 0x4da1b2a6),
     'all': (0x6fcbf3cf, 0x4b58f3fb, 0x4da1b2a6, 0x5aeb2b8c, 0xfea3d954, 0x38892a36, 0xa26d8f2a, 0x2ba56e04, 0x958f8412)},
]


def _id(t, vs):
     
    m = fl.members(t, vs)
    if [k for k, _, _ in m] != ['$data']:
        raise fl.FeatureError('layout_changed')
    tok = t[m[0][1]:m[0][2]]
    if len(tok) != 12 or tok[:3] != b'"0x' or tok[-1:] != b'"':
        raise fl.FeatureError('layout_changed')
    try:
        return int(tok[3:-1], 16)
    except ValueError:
        raise fl.FeatureError('layout_changed') from None


def _records(t):
     
    inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC), INNER)
    lst, _ = fl.member(t, inner_s, K_UNLOCKS)
    recs = []
    for s, e in fl.elements(t, lst):
        m = fl.members(t, s)
        keys = [k for k, _, _ in m]
        if sorted(keys) != sorted((K_HEIST, K_UNLOCK)):
            raise fl.FeatureError('layout_changed')
        v = {k: _id(t, vs) for k, vs, _ in m}
        recs.append((v[K_HEIST], v[K_UNLOCK], (s, e), keys))
    act_s, _ = fl.member(t, inner_s, K_ACTIVE)
    active = []
    for s, e in fl.elements(t, act_s):
        m = fl.members(t, s)
        if [k for k, _, _ in m] != [K_ID]:
            raise fl.FeatureError('layout_changed')
        active.append(_id(t, m[0][1]))
    return lst, recs, active


def _towers(recs):
     
    have = {(h, u) for h, u, _, _ in recs}
    return [x for x in TOWERS if (0, x) in have and (BANK, x) in have]


def _tower_state(recs, active):
     
    have = {(h, u) for h, u, _, _ in recs}
    n = len(_towers(recs))
    lone = [x for x in TOWERS if ((0, x) in have) != ((BANK, x) in have)]
    if lone:
        return False, 'out_of_step'
    if (BANK, COMPLETE) in have:
        return False, 'heist_done'
    if BANK not in active:
        return False, 'not_active'
    if n == 0:
        return False, 'no_towers'
    if n >= len(TOWERS):
        return False, 'all_towers'
    return True, None


def _intel_state(recs, active):
     
    have = {(h, u) for h, u, _, _ in recs}
    if (0, INTEL) in have:
        return False, 'out_of_step'
    if (BANK, INTEL) in have:
        return False, 'has_intel'
    if (BANK, COMPLETE) in have:
        return False, 'heist_done'
    if BANK not in active:
        return False, 'not_active'
    if (BANK, MISSING_LINK) not in have:
        return False, 'no_missing_link'
    return True, None


def read(b):
     
    try:
        t = fl.Save(b).text(SEC)
        _, recs, active = _records(t)
    except (fl.money.SaveError, ValueError, KeyError, IndexError):
        return {'feature': FEATURE, 'heists': [], 'problem': 'layout_changed', 'risk': 'experimental'}
    have = {(h, u) for h, u, _, _ in recs}
    towers = _towers(recs)
    out = []
    for H in HEISTS:
        hid = H['id']
        mine = [u for h, u, _, _ in recs if h == hid]
        done = (hid, COMPLETE) in have
        state = 'done' if done else 'active' if hid in active else 'started' if mine else 'not_started'
        steps = []
        n = 0
        for key, unlock, req in H['steps']:
            n += 1
            if key == 'towers':
                steps.append({'key': key, 'n': n, 'required': req, 'done': bool(towers) or done, 'count': len(towers), 'of': len(TOWERS)})
            else:
                steps.append({'key': key, 'n': n, 'required': req, 'done': (hid, unlock) in have, 'unlock': fl.hexid(unlock)})
        known = set(H['all']) | {COMPLETE}
        out.append({'key': H['key'], 'name': H['name'], 'state': state, 'steps': steps,
                    'finaleReady': all((hid, u) in have for u in H['finale']),
                    'unlocks': len(set(mine) - {COMPLETE}), 'unlocksKnown': len(H['all']),
                    'unknownUnlocks': [fl.hexid(u) for u in dict.fromkeys(mine) if u not in known]})
    can, why = _tower_state(recs, active)
    ican, iwhy = _intel_state(recs, active)
    return {'feature': FEATURE, 'heists': out, 'risk': 'experimental',
            'towers': {'count': len(towers), 'of': len(TOWERS), 'ids': [fl.hexid(x) for x in towers], 'canRaise': can, 'why': why},
            'intel': {'have': (BANK, INTEL) in have, 'canAdd': ican, 'why': iwhy},
            'charges': [fl.hexid(x) for x in CHARGES if (BANK, x) in have]}


def _rec(keys, heist, unlock):
    vals = {K_HEIST: heist, K_UNLOCK: unlock}
    return b'{' + b','.join(b'"%s":{"$data":"0x%08x"}' % (k.encode(), vals[k]) for k in keys) + b'}'


def apply(b, choice):
     
    if not isinstance(choice, dict) or set(choice) - {'towers', 'intel'}:
        raise fl.FeatureError('bad_request')
    intel = choice.get('intel')
    if intel is not None and not isinstance(intel, bool):
        raise fl.FeatureError('bad_request')
    log = []
    if intel:
        b, log = _add_intel(b)
    b, tlog = _raise_towers(b, choice.get('towers'))
    return b, log + tlog


def _raise_towers(b, want):
    if want is None:
        return b, []
    if isinstance(want, bool) or not isinstance(want, int) or not 1 <= want <= len(TOWERS):
        raise fl.FeatureError('bad_request')
    s = fl.Save(b)
    before = s.text(SEC)
    lst, recs, active = _records(before)
    have = _towers(recs)
    if want <= len(have):
        return b, []
    can, why = _tower_state(recs, active)
    if not can:
        raise fl.FeatureError('towers_not_now', detail=why)
    orders = {tuple(r[3]) for r in recs}
    if len(orders) != 1:
        raise fl.FeatureError('layout_changed')
    keys = list(orders.pop())
     
    last = max(i for i, r in enumerate(recs) if r[1] in TOWERS)
    add = [x for x in TOWERS if x not in have][:want - len(have)]
    new = b''.join(b',' + _rec(keys, 0, x) + b',' + _rec(keys, BANK, x) for x in add)
    at = recs[last][2][1]
    t = before[:at] + new + before[at:]
     
    lst2, recs2, active2 = _records(t)
    want_recs = [(h, u) for h, u, _, _ in recs[:last + 1]] + [p for x in add for p in ((0, x), (BANK, x))] \
        + [(h, u) for h, u, _, _ in recs[last + 1:]]
    if [(h, u) for h, u, _, _ in recs2] != want_recs or active2 != active or len(_towers(recs2)) != len(have) + len(add):
        raise fl.FeatureError('verify_failed')
    if any(tuple(r[3]) != tuple(keys) for r in recs2):
        raise fl.FeatureError('verify_failed')
    if before[:at] != t[:at] or before[at:] != t[at + len(new):]:
        raise fl.FeatureError('verify_failed')
    d0, d1 = json.loads(before), json.loads(t)
    d0[SCRIPT][fl.key(SEC)][INNER].pop(K_UNLOCKS), d1[SCRIPT][fl.key(SEC)][INNER].pop(K_UNLOCKS)
    if d0 != d1:
        raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    out = s.build()
    _others_unchanged(b, out, SEC, t)
    return out, [{'what': 'heist_towers', 'label': 'Cell towers rigged (The Cartel Heist)', 'from': len(have),
                  'to': len(have) + len(add), 'added': [fl.hexid(x) for x in add]}]


def _add_intel(b):
     
    s = fl.Save(b)
    before = s.text(SEC)
    lst, recs, active = _records(before)
    can, why = _intel_state(recs, active)
    if why == 'has_intel':
        return b, []
    if not can:
        raise fl.FeatureError('intel_not_now', detail=why)
    orders = {tuple(r[3]) for r in recs}
    if len(orders) != 1:
        raise fl.FeatureError('layout_changed')
    keys = list(orders.pop())
    after = [i for i, r in enumerate(recs) if (r[0], r[1]) == (BANK, MISSING_LINK)]
    if len(after) != 1:
        raise fl.FeatureError('layout_changed')
    i = after[0]
    new = b',' + _rec(keys, BANK, INTEL)
    at = recs[i][2][1]
    t = before[:at] + new + before[at:]
     
    lst2, recs2, active2 = _records(t)
    want_recs = [(h, u) for h, u, _, _ in recs[:i + 1]] + [(BANK, INTEL)] + [(h, u) for h, u, _, _ in recs[i + 1:]]
    if [(h, u) for h, u, _, _ in recs2] != want_recs or active2 != active or lst2 != lst:
        raise fl.FeatureError('verify_failed')
    if any(tuple(r[3]) != tuple(keys) for r in recs2) or _intel_state(recs2, active2) != (False, 'has_intel'):
        raise fl.FeatureError('verify_failed')
    if before[:at] != t[:at] or before[at:] != t[at + len(new):]:
        raise fl.FeatureError('verify_failed')
    d0, d1 = json.loads(before), json.loads(t)
    d0[SCRIPT][fl.key(SEC)][INNER].pop(K_UNLOCKS), d1[SCRIPT][fl.key(SEC)][INNER].pop(K_UNLOCKS)
    if d0 != d1:
        raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    out = s.build()
    _others_unchanged(b, out, SEC, t)
    return out, [{'what': 'heist_intel', 'label': "Monty's intel (The Cartel Heist)", 'from': 'missing', 'to': 'recorded',
                  'added': [fl.hexid(INTEL)]}]


def _others_unchanged(b, out, sec, t):
     
    orig, s2 = fl.Save(b), fl.Save(out)
    if [e[0] for e in s2.ents] != [e[0] for e in orig.ents] or len(s2.secs) != len(orig.secs):
        raise fl.FeatureError('verify_failed')
    idx = orig.index(sec)
    for i, (x, y) in enumerate(zip(orig.secs, s2.secs)):
        if (y != t) if i == idx else (x != y):
            raise fl.FeatureError('verify_failed')
