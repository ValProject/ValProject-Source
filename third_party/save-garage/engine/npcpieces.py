# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import garmentdata
import itemcatalog
import items
import npcpiecedata as D
import outfitdata

FIT = {'fr1': 'lucia', 'mr1': 'jason'}
 
CONFIRMED = {
    '9300b144': ('PS5', 'GitHub #312'),          
}
 
NOT_SHOWN = {
    '4c172372': ('PS5', 'GitHub #312'),          
    'b709688d': ('PS5', 'GitHub #312'),          
    '42450fce': ('PS5', 'GitHub #312'),          
    '2ed148d2': ('PS5', 'GitHub #312'),          
    '3da3521c': ('PS5', 'GitHub #312'),          
    'e22a2f81': ('PS5', 'GitHub #312'),          
}
MAX_BY = 12


def _heads():
     
    out = {}
    for m in (itemcatalog.TYPES, garmentdata.TYPES, outfitdata.TYPES):
        for k, v in m.items():
            words = v.split()
            for i in range(1, len(words)):
                p = ''.join(words[:i]).lower().replace('-', '')
                if k.startswith(p) and p != k:
                    out.setdefault(p, ' '.join(words[:i]))
    return out


 
EXTRA_HEADS = {'anklets': 'Anklets', 'apron': 'Apron', 'armor': 'Armor', 'badge': 'Badge', 'belt': 'Belt', 'bodyhair': 'Body hair',
               'coat': 'Coat', 'fingernails': 'Fingernails', 'toenails': 'Toenails', 'holsters': 'Holsters', 'lingerie': 'Lingerie',
               'hairaccs': 'Hair accessory', 'hairaccessories': 'Hair accessory', 'neckwear': 'Neckwear', 'pins': 'Pins',
               'vest': 'Vest', 'slings': 'Sling', 'medical': 'Medical', 'beard': 'Beard', 'brows': 'Brows', 'leghair': 'Leg hair',
               'armpithair': 'Armpit hair', 'bodypiercings': 'Body piercings', 'bodychains': 'Body chains', 'teethaccs': 'Teeth',
               'fitted': 'Fitted'}
HEADS = {**EXTRA_HEADS, **_heads()}


def type_name(t):
     
    if not t:
        return None
    for m in (itemcatalog.TYPES, garmentdata.TYPES, outfitdata.TYPES):
        if t in m:
            return m[t]
    for n in range(len(t) - 1, 1, -1):
        h = HEADS.get(t[:n])
        if h:
            return '%s %s' % (h, t[n:])
    return t.capitalize()


def _hex(kit):
    if isinstance(kit, int):
        return '%08x' % kit
    return str(kit or '').lower().removeprefix('0x').zfill(8)


def info(kit):
     
    x = _hex(kit)
    p = D.PIECES.get(x)
    if not p:
        return None
    try:
        if int(x, 16) in items.ITEMS:
            return None
    except ValueError:
        return None
    model, group, ix = p
    people = [D.PEOPLE[i] for i in ix]
    t, fit = (model.split('_')[0], model.split('_')[1]) if model else (None, None)
    who = FIT.get(fit)
    if not who:                                       
        bodies = {b for _, b in people if b in FIT.values()}
        who = bodies.pop() if len(bodies) == 1 and not fit else None
    by = [n for n, _ in people]
    tn = type_name(t)
    c = CONFIRMED.get(x)
    return {'id': x, 'model': model or None, 'type': t, 'typeName': tn,
            'name': ('%s (%s)' % (tn, by[0]) if len(by) == 1 else tn) if tn else None,
            'fit': fit, 'who': [who] if who else [], 'otherBody': bool(fit) and fit not in FIT, 'group': group,
            'by': by[:MAX_BY], 'byCount': len(by), 'suits': [n for n, b in people if who and who in b.split('/')][:MAX_BY],
            'confirmed': {'platform': c[0], 'ref': c[1]} if c else None, 'slotOk': False}
