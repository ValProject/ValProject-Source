# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import featurelib as fl
import guns
import items
import money
import outfits

FEATURE = 'removeClothing'
KEPT_WHY = ('story', 'worn', 'outfit', 'other')


def _outfit_garments(b):
     
    try:
        t = fl.Save(b).text(outfits.SEC)
        spans = outfits._layout(t)
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return {}
    out = {}
    for who in ('lucia', 'jason'):
        recs = outfits._slots(t, spans[who])
        out[who] = {int(g, 16) for rec in recs.values() for g, _ in outfits._what(rec)[2]}
    return out


def story_kept(item):
     
    e = items.ITEMS.get(item) or {}
    return 'story' in e.get('tg', ()) and not e.get('shop')


def _clothing(item, who):
    c = items.ITEMS.get(item)
    return c is not None and c['l'] == 4 and items.WHO_CODE[who] in c['c'] and item not in items.VEST_GARMENTS


def _plan(inv, who, in_outfits):
     
    v = guns._view(inv, who)
    wl = inv[items.K_WARDROBE]
    if not isinstance(wl, dict) or tuple(wl) != items.WARDROBE_COLUMNS:
        raise fl.FeatureError('items_layout')
    flags = items._column(wl[items.F])
    parents_in_use = {r['parent_guid'] for r in v['rows'] if r['parent_guid'] != r['guid']}
    offered, kept, kept_ids = set(), dict.fromkeys(KEPT_WHY, 0), set()
    for r in v['rows']:
        if r['list'] != 4 or not _clothing(r['item'], who):
            continue
        parent = v['by_guid'].get(r['parent_guid'])
        if story_kept(r['item']):
            kept['story'] += 1
        elif r['pos'] >= len(flags) or flags[r['pos']] is not False:
            kept['worn'] += 1
        elif r['item'] in in_outfits:
            kept['outfit'] += 1
        elif r['guid'] in parents_in_use or parent is None or parent['item'] != items.WARDROBE:
            kept['other'] += 1
        else:
            offered.add(r['item'])
            continue
        kept_ids.add(r['item'])
     
    return offered - kept_ids, kept, kept_ids


def _unmarked(inv, who, kits, in_outfits):
     
    if not kits:
        return set()
    v = guns._view(inv, who)
    wl = inv[items.K_WARDROBE]
    if not isinstance(wl, dict) or tuple(wl) != items.WARDROBE_COLUMNS:
        raise fl.FeatureError('items_layout')
    flags = items._column(wl[items.F])
    parents_in_use = {r['parent_guid'] for r in v['rows'] if r['parent_guid'] != r['guid']}
    good, bad = set(), set()
    for r in v['rows']:
        if r['item'] not in kits:
            continue
        parent = v['by_guid'].get(r['parent_guid'])
        if (r['list'] == 4 and _clothing(r['item'], who) and r['item'] not in in_outfits and r['pos'] < len(flags)
                and flags[r['pos']] is False and r['guid'] not in parents_in_use and parent is not None
                and parent['item'] == items.WARDROBE):
            good.add(r['item'])
        else:
            bad.add(r['item'])
    return good - bad


def status(b):
     
    return {w: {k: v for k, v in p.items() if k != 'keptItems'} for w, p in _status(b).items()}


def _status(b):
     
    try:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return {w: {'problem': 'items_layout'} for w, _, _ in items.CHARACTERS}
    worn_in = _outfit_garments(b)
    on = items.worn_kits(b)
    out = {}
    for who, _, nth in items.CHARACTERS:
        if who not in worn_in:
            out[who] = {'problem': 'outfits_layout'}
            continue
        try:
            offered, kept, kept_ids = _plan(invs[nth], who, worn_in[who])
            unmarked = _unmarked(invs[nth], who, on.get(who), worn_in[who])
        except fl.FeatureError as e:
            out[who] = {'problem': str(e)}
            continue
        except (IndexError, KeyError, TypeError):
            out[who] = {'problem': 'items_layout'}
            continue
        shop = {}
        for h in offered:
            g = items.ITEMS[h].get('shop')
            if g and 'story' in items.ITEMS[h]['tg']:
                shop.setdefault(g, []).append('%08x' % h)
        out[who] = {'items': sorted('%08x' % h for h in offered), 'count': len(offered), 'kept': kept,
                    'shop': {g: sorted(v) for g, v in shop.items()}, 'keptItems': kept_ids,
                    'wornUnmarked': sorted('%08x' % h for h in unmarked)}
    return out


def apply(b, choice):
     
    if not isinstance(choice, dict) or not choice or set(choice) - {'remove', 'all', 'wornFix'}:
        raise fl.FeatureError('bad_request')
    picks, every, fix = choice.get('remove', []), choice.get('all', []), choice.get('wornFix', [])
    if (not isinstance(picks, list) or not isinstance(every, list) or not isinstance(fix, list)
            or any(w not in items.NTH for w in every + fix)):
        raise fl.FeatureError('bad_request')
    want = {}
    for e in picks:
        if not isinstance(e, dict) or set(e) != {'owner', 'item'} or e['owner'] not in items.NTH:
            raise fl.FeatureError('bad_request')
        want.setdefault(e['owner'], set()).add(items._hex(e['item']))
    if not want and not every and not fix:
        return b, []
    st = _status(b)
    targets = {}
    for who in set(want) | set(every) | set(fix):
        info = st.get(who) or {}
        if 'problem' in info:
            raise fl.FeatureError('items_layout' if info['problem'] == 'outfits_layout' else info['problem'])
        offered = {int(h, 16) for h in info['items']}
        for h in want.get(who, ()):
            if h in offered:
                continue
            if not _clothing(h, who):
                raise fl.FeatureError('not_offered', '%s is not clothing %s can have: only clothing is removed'
                                      % (items._what(h), items.NAME[who]))
            if story_kept(h):
                raise fl.FeatureError('not_offered', '%s is kept: the story gives it, and the game won\'t give it again, '
                                      'so a mission that needs it could stop' % items._what(h))
            if h in info['keptItems']:
                raise fl.FeatureError('not_offered', '%s is kept: it is being worn, in a saved outfit, or not stored the '
                                      'way the game stores a bought garment' % items._what(h))
             
        unmarked = {int(h, 16) for h in info.get('wornUnmarked', ())} if who in fix else set()
        targets[who] = (offered if who in every else set()) | (want.get(who, set()) & offered) | unmarked
    targets = {w: hs for w, hs in targets.items() if hs}
    if not targets:
        return b, []
    s = fl.Save(b)
    t2, removed = items.remove_garments(s.text(money.SEC_INV), targets)
    if not removed:
        return b, []
    s.set_text(money.SEC_INV, t2)
    out = s.build()
    fixed = {w: sorted('%08x' % h for h in set(hs) if '%08x' % h in st[w].get('wornUnmarked', ()) and w in fix)
             for w, hs in removed.items()}
    log = [{'what': 'items', 'label': 'Clothing removed (%s)' % items.NAME[w], 'from': '', 'to': len(set(hs)),
            'character': w, 'removed': {'clothing': len(set(hs))}, 'rows': len(hs),
            **({'step': 'wornFix', 'wornFix': fixed[w], 'experimental': True} if fixed[w] else {})}
           for w, hs in sorted(removed.items())]
    log[0]['bytes'] = len(out) - len(b)
    return out, log
