# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
import re

import featurelib as fl
import fogdata
import fogleave

FEATURE = 'fog'
SEC = 0x6ac593ca
VERSION = 9
MAP_TOTAL = 889                                 
K_VERSION, K_LIST, K_ID, K_TYPE = '$0x3521b964', '$0x31bfd061', '$0xbf2c8a79', '$0x9e96c714'
CELL, NAMED = 1, 2
NAMED_IDS = tuple(fl.joaat(n) for n in fogdata.NAMED)
VISITED = 0x0f4a0603                            
 
PLACE = {
    'abismokey': 'Abismo Key', 'ambrosia': 'Ambrosia', 'belpoint': 'Bel Point', 'belville': 'Belville',
    'bobcatkey': 'Bobcat Key', 'bonanza': 'Bonanza', 'buckskinswamp': 'Buckskin Swamp', 'capri': 'Capri',
    'corsairkey': 'Corsair Key', 'crudeislands': 'Crude Islands', 'draperisland': 'Draper Island',
    'eastlummoxcounty': 'East Lummox County', 'emeraldsprings': 'Emerald Springs',
    'featherstoneislands': 'Featherstone Islands', 'framptonislands': 'Frampton Islands', 'frogswater': 'Frogswater',
    'gellhorn': 'Gellhorn', 'grassrivers': 'Grassrivers', 'grayson': 'Grayson', 'hamlet': 'Hamlet',
    'hydeisland': 'Hyde Island', 'kalaga': 'Kalaga', 'keylento': 'Key Lento',
    'littlehardinisland': 'Little Hardin Island',
    'manifestcanyon': 'Manifest Canyon', 'maroonkey': 'Maroon Key', 'milezeroairstation': 'Mile Zero Air Station',
    'millport': 'Millport', 'moreau': 'Moreau', 'northkellycounty': 'North Kelly County',
    'northleonardcounty': 'North Leonard County', 'northmarianacounty': 'North Mariana County',
    'permitkeys': 'Permit Keys', 'portgellhorn': 'Port Gellhorn',
    'richardbarebonenationalpark': 'Richard Barebone National Park', 'riquezaskeys': 'Riquezas Keys',
    'saintattawayislands': 'Saint Attaway Islands', 'sandbars': 'Sandbars', 'shoelesskeys': 'Shoeless Keys',
    'southkellycounty': 'South Kelly County', 'southleonardcounty': 'South Leonard County',
    'southvicedalecounty': 'South Vice-Dale County', 'southwestlummoxcounty': 'Southwest Lummox County',
    'southwind': 'Southwind', 'vcia': 'VCIA', 'vice_beach': 'Vice Beach', 'vicecity': 'Vice City',
    'waningsands': 'Waning Sands', 'watsonbay': 'Watson Bay', 'westvicedalecounty': 'West Vice-Dale County',
    'wildhogpoint': 'Wild Hog Point', 'zephyrislands': 'Zephyr Islands',
}
REGION_ID = {n[len('region_'):]: fl.joaat(n) for n in fogdata.NAMED}
 
 
 
LEAVE_PREFER = ('saintattawayislands', 'maroonkey', 'abismokey', 'corsairkey', 'bobcatkey', 'millport', 'waningsands',
                'belville', 'emeraldsprings', 'hamlet')
 
AVOID = ('watsonbay', 'vice_beach', 'permitkeys')
ORDER = NAMED_IDS + tuple(fogdata.CELLS)        
KNOWN = dict([(i, NAMED) for i in NAMED_IDS] + [(i, CELL) for i in fogdata.CELLS])
_UINT = re.compile(rb'0|[1-9][0-9]{0,9}')


def _clear():
     
    snaps = []
    for _, nb, cb in fogleave.SNAPSHOTS:
        nb, cb = int(nb, 16), int(cb, 16)
        snaps.append(({n[len('region_'):] for k, n in enumerate(fogdata.NAMED) if nb >> k & 1},
                      {c for k, c in enumerate(fogdata.CELLS) if cb >> k & 1}))
    return {n: frozenset().union(*[c for names, c in snaps if n not in names]) for n in REGION_ID}


CLEAR = _clear()


def _uint(tok):
    if not _UINT.fullmatch(tok):
        return None
    v = int(tok)
    return v if v <= fl.M32 else None


def _regions(t):
     
    s, _ = fl.walk(t, fl.CODE, fl.key(SEC))
    top = fl.members(t, s)
    spans = {k: (vs, ve) for k, vs, ve in top}
    if len(top) != 2 or set(spans) != {K_VERSION, K_LIST}:
        raise fl.FeatureError('layout_changed')
    vs, ve = spans[K_VERSION]
    if t[vs:ve] != b'%d' % VERSION:
        raise fl.FeatureError('fog_version')
    ls, le = spans[K_LIST]
    if t[ls] != ord('['):
        raise fl.FeatureError('layout_changed')
    out, seen = [], set()
    for es, _ in fl.elements(t, ls):
        if t[es] != ord('{'):
            raise fl.FeatureError('fog_entry')
        em = fl.members(t, es)
        val = {k: t[a:b] for k, a, b in em}
        if len(em) != 2 or set(val) != {K_ID, K_TYPE}:
            raise fl.FeatureError('fog_entry')
        rid, rtype = _uint(val[K_ID]), val[K_TYPE]
        if rid is None or rtype not in (b'1', b'2') or KNOWN.get(rid, int(rtype)) != int(rtype):
            raise fl.FeatureError('fog_entry')
        if rid in seen:
            raise fl.FeatureError('fog_repeat')
        seen.add(rid)
        out.append((rid, int(rtype)))
     
    p = json.loads(t)[fl.CODE][fl.key(SEC)]
    if p.get(K_VERSION) != VERSION or [(e.get(K_ID), e.get(K_TYPE)) for e in p.get(K_LIST, [])] != out:
        raise fl.FeatureError('layout_changed')
    return (ls, le), out


