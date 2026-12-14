# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import featurelib as fl
import guns
import itemnames
import items
import money

FEATURE = 'consumables'
SEC = money.SEC_INV
J = money.joaat
M32 = fl.M32
Q = money.K_QTY
POCKET = J('slotid_pocket')
CHARACTERS, NTH, NAME = guns.CHARACTERS, guns.NTH, guns.NAME
ITEM_LIMIT, ITEM_MAX, ITEM_HEADROOM = money.ITEM_LIMIT, money.ITEM_MAX, money.ITEM_HEADROOM
NAMES = {}                                                        


def _c(key, item, most):
     
    h = item if isinstance(item, int) else J(item)
    if not isinstance(item, int):
        NAMES[h] = item
    return key, h, most


 
CONSUMABLES = (_c('adrenaline', 'consumable_pocket_bullshark_001', 3),
               _c('zombix', 'consumable_pocket_pills_001', 5),
               _c('cigarettes', 'consumable_pocket_cigarettes_001', 40),
               _c('cigar', 'consumable_pocket_cigars_001', 3),
               _c('vape', 'consumable_pocket_vape_001', 2),
               _c('joint', 'consumable_pocket_weed_420', 1),
               _c('manifestick', 'consumable_pocket_manifestick_001', 5),
               _c('manifestick_pure', 'consumable_pocket_manifestick_002', 5),
               _c('coke', 0x86c4f67d, 1))                          
 
EXPERIMENTAL = (_c('trauma_kit', 'consumable_pocket_trauma_kit_001', 10),
                _c('first_aid_kit', 'consumable_pocket_first_aid_kit_001', 10),
                _c('energy_bar', 'consumable_pocket_health_bar_001', 10),
                _c('vet_pills', 'consumable_pocket_vet_pills_001', 2),
                _c('pet_snacks', 'consumable_pocket_petsnack_001', 10))
ALL = CONSUMABLES + EXPERIMENTAL
ORDER = [h for _, h, _ in CONSUMABLES]                            
EXP = frozenset(h for _, h, _ in EXPERIMENTAL)
MOST = {h: most for _, h, most in ALL}
 
GAME_TEXT = {0x86c4f67d: 'Coke Baggie', 0x5d2bdb2e: 'Trauma Kit', 0xd2801c3f: 'First Aid Kit', 0x71368dcf: 'Energy Bar',
             0xa6d437af: 'Veterinary Pills', 0x98c9086d: 'Pet Snacks x10'}
LABEL = {h: itemnames.ITEM_LABELS.get(h) or GAME_TEXT[h] for _, h, _ in ALL}


class _State:
     

    def __init__(self, inv, who):
        try:
            self.view = guns._view(inv, who)
        except fl.FeatureError as e:
            raise fl.FeatureError('consumables_layout' if str(e) == 'guns_layout' else str(e)) from e
        qty = guns._column(inv[money.K_MAIN][Q], False)
        self.parents = {g & items.U64 for g in guns._column(inv[money.K_PARENTS], False)}    
        self.rows = {}                                            
        for r in self.view['rows']:
            if r['item'] not in MOST or r['slot'] != POCKET:
                continue                                          
            if r['list'] != 1 or r['parent_guid'] != self.view['root'] or r['item'] in self.rows or qty[r['pos']] < 1:
                raise fl.FeatureError('consumables_layout')
            self.rows[r['item']] = {'pos': r['pos'], 'guid': r['guid'], 'qty': qty[r['pos']]}

    def value(self, h):
        row = self.rows.get(h)
        return row['qty'] if row else 0


 
