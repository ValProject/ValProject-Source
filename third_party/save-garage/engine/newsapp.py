# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import featurelib as fl
import heistprep

FEATURE = 'news'
SEC = 0x94038a79                                    
SCRIPT, INNER = '$0x24d043f2', '$0x45a134ec'
K_ARTICLES = '$0xfd98f03c'                          
K_ID, K_FLAGS = '$0x4e58752b', '$0x6fe7bcc4'        
READ = 1                                            


def _rows(t):
     
    inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC), INNER)
    lst, _ = fl.member(t, inner_s, K_ARTICLES)
    out = []
    for s, _ in fl.elements(t, lst):
        m = fl.members(t, s)
        if [k for k, _, _ in m] != [K_ID, K_FLAGS]:
            raise fl.FeatureError('layout_changed')
        tok = t[m[1][1]:m[1][2]]
        if tok not in (b'0', b'1'):
            raise fl.FeatureError('layout_changed')
        out.append((heistprep._id(t, m[0][1]), int(tok), (m[1][1], m[1][2])))
    return out


def read(b):
     
    try:
        rows = _rows(fl.Save(b).text(SEC))
    except (fl.money.SaveError, ValueError, KeyError, IndexError):
        return {'feature': FEATURE, 'articles': 0, 'unread': 0, 'problem': 'layout_changed', 'risk': 'experimental'}
    unread = sum(1 for _, f, _ in rows if f != READ)
    return {'feature': FEATURE, 'articles': len(rows), 'unread': unread, 'canMarkRead': unread > 0,
            'risk': 'experimental'}


def apply(b, choice):
     
    if not isinstance(choice, dict) or set(choice) - {'read'} or choice.get('read') not in ('all', None):
        raise fl.FeatureError('bad_request')
    if not choice.get('read'):
        return b, []
    s = fl.Save(b)
    before = s.text(SEC)
    rows = _rows(before)
    pick = [i for i, (_, f, _) in enumerate(rows) if f != READ]
    if not pick:
        return b, []
    t = before
    for i in reversed(pick):                         
        vs, ve = rows[i][2]
        t = t[:vs] + b'%d' % READ + t[ve:]
     
     
    rows2 = _rows(t)
    if [(a, f) for a, f, _ in rows2] != [(a, READ) for a, _, _ in rows] or len(t) != len(before):
        raise fl.FeatureError('verify_failed')
    d0, d1 = json.loads(before), json.loads(t)
    for r in d0[SCRIPT][fl.key(SEC)][INNER][K_ARTICLES]:
        r[K_FLAGS] = READ
    if d0 != d1:
        raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    out = s.build()
    heistprep._others_unchanged(b, out, SEC, t)
    return out, [{'what': 'news', 'label': 'Unread news articles', 'from': len(pick), 'to': 0, 'read': len(pick)}]
