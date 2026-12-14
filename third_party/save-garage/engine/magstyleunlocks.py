# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
from collections import defaultdict

import challenges
import featurelib as fl
import weaponunlocks as W

UNLOCKED_BIT = 2
OWNED = 15
 
GROUP_ITEMS = {
    'hairstylemale': ('jason', (0x684bd597, 0x5ff9f58b, 0x8b49eecc, 0x30d31103, 0x6a8a0aab, 0x55ea8b7b, 0x317da28b)),
    'hairstylefemale': ('lucia', (0x69d7cbbd, 0x27cb6724, 0x254bc70b, 0xcdb118a2, 0xacbf2958, 0x61adddbe, 0xbd5de29f)),
    'makeup': ('lucia', (0xa0e11195, 0x6b2b262a, 0x6b9e2714, 0x7da64b20, 0xd7286217, 0x034eba97, 0xc45dd88e, 0x23a9fb35)),
}
GROUPS_NOT_WRITTEN = ('tattoo',)
 
TATTOOS_KNOWN = {
    'SARC0002': (('tattoo002',), (0xd443bae2, 0x44ad5a70)),
    'SARC0001': (('tattoo007', 'tattoo008', 'tattoo015', 'tattoo017'),
                 (0x10dd7bdb, 0xf95b8c2f, 0x8da6a7f3, 0x83faae71, 0xce36d9c4, 0x216ded8c, 0x69a2f0d6,
                  0x3a811293, 0x7f7d4848, 0xd74b5511, 0x651074d4, 0x555b89ff, 0x4971d02c, 0xbf2b17c7)),
}
LABEL = 'Magazine styles unlocked in the stores'


def _new(old):
    return old if old & UNLOCKED_BIT else old | OWNED


def status(s, complete):
     
    found, _ = W._lists(s)
    out = {}
    for g, (who, ids) in GROUP_ITEMS.items():
        if any(k not in found for k in ids):
            raise fl.FeatureError('unlock_layout')
        locked = [k for k in ids if not found[k][2] & UNLOCKED_BIT]
        out[g] = {'character': who, 'items': len(ids), 'unlocked': len(ids) - len(locked),
                  'locked': [fl.hexid(k) for k in locked], 'complete': bool(complete.get(g))}
    return out


def unlock(b, groups):
     
    s = fl.Save(b)
    found, lists = W._lists(s)
    todo = {}
    for g in groups:
        for k in GROUP_ITEMS[g][1]:
            if k not in found:
                raise fl.FeatureError('unlock_layout')
            n, pos, old = found[k]
            if _new(old) != old:
                todo[k] = (n, pos, old, _new(old), g)
    if not todo:
        return b, []
    per = defaultdict(list)
    for k, (n, pos, old, new, _) in todo.items():
        per[n].append((pos, old, new))
    expect = {}
    for n, edits in per.items():                     
        txt = s.secs[n]
        span, toks = lists[n]
        if span is None:
            raise fl.FeatureError('verify_failed')
        toks = list(toks)
        doc = json.loads(txt)
        data = doc[fl.CODE][fl.key(s.ents[n][0])][W.K_STATES]['$data']
        for pos, old, new in edits:
            if toks[pos] != b'%d' % old or data[pos] != old:
                raise fl.FeatureError('verify_failed')
            toks[pos], data[pos] = b'%d' % new, new
        s.secs[n] = txt[:span[0]] + b','.join(toks) + txt[span[1]:]
        expect[n] = doc
    out = s.build()
    challenges._verify(b, out, expect)
    found2, _ = W._lists(fl.Save(out))
    if any(found2.get(k, (None, None, 0))[2] != new for k, (_, _, _, new, _) in todo.items()):
        raise fl.FeatureError('verify_failed')
    by_group = defaultdict(list)
    for k, v in todo.items():
        by_group[v[4]].append(k)
    return out, [{'what': 'magazine_styles_unlocked', 'experimental': True, 'label': LABEL, 'from': '', 'to': len(todo),
                  'groups': {g: [fl.hexid(k) for k in ks] for g, ks in sorted(by_group.items())},
                  'states': {fl.hexid(k): list(v[2:4]) for k, v in todo.items()}}]