def read(b):
     
    t = fl.Save(b).text(SEC)
    try:
        _, invs = guns._inventories(t)
    except (fl.FeatureError, ValueError, KeyError, TypeError):
        invs = None
    chars = []
    for who, name, nth in CHARACTERS:
        c = {'key': who, 'name': name, 'problem': None, 'items': None, 'itemsFree': None, 'consumables': []}
        try:
            if invs is None:
                raise fl.FeatureError('consumables_layout')
            st = _State(invs[nth], who)
        except fl.FeatureError as e:
            c['problem'] = str(e)
            chars.append(c)
            continue
        c['items'] = len(st.view['items'])
        c['itemsFree'] = money.item_cap(c['items'], ITEM_MAX, ITEM_HEADROOM) - c['items']
        for key, h, most in ALL:
            v = st.value(h)
            state = 'add' if h not in st.rows else 'raise' if v < most else 'full' if v == most else 'over'
            c['consumables'].append({'id': fl.hexid(h), 'key': key, 'name': NAMES.get(h), 'label': LABEL[h], 'value': v, 'max': most,
                                     'state': state, 'experimental': h in EXP})
        chars.append(c)
    return {'feature': FEATURE, 'characters': chars, 'itemLimit': ITEM_LIMIT, 'itemMax': ITEM_MAX, 'itemSeen': money.ITEM_SEEN,
            'itemHeadroom': ITEM_HEADROOM, 'risk': 'experimental'}


 
def _target(v):
     
    if v == 'max':
        return v
    if isinstance(v, bool) or not isinstance(v, int) or v < 0:
        raise fl.FeatureError('bad_request')
    return v


def _choice(choice):
     
    if not isinstance(choice, dict) or set(choice) - set(NTH):
        raise fl.FeatureError('bad_request')
    out = {}
    for who in NTH:
        want = choice.get(who)
        if want is None:
            continue
        if want == 'all':
            out[who] = {h: 'max' for h in ORDER}
            continue
        if isinstance(want, list):
            want = {x: 'max' for x in want} if all(isinstance(x, str) for x in want) else None
        if not isinstance(want, dict):
            raise fl.FeatureError('bad_request')
        wish = {}
        for x, v in want.items():
            wish[items._hex(x)] = _target(v)                     
        if set(wish) - set(MOST):
            raise fl.FeatureError('not_offered')
        out[who] = {h: wish[h] for _, h, _ in ALL if h in wish}
    return out


class _NewRows:
     

    def __init__(self, st, add):
        self.rows = [{'list': 1, 'item': h, 'slot': POCKET, 'parent': ('old', st.view['root']), 'qty': n, 'eq': False,
                      'extra': {}} for h, n in add]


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


def _set_quantities(t, nth, changes):
     
    s0, _ = fl.walk(t, fl.CODE, fl.key(SEC), guns.K_INVS)
    a, _ = fl.elements(t, s0)[nth]
    ms, _ = fl.member(t, a, money.K_MAIN)
    qs, _ = fl.member(t, ms, Q)
    span, toks = fl.typed_values(t, qs)
    if span is None:
        raise fl.FeatureError('consumables_layout')
    for pos, (old, new) in changes.items():
        if not 0 <= pos < len(toks) or toks[pos] != b'%d' % old:
            raise fl.FeatureError('verify_failed')
        toks[pos] = b'%d' % new
    return t[:span[0]] + b','.join(toks) + t[span[1]:]


def _only_quantities(old_inv, new_inv, changes):
     
    if list(new_inv) != list(old_inv) or any(new_inv[k] != old_inv[k] for k in old_inv if k != money.K_MAIN):
        raise fl.FeatureError('verify_failed')
    om, nm = old_inv[money.K_MAIN], new_inv[money.K_MAIN]
    if list(nm) != list(om) or any(nm[k] != om[k] for k in om if k != Q) or nm[Q].get('$content') != om[Q].get('$content'):
        raise fl.FeatureError('verify_failed')
    ov, nv = guns._column(om[Q], False), guns._column(nm[Q], False)
    if len(nv) != len(ov) or any(nv[i] != (changes[i][1] if i in changes else ov[i]) for i in range(len(ov))):
        raise fl.FeatureError('verify_failed')


def _plan(st, wish):
     
    change, set_, add, drop = {}, {}, [], []
    for h, t in wish.items():
        cur = st.value(h)
        new = (MOST[h] if cur < MOST[h] else cur) if t == 'max' else t
        if new == cur:
            continue
        if new > MOST[h]:
            raise fl.FeatureError('bad_request', '%s: %d asked, at most %d' % (LABEL[h], new, MOST[h]))
        row = st.rows.get(h)
        if row is None:
            add.append((h, new))
        elif new == 0:
            if row['guid'] & items.U64 in st.parents:
                raise fl.FeatureError('consumables_layout')      
            drop.append(row['pos'])
        else:
            set_[row['pos']] = (cur, new)
        change[h] = (cur, new)
    return change, set_, add, sorted(drop)


