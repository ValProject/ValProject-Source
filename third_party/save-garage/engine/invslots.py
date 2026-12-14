# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import featurelib as fl
import guns
import items
import money

FEATURE = 'slotsCleanup'
GROUPS = ('clothing', 'looks', 'weapons', 'vehicles', 'money', 'other')
J = money.joaat
MONEY_ROOTS = frozenset({J('bank_checking'), J('bank_savings'), J('wallet'), money.PENDING_ACCOUNT})
VEHICLE_ROOTS = frozenset({money.PROPERTY_STORAGE, J('property_storage_impound')})
OWN_BOXES = frozenset(box for box, _, _ in money.CHECKING_BOXES) - {money.STACK_BOX}


def _groups(inv, who):
     
    v = guns._view(inv, who)
    by_guid = v['by_guid']
    memo = {}

    def group(r):
        path, g = [], r
        while True:
            if g['item'] == items.WARDROBE and g is not r:
                out = 'wardrobe'
            elif g['guid'] in memo:
                out = memo[g['guid']]
            elif g['guid'] == v['container']:
                out = 'weapons'
            elif g['item'] in MONEY_ROOTS or g['slot'] == money.BANKS_SLOT:
                out = 'money'
            elif g['item'] in VEHICLE_ROOTS or g['list'] == 2:
                out = 'vehicles'
            else:
                path.append(g)
                up = by_guid.get(g['parent_guid'])
                if up is not None and up['guid'] != g['guid'] and len(path) < 64:
                    g = up
                    continue
                out = 'other'
            break
        for x in path:
            if out != 'wardrobe':                      
                memo[x['guid']] = out
        return out

    n = dict.fromkeys(GROUPS, 0)
    for r in v['rows']:
        k = group(r)
        if k == 'wardrobe':
            k = 'clothing' if (items.ITEMS.get(r['item']) or {}).get('k') == 'clothing' else 'looks'
        n[k] += 1
    return n, len(v['items'])


def _bank_plan(b):
     
    info = money.scan(b)
    ents, secs, _, _, _ = money._load(b)
    txt = secs[money._sec(ents, money.SEC_INV)]
    out = {}
    for it in info['items']:
        if it['kind'] != 'bank' or it['inv'] not in (0, 1) or not it.get('extraRows'):
            continue
        if it.get('stacks') or it.get('foreignBoxes'):
            continue                                   
        v = money._inventory(txt, it['inv'])
        boxes = money._account(v, 'bank') or []
        rows = [r for x in boxes if x['box'] in OWN_BOXES for r in x['rows'][1:]]
        if any(money._children(v, r) for r in rows):
            continue                                   
        out[it['inv']] = (it, rows, sum(v['qty'][r] for r in rows))
    return out


def status(b):
     
    try:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return {w: {'problem': 'items_layout'} for w, _, _ in guns.CHARACTERS}
    try:
        bank = _bank_plan(b)
    except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
        bank = {}
    out = {}
    for who, _, nth in guns.CHARACTERS:
        try:
            groups, n = _groups(invs[nth], who)
        except fl.FeatureError as e:
            out[who] = {'problem': 'items_layout' if str(e) == 'guns_layout' else str(e)}
            continue
        except (IndexError, KeyError, TypeError):
            out[who] = {'problem': 'items_layout'}
            continue
        c = {'items': n, 'cap': money.item_cap(n), 'groups': groups, 'bankRows': 0}
        if nth in bank:
            it, rows, extra = bank[nth]
            c.update(bankRows=len(rows), bankNow=it['value'], bankAfter=it['value'] - extra)
        out[who] = c
    return out


def apply(b, choice):
     
    if not isinstance(choice, dict) or set(choice) - {'bankRows'} or not isinstance(choice.get('bankRows', []), list):
        raise fl.FeatureError('bad_request')
    whos = choice.get('bankRows') or []
    if any(w not in guns.NTH for w in whos):
        raise fl.FeatureError('bad_request')
    log = []
    for who in sorted(set(whos), key=lambda w: guns.NTH[w]):
        nth = guns.NTH[who]
        try:
            plan = _bank_plan(b).get(nth)
        except (fl.FeatureError, money.SaveError, ValueError, KeyError, TypeError, IndexError):
            plan = None                                 
        if plan is None:
            raise fl.FeatureError('not_offered', '%s has no bank rows the game never uses' % guns.NAME[who])
        it, rows, extra = plan
        n0 = money.item_counts(b).get(nth)
        target = it['value'] - extra
        if extra:                                       
             
             
            floor = dict(money._EDIT_START.get() or {})
            floor[who] = max(floor.get(who, 0), n0 + len(rows))
            with money.edit_start(floor):
                b, _ = money.patch(b, [{'inv': nth, 'idx': it['idx'], 'value': it['value'], 'newValue': target}])
            again = _bank_plan(b).get(nth)
            if again is None or again[2] or len(again[1]) != len(rows):
                raise fl.FeatureError('verify_failed')
            rows = again[1]
        n1 = money.item_counts(b).get(nth)
        s = fl.Save(b)
        s.set_text(money.SEC_INV, money._remove_rows(s.text(money.SEC_INV), nth, rows))
        out = s.build()
        after = next((x for x in money.scan(out)['items'] if x['kind'] == 'bank' and x['inv'] == nth), None)
        n2 = money.item_counts(out).get(nth)
        if after is None or after.get('extraRows') or after['value'] != target or n2 != n1 - len(rows) or n2 >= n0:
            raise fl.FeatureError('verify_failed')
        log.append({'what': 'items', 'step': FEATURE, 'character': who, 'from': n0, 'to': n2,
                    'rows': len(rows), 'bankFrom': it['value'], 'bankTo': target, 'experimental': True,
                    'label': 'Unused bank rows taken out (%s): %s inventory slots freed' % (guns.NAME[who], format(n0 - n2, ','))})
        b = out
    return b, log
