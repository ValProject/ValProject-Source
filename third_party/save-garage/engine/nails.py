# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
from collections import defaultdict

import featurelib as fl
import guns
import items
import money
import player as P

FEATURE = 'nails'
 
 
KINDS = {'manicure': 0x908ce235, 'pedicure': 0x6d815602}
LABEL = {'manicure': 'Fingernails', 'pedicure': 'Toenails'}
WHO = ('lucia', 'jason')


def _rows(v, slot):
     
    return [r for r in v['rows'] if r['slot'] == slot and items._shop_kind(r, v) in ('nail_polish', 'toenail_polish')]


def _view(invs, who):
    return guns._view(invs[guns.NTH[who]], who)


 
def read(b):
     
    out = {'feature': FEATURE, 'risk': 'experimental', 'characters': {}}
    try:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        invs = None
    for who in WHO:
        c = {'key': who, 'name': P.NAME[who], 'problem': None, 'kinds': {}}
        out['characters'][who] = c
        if invs is None:
            c['problem'] = 'items_layout'
            continue
        try:
            st = items._State(invs[guns.NTH[who]], who)
        except fl.FeatureError as e:
            c['problem'] = str(e)
            continue
        v = st.view
        for kind, slot in KINDS.items():
            rows = _rows(v, slot)
            lst = []
            applied = None
            for r in rows:
                eq = st.eq.get(r['guid']) is True
                hx = '%08x' % r['item']
                lst.append({'id': hx, 'name': items._shop_name(r['item']) or None, 'applied': eq})
                if eq and applied is None:
                    applied = hx
            c['kinds'][kind] = {'slot': '%08x' % slot, 'applied': applied, 'count': len(rows), 'rows': lst}
    return out


 
def _norm(b, edit):
     
    if not isinstance(edit, dict):
        raise fl.FeatureError('bad_request')
    try:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError) as e:
        raise fl.FeatureError('items_layout', "the inventory can't be read (%r)" % e) from e
    out = []
    for who, v in edit.items():
        if who not in WHO or not isinstance(v, dict):
            raise fl.FeatureError('bad_request')
        try:
            view = _view(invs, who)
        except fl.FeatureError as e:
            raise fl.FeatureError('items_layout' if str(e) == 'guns_layout' else str(e)) from e
        for kind, pick in v.items():
            if kind not in KINDS:
                raise fl.FeatureError('bad_request')
            if pick is None:
                continue
            owned = {'%08x' % r['item'] for r in _rows(view, KINDS[kind])}
            if pick == 'none':
                out.append((who, kind, None))
                continue
            if not isinstance(pick, str):
                raise fl.FeatureError('bad_request')
            hx = pick[2:].lower() if pick[:2].lower() == '0x' else pick.lower()
            if len(hx) != 8 or any(ch not in '0123456789abcdef' for ch in hx):
                raise fl.FeatureError('bad_request')
            if hx not in owned:
                raise fl.FeatureError('not_offered', "%s isn't a nail polish %s owns in this save, so it can't be kept. "
                                      "Buy it at the salon in the game first." % (hx, P.NAME[who]))
            out.append((who, kind, hx))
    return out


 
def apply(b, edit):
     
    picks = _norm(b, edit)
    if not picks:
        return b, []
     
    _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
    drop = defaultdict(set)                                    
    summary = []                                              
    for who, kind, keep in picks:
        view = _view(invs, who)
        ids = ['%08x' % r['item'] for r in _rows(view, KINDS[kind])]
        gone = [h for h in ids if h != keep]
        if gone:
            drop[who].update(gone)
        summary.append((who, kind, keep, len(set(gone))))
    remove = [{'owner': who, 'item': h} for who in sorted(drop) for h in sorted(drop[who])]
    if not remove:
        return b, []
    out, rlog = items.remove(b, {'remove': remove})
    if out == b:
        return b, []
    for x in rlog:
        x.pop('bytes', None)
    log = []
    for who, kind, keep, n in summary:
        if not n:
            continue
        kept = items._shop_name(int(keep, 16)) if keep else None
        log.append({'what': FEATURE, 'feature': FEATURE, 'character': who, 'kind': kind,
                    'label': '%s (%s)' % (LABEL[kind], P.NAME[who]),
                    'to': kept or 'Natural (no polish)', 'kept': keep, 'removed': n, 'experimental': True})
    log += rlog
    if log:
        log[0]['bytes'] = len(out) - len(b)
    return out, log
