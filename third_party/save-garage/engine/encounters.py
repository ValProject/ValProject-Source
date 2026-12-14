# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import featurelib as fl
import heistprep

FEATURE = 'encounters'
SEC = 0x749dffa7                                    
K_FC, K_FE = '$0x4eaa5ba8', '$0x4355c489'           
K_NAMES, K_EXPIRE = '$0x126c38b0', '$0x3fe7456c'    
K_VAR, K_CAT = '$0x2db5fcdb', '$0x3e37b632'         
K_ATTRACT, K_ENGAGE, K_EXHAUST = '$0x781a1d67', '$0xda3b659a', '$0x144f6d73'
NEVER = 0xffffffff                                  
 
FAMILIES = {
    0x3a4319f1: ('dumpsterped', 'Dumpster Lawyer', 'xbox'),         
}
DUMPSTER = 0x3a4319f1


def _ints(t, obj, k, signed=False):
     
    s, _ = fl.member(t, obj, k)
    _, toks = fl.typed_values(t, s)
    try:
        vals = [int(x) for x in toks]
    except ValueError:
        raise fl.FeatureError('layout_changed')
    if any(not (-0x80000000 if signed else 0) <= v <= NEVER for v in vals):
        raise fl.FeatureError('layout_changed')
    return s, vals


def _table(t):
     
    fc, _ = fl.walk(t, fl.CODE, fl.key(SEC), K_FC)
    _, names = _ints(t, fc, K_NAMES)
    es, expires = _ints(t, fc, K_EXPIRE)
    _, var = _ints(t, fc, K_VAR, True)
    _, cat = _ints(t, fc, K_CAT, True)
    if not len(names) == len(expires) == len(var) == len(cat):
        raise fl.FeatureError('layout_changed')
    eng = {}
    try:
        fe, _ = fl.walk(t, fl.CODE, fl.key(SEC), K_FE)
        _, fn = _ints(t, fe, K_NAMES)
        cols = [_ints(t, fe, k, True)[1] for k in (K_ATTRACT, K_ENGAGE, K_EXHAUST)]
        if all(len(c) == len(fn) for c in cols):
            eng = {h: tuple(c[i] for c in cols) for i, h in enumerate(fn)}
    except (fl.FeatureError, IndexError, KeyError):
        eng = {}                                     
    return es, names, expires, var, cat, eng


def _state(e):
    return 'never' if e == NEVER else 'free' if e == 0 else 'timed'


def _family(h, names, expires, var, cat, eng):
    script, name, tested = FAMILIES[h]
    rows = [{'index': i, 'variation': var[i], 'category': cat[i], 'expires': expires[i], 'state': _state(expires[i])}
            for i, n in enumerate(names) if n == h]
    count = {k: sum(1 for r in rows if r['state'] == k) for k in ('never', 'timed', 'free')}
    e = eng.get(h)
    return {'id': fl.hexid(h), 'script': script, 'name': name, 'tested': tested, 'records': len(rows), **count,
            'canReset': count['never'] > 0, 'rows': rows,
            'engagement': {'attract': e[0], 'engage': e[1], 'exhaust': e[2]} if e else None}


def read(b):
     
    try:
        _, names, expires, var, cat, eng = _table(fl.Save(b).text(SEC))
    except (fl.money.SaveError, ValueError, KeyError, IndexError):
        return {'feature': FEATURE, 'families': [], 'problem': 'layout_changed', 'risk': 'experimental'}
    fams = [_family(h, names, expires, var, cat, eng) for h in FAMILIES]
    other = [i for i, n in enumerate(names) if n not in FAMILIES]
    return {'feature': FEATURE, 'families': fams, 'records': len(names),
            'others': {'families': len({names[i] for i in other}), 'records': len(other),
                       'never': sum(1 for i in other if expires[i] == NEVER)},
            'risk': 'experimental'}


def _choice(choice):
    if choice is None:
        return []
    if not isinstance(choice, dict) or set(choice) - {'experimental', 'families'}:
        raise fl.FeatureError('bad_request')
    fams = choice.get('families') or []
    if not isinstance(fams, list) or not all(isinstance(x, str) for x in fams):
        raise fl.FeatureError('bad_request')
    out = []
    for x in fams:
        try:
            h = int(x, 16)
        except ValueError:
            raise fl.FeatureError('bad_request')
        if h not in FAMILIES:
            raise fl.FeatureError('not_offered', x)
        if h not in out:
            out.append(h)
    if out and choice.get('experimental') is not True:
        raise fl.FeatureError('experimental_off', 'street encounter resets are experimental')
    return out


def apply(b, choice):
     
    fams = _choice(choice)
    if not fams:
        return b, []
    s = fl.Save(b)
    before = s.text(SEC)
    es, names, expires, var, cat, eng = _table(before)
    change = [i for i, n in enumerate(names) if n in fams and expires[i] == NEVER]
    if not change:
        return b, []
    t = before
    for i in change:
        t = fl.typed_set(t, es, i, b'%d' % NEVER, b'0')
     
    d0, d1 = json.loads(before), json.loads(t)
    arr = d0[fl.CODE][fl.key(SEC)][K_FC][K_EXPIRE]['$data']
    for i in change:
        arr[i] = 0
    _, names2, expires2, var2, cat2, eng2 = _table(t)
    if d0 != d1 or (names2, var2, cat2, eng2) != (names, var, cat, eng) or any(expires2[i] for i in change):
        raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    out = s.build()
    heistprep._others_unchanged(b, out, SEC, t)
    log = []
    for h in fams:
        rows = [i for i in change if names[i] == h]
        if rows:
            log.append({'what': 'encounters', 'label': 'Street encounter reset: %s (experimental)' % FAMILIES[h][1],
                        'family': fl.hexid(h), 'from': len(rows), 'to': 0, 'experimental': True,
                        'records': [{'index': i, 'variation': var[i], 'category': cat[i], 'from': NEVER, 'to': 0} for i in rows]})
    return out, log