def _same_outside(top, invs, top2, invs2, edited):
     
    if len(invs2) != len(invs) or {k: v for k, v in top2.items() if k != guns.K_INVS} != {k: v for k, v in top.items() if k != guns.K_INVS}:
        raise fl.FeatureError('verify_failed')
    for i, (a, z) in enumerate(zip(invs, invs2)):
        if i not in edited and a != z:
            raise fl.FeatureError('verify_failed')


def apply(b, choice):
     
    want = _choice(choice)
    if not any(want.values()):
        return b, []
    s = fl.Save(b)
    t = s.text(SEC)
    top, invs = guns._inventories(t)
    plans = {}
    for who, wish in want.items():
        st = _State(invs[NTH[who]], who)                          
        change, set_, add, drop = _plan(st, wish)
        if change:
            n = len(st.view['items'])
            if money.item_over(n, len(add) - len(drop), ITEM_MAX, ITEM_HEADROOM, who):    
                raise fl.FeatureError('item_limit', money.item_detail(who, n - len(drop), len(add), ITEM_MAX, ITEM_HEADROOM))
            plans[who] = (st, change, set_, add, drop)
    if not plans:
        return b, []
    edited = {NTH[w] for w in plans}
    order = sorted(plans, key=lambda w: -NTH[w])                  
     
    t1 = t
    for who in order:
        if plans[who][2]:
            t1 = _set_quantities(t1, NTH[who], plans[who][2])
    top1, invs1 = guns._inventories(t1)
    _same_outside(top, invs, top1, invs1, edited)
    for who in plans:
        _only_quantities(invs[NTH[who]], invs1[NTH[who]], plans[who][2])
    next_guid = _guids(invs1)                                     
     
    t2 = t1
    for who in order:
        if plans[who][4]:
            t2 = items._drop_edit(t2, NTH[who], invs1[NTH[who]], {1: set(plans[who][4])})
    top2, invs2 = guns._inventories(t2)
    _same_outside(top, invs, top2, invs2, edited)
    for who in plans:
        if plans[who][4]:
            items._drop_verify(invs1[NTH[who]], invs2[NTH[who]], who, {1: set(plans[who][4])})
        elif invs1[NTH[who]] != invs2[NTH[who]]:
            raise fl.FeatureError('verify_failed')
     
    laid, t3 = {}, t2
    try:
        for who in sorted(plans, key=lambda w: NTH[w]):
            st, _, _, add, _ = plans[who]
            if add:
                laid[who] = items._layout(_NewRows(st, add), invs2[NTH[who]], next_guid)
        for who in sorted(laid, key=lambda w: -NTH[w]):
            values, new_parents, new_items, _ = laid[who]
            t3 = items._edit(t3, NTH[who], invs2[NTH[who]], values, new_parents, new_items, [])
    except fl.FeatureError as e:
        raise fl.FeatureError('consumables_layout' if str(e) == 'items_layout' else str(e)) from e
     
    top3, invs3 = guns._inventories(t3)
    _same_outside(top, invs, top3, invs3, edited)
    log = []
    for who in sorted(plans, key=lambda w: NTH[w]):
        a, z = invs2[NTH[who]], invs3[NTH[who]]
        st, change, _, add, drop = plans[who]
        if who in laid:
            values, new_parents, new_items, _ = laid[who]
            items._verify(a, z, who, values, new_parents, new_items, [], None)
        elif a != z:
            raise fl.FeatureError('verify_failed')
        after = _State(z, who)
        for _, h, _ in ALL:                                       
            if after.value(h) != change.get(h, (None, st.value(h)))[1]:
                raise fl.FeatureError('verify_failed')
        n_items = len(st.view['items'])
        for h, (cur, new) in change.items():
            log.append({'what': 'consumables', 'label': '%s (%s)' % (LABEL[h], NAME[who]), 'from': cur, 'to': new,
                        'character': who, 'item': fl.hexid(h), 'added': cur == 0, 'removed': new == 0,
                        'items': [n_items, n_items + len(add) - len(drop)], 'experimental': h in EXP})
    s.set_text(SEC, t3)
    return s.build(), log
