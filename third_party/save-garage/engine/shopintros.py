# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import featurelib as fl
import gamelabels
import heistprep

FEATURE = 'shopIntros'
SEC = 0x7459c1a4                                    
SCRIPT, INNER = '$0x24d043f2', '$0x45a134ec'
K_INTROS = '$0x0328bf05'                            
K_SHOP, K_SEEN = '$0x94c33bd6', '$0x36671760'       
EMPTY_ROW = b'{"$0x94c33bd6":{"$data":"0x00000000"},"$0x36671760":0}'
ROW = b'{"$0x94c33bd6":{"$data":"0x%08x"},"$0x36671760":1}'
 
SHOPS = {0xa50a3046: 'bikemodshop_ss_68_sg16430', 0x80ab3a7b: 'bikemodshop_tw10_01_sg19210',
         0x43a5885a: 'modshop_id_19_sg59150', 0x4af2946e: 'modshop_id_21_sg16439', 0xfab575e7: 'modshop_ky_24_sg23838',
         0xb141812b: 'modshop_lo_rtrk_02_sg23884', 0x22818a74: 'modshop_nb_rnf_01_sg81681',
         0xf780caa4: 'modshop_nm_03_sg23945', 0x9acba35c: 'modshop_nm_05b_sg16427', 0xa18dfe8c: 'modshop_sn_35_sg12665',
         0x7ccf6b5b: 'modshop_ss_25_sg12394', 0x668b6175: 'modshop_tw10_07d_sg10573', 0xa12c7e4e: 'modshop_tw4_30_sg14917'}


def name(h):
    return gamelabels.QUALIFIER_LABELS.get(h) or SHOPS.get(h) or fl.hexid(h)


def _list(t):
     
    inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC), INNER)
    ls, le = fl.member(t, inner_s, K_INTROS)
    els = fl.elements(t, ls)
    if t[ls:le] != b'[' + b','.join(t[x:y] for x, y in els) + b']':
        raise fl.FeatureError('layout_changed')            
    if len(els) == 1 and t[els[0][0]:els[0][1]] == EMPTY_ROW:
        return (ls, le), els, [], True
    ids = []
    for x, y in els:
        m = fl.members(t, x)
        if [k for k, _, _ in m] != [K_SHOP, K_SEEN] or t[m[1][1]:m[1][2]] != b'1':
            raise fl.FeatureError('layout_changed')
        h = heistprep._id(t, m[0][1])
        if not h or t[x:y] != ROW % h:
            raise fl.FeatureError('layout_changed')
        ids.append(h)
    if not ids or len(set(ids)) != len(ids):
        raise fl.FeatureError('layout_changed')
    return (ls, le), els, ids, False


def read(b):
     
    try:
        _, _, ids, _ = _list(fl.Save(b).text(SEC))
    except (fl.money.SaveError, ValueError, KeyError, IndexError):
        return {'feature': FEATURE, 'shops': [], 'missing': 0, 'problem': 'layout_changed', 'risk': 'experimental'}
    have = set(ids)
    shops = [{'id': fl.hexid(h), 'name': name(h), 'seen': h in have} for h in SHOPS]
    return {'feature': FEATURE, 'shops': shops, 'seen': sum(1 for x in shops if x['seen']),
            'missing': sum(1 for x in shops if not x['seen']), 'risk': 'experimental'}


def apply(b, choice):
     
    if not isinstance(choice, dict) or set(choice) - {'experimental', 'mark'} or choice.get('mark') not in ('all', None):
        raise fl.FeatureError('bad_request')
    if not choice.get('mark'):
        return b, []
    if choice.get('experimental') is not True:
        raise fl.FeatureError('experimental_off', 'mod shop intros are experimental')
    s = fl.Save(b)
    before = s.text(SEC)
    (ls, le), els, ids, empty = _list(before)
    add = [h for h in SHOPS if h not in set(ids)]
    if not add:
        return b, []
    keep = [] if empty else [before[x:y] for x, y in els]
    t = before[:ls] + b'[' + b','.join(keep + [ROW % h for h in add]) + b']' + before[le:]
     
    _, _, ids2, empty2 = _list(t)
    if empty2 or ids2 != ids + add or t[:ls] != before[:ls] or t[len(t) - (len(before) - le):] != before[le:]:
        raise fl.FeatureError('verify_failed')
    d0, d1 = json.loads(before), json.loads(t)
    rows = [] if empty else d0[SCRIPT][fl.key(SEC)][INNER][K_INTROS]
    d0[SCRIPT][fl.key(SEC)][INNER][K_INTROS] = rows + [{K_SHOP: {'$data': '0x%08x' % h}, K_SEEN: 1} for h in add]
    if d0 != d1:
        raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    out = s.build()
    heistprep._others_unchanged(b, out, SEC, t)
    return out, [{'what': 'shop_intros', 'label': 'Mod shop intros seen', 'from': len(ids), 'to': len(ids) + len(add),
                  'shops': [name(h) for h in add], 'experimental': True}]
