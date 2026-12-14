# Save Garage - Copyright (C) 2026 Save Garage contributors - GNU GPL v3; see LICENSE.
 
import featurelib as fl
import guns
import items
import money
import savedit

FEATURE = 'missing_ammo'
SEC = money.SEC_INV
J = money.joaat
M32 = fl.M32
Q = money.K_QTY
SLOT_AMMO = guns.AMMO_SLOT
CHARACTERS, NTH, NAME = guns.CHARACTERS, guns.NTH, guns.NAME
ITEM_LIMIT, ITEM_MAX, ITEM_HEADROOM = money.ITEM_LIMIT, money.ITEM_MAX, money.ITEM_HEADROOM

 
STANDARD = tuple(t for t in savedit.AMMO_TYPES if t in savedit.AMMO_FULL)
 
SPECIAL = {'launched_grenade': 12, 'special_flare': 5, 'special_stun': 12, 'launched_rpg': 5, 'speargun': 10}
 
NONLETHAL = dict(savedit.AMMO_NONLETHAL)
AMOUNT = dict({t: savedit.AMMO_FULL[t] for t in STANDARD}, **SPECIAL, **NONLETHAL)
ORDER = [savedit.AMMO_HASH[t] for t in STANDARD + tuple(SPECIAL) + tuple(NONLETHAL)]
ALL = [h for h in ORDER if savedit.AMMO_ITEMS[h] not in NONLETHAL]       
BY_HASH = {savedit.AMMO_HASH[t]: t for t in AMOUNT}
FULL = {h: AMOUNT[t] for h, t in BY_HASH.items()}              
LABEL = {h: savedit.AMMO_LABELS[t] for h, t in BY_HASH.items()}
ITEM_NAME = {h: 'ammo_launched_spear' if t == 'speargun' else 'ammo_' + t for h, t in BY_HASH.items()}


class _State:
     

    def __init__(self, inv, who):
        try:
            self.view = guns._view(inv, who)
        except fl.FeatureError as e:
            raise fl.FeatureError('ammo_layout' if str(e) == 'guns_layout' else str(e)) from e
        qty = guns._column(inv[money.K_MAIN][Q], False)
        self.rows = {}                                            
        for r in self.view['rows']:
            if r['item'] not in FULL or r['slot'] != SLOT_AMMO:
                continue
            if r['list'] != 1 or r['parent_guid'] != self.view['root'] or r['item'] in self.rows or qty[r['pos']] < 1:
                raise fl.FeatureError('ammo_layout')
            self.rows[r['item']] = {'pos': r['pos'], 'guid': r['guid'], 'qty': qty[r['pos']]}


 
def read(b):
     
    t = fl.Save(b).text(SEC)
    try:
        _, invs = guns._inventories(t)
    except (fl.FeatureError, ValueError, KeyError, TypeError):
        invs = None
    chars = []
    for who, name, nth in CHARACTERS:
        c = {'key': who, 'name': name, 'problem': None, 'items': None, 'itemsFree': None, 'missing': []}
        try:
            if invs is None:
                raise fl.FeatureError('ammo_layout')
            st = _State(invs[nth], who)
        except fl.FeatureError as e:
            c['problem'] = str(e)
            chars.append(c)
            continue
        c['items'] = len(st.view['items'])
        c['itemsFree'] = money.item_cap(c['items'], ITEM_MAX, ITEM_HEADROOM) - c['items']
        for h in ORDER:
            kind = BY_HASH[h]
            if h not in st.rows:
                c['missing'].append({'id': fl.hexid(h), 'type': kind, 'name': ITEM_NAME[h],
                                     'label': LABEL[h], 'full': FULL[h], 'special': kind in SPECIAL,
                                     'nonLethal': kind in NONLETHAL})
        chars.append(c)
    return {'feature': FEATURE, 'characters': chars, 'itemLimit': ITEM_LIMIT, 'itemMax': ITEM_MAX, 'itemSeen': money.ITEM_SEEN,
            'itemHeadroom': ITEM_HEADROOM, 'risk': 'experimental'}


 