def _visited(s):
     
    try:
        st = fl.Stats(s.text(fl.STATS))
    except fl.money.SaveError:
        return None, {}
    out = {}
    for name, rid in REGION_ID.items():
        v = st.value(VISITED, rid, fl.STORY)
        if v is not None:
            out[name] = bool(v)
    return st, out


def _kept(name, ids):
     
    return sum(1 for c in fogdata.CELLS if c not in ids and c not in CLEAR[name])


def _leave_default(visited, ids):
     
    open_ = [n for n in sorted(PLACE, key=PLACE.get) if visited.get(n) is False and REGION_ID[n] not in ids]
    pick = [n for n in open_ if n not in AVOID] or open_
    rank = {n: k for k, n in enumerate(LEAVE_PREFER)}
    return min(pick, key=lambda n: (_kept(n, ids), rank.get(n, len(rank)))) if pick else None


def read(b):
    s = fl.Save(b)
    t = s.text(SEC)
    try:
        _, have = _regions(t)
        problem = None
    except fl.FeatureError as e:
        have, problem = [], str(e)
    ids = {i for i, _ in have}
    _, visited = _visited(s)
    named = [{'key': n, 'name': PLACE[n], 'revealed': REGION_ID[n] in ids, 'visited': visited.get(n),
              'keptCovered': None if problem else _kept(n, ids)} for n in sorted(PLACE, key=PLACE.get)]
    return {'feature': FEATURE, 'regions': len(have), 'named': sum(1 for _, k in have if k == NAMED),
            'cells': sum(1 for _, k in have if k == CELL), 'unknown': sum(1 for i in ids if i not in KNOWN),
            'known': len(KNOWN), 'knownNamed': len(NAMED_IDS), 'knownCells': len(fogdata.CELLS), 'mapTotal': MAP_TOTAL,
            'missing': 0 if problem else sum(1 for i in ORDER if i not in ids),
            'visited': sum(1 for v in visited.values() if v) if visited else None,
            'visitedMissing': sum(1 for v in visited.values() if not v), 'namedRegions': named,
            'leaveDefault': None if problem else _leave_default(visited, ids), 'problem': problem, 'risk': 'tested'}


def _choice(choice):
     
    if choice == 'known':
        return None
    leave = choice.get('leave') if isinstance(choice, dict) and set(choice) == {'leave'} else None
    if isinstance(leave, str) and leave in PLACE:
        return leave
    raise fl.FeatureError('bad_request')


def apply(b, choice):
     
    leave = _choice(choice)
    s = fl.Save(b)
    t = s.text(SEC)
    (_, le), have = _regions(t)
    st, visited = _visited(s)
    ids = {i for i, _ in have}
    if leave is not None and visited.get(leave) is not False:
        raise fl.FeatureError('fog_leave_visited')
    skip = REGION_ID[leave] if leave else None
    if skip is not None and skip in ids:            
        raise fl.FeatureError('fog_leave_revealed')
    add = [i for i in ORDER if i not in ids and i != skip and (skip is None or KNOWN[i] == NAMED or i in CLEAR[leave])]
    flags = [n for n, v in visited.items() if not v and n != leave]
    if not add and not flags:
        return b, []
    log = []
    if add:
        new = b','.join(b'{"%s":%d,"%s":%d}' % (K_ID.encode(), i, K_TYPE.encode(), KNOWN[i]) for i in add)
        t2 = t[:le - 1] + (b',' if have else b'') + new + t[le - 1:]
        _, after = _regions(t2)                 
        if after != have + [(i, KNOWN[i]) for i in add]:
            raise fl.FeatureError('verify_failed')
        s.set_text(SEC, t2)
        log.append({'what': 'world', 'label': 'Map regions revealed', 'from': len(have), 'to': len(after)})
    if flags:
        for n in flags:
            st.set(VISITED, REGION_ID[n], True, 'Region visited (%s)' % PLACE[n], owner=fl.STORY)
        txt, _ = st.apply()
        s.set_text(fl.STATS, txt)
        now = sum(1 for v in visited.values() if v)
        log.append({'what': 'world', 'label': 'Map regions visited', 'from': now, 'to': now + len(flags)})
    out = s.build()
    r = read(out)                               
    _, vis = _visited(fl.Save(out))
    kept = _kept(leave, ids) if leave else 0        
    if r['problem'] or r['missing'] != ((1 + kept) if leave else 0) or \
            any(not v for n, v in vis.items() if n != leave) or (leave and vis.get(leave) is not False):
        raise fl.FeatureError('verify_failed')
    return out, log