def _choice(choice):
     
    if not isinstance(choice, dict) or set(choice) - set(NTH):
        raise fl.FeatureError('bad_request')
    out = {}
    for who in NTH:
        want = choice.get(who)
        if want is None:
            continue
        if want == 'all':
            out[who] = list(ALL)
            continue
        if not isinstance(want, list):
            raise fl.FeatureError('bad_request')
        ids = {items._hex(x) for x in want}                      
        if ids - set(FULL):
            raise fl.FeatureError('not_offered')
        out[who] = [h for h in ORDER if h in ids]
    return out


class _NewRows:
     

    def __init__(self, st, add):
        self.rows = [{'list': 1, 'item': h, 'slot': SLOT_AMMO, 'parent': ('old', st.view['root']), 'qty': FULL[h],
                      'eq': False, 'extra': {}} for h in add]


def _guids(invs):
     
    high, used, low = items._console(invs)
    at = [low]

    def next_guid():
        while True:
            at[0] += 1
            if at[0] > M32:
                raise fl.FeatureError('guid_overflow')
            u = (high << 32) | at[0]
            if u not in used:
                used.add(u)
                return items._signed(u)
    return next_guid


def apply(b, choice):
     
    want = _choice(choice)
    if not any(want.values()):
        return b, []
    s = fl.Save(b)
    t = s.text(SEC)
    top, invs = guns._inventories(t)
    plans = {}
    for who, wanted in want.items():
        st = _State(invs[NTH[who]], who)                          
        add = [h for h in wanted if h not in st.rows]
        if add:
            if money.item_over(len(st.view['items']), len(add), ITEM_MAX, ITEM_HEADROOM, who):
                raise fl.FeatureError('item_limit', money.item_detail(who, len(st.view['items']), len(add), ITEM_MAX, ITEM_HEADROOM))
            plans[who] = (st, add)
    if not plans:
        return b, []
    laid, t1 = {}, t
    try:
        next_guid = _guids(invs)
        for who in sorted(plans, key=lambda w: NTH[w]):           
            st, add = plans[who]
            laid[who] = items._layout(_NewRows(st, add), invs[NTH[who]], next_guid)
        for who in sorted(laid, key=lambda w: -NTH[w]):           
            values, new_parents, new_items, _ = laid[who]
            t1 = items._edit(t1, NTH[who], invs[NTH[who]], values, new_parents, new_items, [])
    except fl.FeatureError as e:
        raise fl.FeatureError('ammo_layout' if str(e) == 'items_layout' else str(e)) from e
    top1, invs1 = guns._inventories(t1)
    if len(invs1) != len(invs) or {k: v for k, v in top1.items() if k != guns.K_INVS} != {k: v for k, v in top.items() if k != guns.K_INVS}:
        raise fl.FeatureError('verify_failed')
    log = []
    for i, (a, z) in enumerate(zip(invs, invs1)):
        who = next((w for w in plans if NTH[w] == i), None)
        if who is None:
            if a != z:
                raise fl.FeatureError('verify_failed')
            continue
        st, add = plans[who]
        values, new_parents, new_items, _ = laid[who]
        items._verify(a, z, who, values, new_parents, new_items, [], None)
        after = _State(z, who)
        for h in add:
            if h not in after.rows or after.rows[h]['qty'] != FULL[h]:
                raise fl.FeatureError('verify_failed')
        n_items = len(st.view['items'])
        for h in add:
            log.append({'what': 'missing_ammo', 'label': '%s (%s)' % (LABEL[h], NAME[who]), 'from': 0, 'to': FULL[h],
                        'character': who, 'type': BY_HASH[h], 'item': fl.hexid(h), 'items': [n_items, n_items + len(add)]})
    s.set_text(SEC, t1)
    return s.build(), log
