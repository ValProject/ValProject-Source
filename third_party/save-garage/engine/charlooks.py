# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
import os
import re

import barber as BB
import barberdata as BD
import charlookscache as CC
import charlooksdata as C
import charlooksnpc as NPC
import charlooksworn as CW
import featurelib as fl
import guns
import hairdata
import items
import money
import nikolookdata as NK
import outfitdata as D
import player as P
import storyhair as SH

FEATURE = 'charlooks'
LOOKS, K_OUTFITS, K_SAVED, K_KITS, K_KIT, K_STATE = P.LOOKS, P.K_OUTFITS, P.K_SAVED, P.K_KITS, P.K_KIT, P.K_KIT_STATE
BASE = '%08x' % P.KIT_BASE
WHO = ('lucia', 'jason')
GROUPS = ('face', 'hair', 'body')
OUTFIT_SLOTS = frozenset(int(x, 16) for x in D.OUTFIT_SLOTS)
GROUP = {'head': 'face', 'eyes': 'face', 'eyecaps': 'face', 'teeth': 'face', 'brows': 'face', 'lashes': 'face',
         'overlay': 'face', 'complexion': 'face', 'decal': 'face',
         'hair': 'hair', 'haircolour': 'hair',
         'hands': 'body', 'feet': 'body', 'build': 'body', 'shape': 'body', 'tattoo': 'body'}
HEAD_ROLES = ('head', 'eyes')
KIT = SH.KIT                                               
HEX = re.compile(r'^[0-9a-f]{8}$')
 
 
 
 
 
OWN_LOOK = {
    'lucia': {'face': ['adb206b7', '9b098d4e', '144e6ee3', '9a20772d', '2e50b2e8', '5305781b', '9df06b83', '446b58a5',
                       '57a44e85', '6b138f66', '568c336a', '311dcee0', '20b0fcc8', '117d2b10', '09ee558b', '3556a951',
                       'c59b1098'],
              'hair': ['c3705dc9', 'b9691420', '776b20b8', '72c83830'],
              'body': ['07d27af3', '492eee75', 'c4a50ff5', '5ba5864b']},
    'jason': {'face': ['bf43d9dd', '90355d25', '1ffa54dc', '9bb292b4', '025f155a', '1f9f4954', '0a10293e', '404369b4',
                       '4763f298', '879757f2', '97cea2b6', '9b355f82', 'af03009b', 'af85056d', '55a08b23', '32fe9e34',
                       'b543c553'],
              'hair': ['cce8414e', '1aa4451f', '38c92bd2', 'bb795106', 'bdbfef4d', 'ca00e972'],
              'body': ['b9bab173', '25789079']}}
 
 
 
OUTFIT_STATES = frozenset({BASE, '0ca9532a', '1e2f0834', '9ed83011', 'a03cdd16', 'cf0f312f', '7374b376', 'f8a80346'})
 
 
WORN = 0x9d26590d                                           
K_ACTIVE, K_LAST, K_CACHE = '$0x6a7e136d', '$0x8272bc03', '$0xcabbe057'
PARTS = GROUPS + ('outfit',)                                
CACHE_A, CACHE_B, CACHE_N = 12, 10, 23                      
EMPTY_ENTRY = (b'{"$0x65121749":{"$data":"0x00000000"},"$0x080eec39":{"$data":"0x00000000"},"$0xebacf18c":[],'
               b'"$0xb53667be":{"$data":"0x00000000"},"$0x5ecf9331":{"$data":"0x00000000"},"$0xc4d75d79":255,'
               b'"$0xf4fb3dec":255,"$0xab5d2a85":255,"$0xa41d353b":15,"$0xe13ebaf8":{"$data":"0x00000000"},'
               b'"$0x12f85293":[],"$0x9a289423":[]}')
KEEP_ROLES = frozenset({'overlay', 'eyecaps', 'teeth', 'decal', 'tattoo'})    
KEEP_KITS = frozenset({'c4a50ff5', '776b20b8', '72c83830'})   
 
 
 
 
OWN_KEEP = {'lucia': KEEP_KITS, 'jason': frozenset(k for k, r in C.OWN['jason'].items() if r == 'haircolour')}
OWN_BARBER = {'lucia': (), 'jason': ('colour', 'beardColour', 'shade')}
OWN_ONE = ('eyecaps', 'teeth')                              
CW_CACHE = {k: v.encode() for d in CW.LOOKS.values() for k, v in d['cache'].items()}
CW_LOOK = {k for d in CW.LOOKS.values() for g in GROUPS for k, _ in d[g]}
CW_OUTFIT = {k for d in CW.LOOKS.values() for k, _ in d['outfit']}
CW_NOTE = 'Matches a save confirmed working on PS5 and Xbox.'
 
 
 
 
PROVEN = frozenset({('lucia', 'mandy'), ('lucia', 'vicki'), ('lucia', 'tal_sr'), ('lucia', 'valentina')})


def proven(p):
     
    return (p.get('who'), p.get('id')) in PROVEN


 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
PLAYER_CONFIRMED = {
    'hitman': {'who': 'jason', 'platform': 'PS5', 'label': 'Confirmed on PS5 (community)',
               'note': 'Load the edited slot from Load Game to see it', 'source': 'a community-confirmed recipe (PS5)'},
    'andrea': {'who': 'lucia', 'platform': 'PS5', 'note': '',
               'source': 'Discord #general, 12 Dec 2026: sayfifty, profentleaner (PS5, 1.59.x)'},
    'drequan': {'who': 'jason', 'platform': 'PS5', 'note': '',
                'source': 'Discord, 12 Dec 2026: im.fam, profentleaner (PS5), doixmegatron (1.59.x)'},
    'nicole': {'who': 'lucia', 'platform': 'PS5', 'note': 'Some players see scars and smudged make-up on her',
               'source': 'Discord, 12 Dec 2026: sayfifty, nametape, raylynx, sixsen7 (PS5, 1.59.x)'},
}


def player_confirmed(p):
     
    e = PLAYER_CONFIRMED.get(p.get('id'))
    if not isinstance(e, dict) or p.get('id') == 'own' or (e.get('who') and e['who'] != p.get('who')):
        return None
    out = {k: str(e.get(k) or '') for k in ('platform', 'note', 'source')}
    return {**out, 'label': str(e['label'])} if e.get('label') else out


def _players(entry, p):
     
    pc = player_confirmed(p)
    return {**entry, 'playerConfirmed': pc} if pc else entry


 
 
 
 
 
 
 
SAVE_ROLES = {'17438c7f': 'bodydecal', '3ad03430': 'skinset'}
GROUP.update({'bodydecal': 'body', 'skinset': 'body'})
ROLES = {**{k: r for r, ks in NPC.ROLES.items() for k in ks.split()}, **C.ROLES, **SAVE_ROLES}
 
 
 
WORN_ROLES = ('head', 'eyes', 'hands', 'feet', 'lashes', 'hair', 'eyecaps', 'teeth', 'overlay', 'decal', 'tattoo')
ZONE_ROLES = ('head', 'eyes', 'hair', 'hands', 'feet', 'lashes', 'eyecaps', 'teeth')    
 
 
 
 
JASON_WORN_ROLES = ('hair', 'brows', 'feet', 'hands', 'head', 'eyes', 'bodydecal', 'lashes', 'eyecaps', 'teeth', 'overlay',
                    'decal', 'tattoo')
JASON_ZONE_ROLES = ('hair', 'brows', 'head', 'eyes', 'feet', 'hands', 'bodydecal', 'lashes', 'eyecaps', 'teeth')


def worn_roles(who):
    return JASON_WORN_ROLES if who == 'jason' else WORN_ROLES


def zone_roles(who):
    return JASON_ZONE_ROLES if who == 'jason' else ZONE_ROLES


 
 
 
 
 
 
 
SAVE_LOOKS = {
    ('jason', 'kyle_monster'): {'face': ['f859b0c3', '01cf8d8c', '647fada3', 'bf43d9dd', '36b6a071', 'e7a02faa'],
                                'hair': ['44c7c716'], 'body': ['fb235731', '47c590ab', '17438c7f', '3ad03430']},
}
 
 
 
 
 
 
 
 
 
 
 
 
 
 
 
LOOK_PIECES = {
    ('jason', 'tal_kb'): {'kits': [('958612ae', BASE)], 'slots': ('a94cdcc3',),
                          'label': 'Kodak’s chain, in the outfit he wears',
                          'note': 'Kodak’s chain can go on with this look: tick it under What to change. It goes '
                                  'into the outfit Jason has on, in place of a necklace he wears there. His other '
                                  'clothes stay. Not tested on a PS5 yet.',
                          'rest': 'Only the chain: Kodak’s T-shirt, shorts, sneakers, watch and rings are pieces only '
                                  'he wears, and Save Garage can’t check the game’s drawing data for them, so Jason '
                                  'keeps his own clothes. To change those with this look, use Wear it now with this '
                                  'look in the Outfit editor.'},
}
PIECE_KITS = frozenset(k for d in LOOK_PIECES.values() for k, _ in d['kits'])
GEN_CACHE = {k: v.encode() for k, v in CC.entries().items()}
 
 
SAVE_CACHE = {k: v.encode() for d in getattr(CW, 'JASON', {}).values() for k, v in d['cache'].items()}
 
 
 
COMMUNITY = {
    ('lucia', 'nicole'): {'name': 'Nicole', 'about': 'From a community save by 1djj'},
}
_CM = {(d['who'], k.partition('/')[2]): d for k, d in getattr(CW, 'COMMUNITY', {}).items()}
 
 
 
 
LEGACY = {key: {k for g in GROUPS for k, _ in d[g] if k not in C.OWN[key[0]]} for key, d in _CM.items()
          if key not in COMMUNITY}
 
 
 
 
 
 
 
RECIPE = {('jason', 'hitman'): NK}
RECIPE_GROUPS = {('jason', 'hitman'): {
    'face': ['170f2941', '8ef98587', '934d0ddf', '8989f992', '29cc4614'],
    'hair': ['053530ba', '567b2746', 'a0230adc'],
    'body': ['8c352341', '6326fdcb', 'c03ab001', '75d96b01'],
    'outfit': ['0e88fd75', 'c13e6c56', '38c22bfa', 'd770593c']}}
RECIPE_KEEP = {('jason', 'hitman'): ('6f26d753', '76978833', 'b2024167', 'c8c73da0')}


def _recipe_check():
    for key, nk in RECIPE.items():
        own = C.OWN[key[0]]
        mine = [k for g in RECIPE_GROUPS[key].values() for k in g]
        lists = {k for ks in nk.RECORDS.values() for k in ks}
        if (len(mine) != len(set(mine)) or set(mine) | set(RECIPE_KEEP[key]) | {nk.TEE} != {k for k in lists if k not in own}
                or nk.RECORDS[nk.ACTIVE][2] != nk.HEAD or nk.RECORDS[nk.ACTIVE][-1] != nk.TEE):
            raise ValueError('recipe groups')


_recipe_check()
 
 
COMMUNITY_CACHE = {k: v.encode() for (who, _), d in _CM.items() for k, v in d['cache'].items()
                   if k not in GEN_CACHE and k not in C.OWN[who]}
ALL_CACHE = {**GEN_CACHE, **SAVE_CACHE, **COMMUNITY_CACHE, **CW_CACHE}    


def _unpack(s):
    return [[x[:8], x[9:] if len(x) > 8 else BASE] for x in s.split()]


def _npc():
    for pid, model, who, kind, name, n, face, hair, body, outfit in NPC.LOOKS:
        yield {'id': pid, 'model': model, 'who': who, 'fit': 'fr1' if who == 'lucia' else 'mr1', 'name': name, 'about': '',
               'src': 'gen', 'gen': True, 'kind': kind, 'outfits': n, 'face': _unpack(face), 'hair': _unpack(hair),
               'body': _unpack(body), 'outfit': _unpack(outfit)}


def worn_candidates(p):
     
    if p.get('cw') or p['id'] == 'own' or p.get('src') == 'story':
        return []
    own, order = C.OWN[p['who']], worn_roles(p['who'])
    kits = [(k, s) for g in GROUPS for k, s in p.get(g) or [] if k not in own and ROLES.get(k) in order]
    return [list(x) for x in sorted(kits, key=lambda x: order.index(ROLES[x[0]]))]


def face_only(p):
     
    if p.get('kind') == 'people':
        return False
    own = C.OWN[p['who']]
    return not any(ROLES.get(k) in ('hands', 'feet') and k not in own for k, _ in p.get('body') or [])


def worn_of(p):
     
    return [x for x in worn_candidates(p) if x[0] in ALL_CACHE]


 
SKIN_ROLES = frozenset({'hands', 'feet', 'complexion', 'overlay', 'skinset'})
SKIN_NOTE = 'Skin may not match this character in game (not confirmed on a PS5).'


def _role(who, kit):
    return C.OWN[who].get(kit) or ROLES.get(kit)


def skin_unsure(p):
     
    if p.get('cw') or p.get('id') == 'own' or p.get('src') in ('own', 'story', 'save', 'community') or proven(p):
        return False
    own = C.OWN[p['who']]
    return any(ROLES.get(k) in SKIN_ROLES and k not in own for g in GROUPS for k, _ in p.get(g) or [])


def own_skin(p):
     
    who = p['who']
    keep = lambda x: _role(who, x[0]) not in SKIN_ROLES                        
    return {**p, **{g: [list(x) for x in p.get(g) or [] if keep(x)] for g in GROUPS},
            'worn': [list(x) for x in p.get('worn') or [] if keep(x)], 'ownSkin': True}


def skin_fill(who, group):
     
    out = {}
    for k in OWN_LOOK[who].get(group, ()):
        r = C.OWN[who].get(k)
        if r in SKIN_ROLES and r not in KEEP_ROLES and k not in OWN_KEEP[who]:
            out.setdefault(r, []).append(k)
    return out


def _presets():
    out = {}
    for p in C.PRESETS:
        w = CW.LOOKS.get(p['id']) if p['who'] == 'lucia' else None
        if w:                                               
            p = {**p, 'src': 'save', 'confirmed': True, 'cw': True, 'note': CW_NOTE,
                 **{g: [list(x) for x in w[g]] for g in GROUPS + ('worn', 'outfit')}, 'looked': list(w.get('looked', []))}
        elif p['src'] != 'story':                           
            p = {**p, 'worn': worn_of(p), 'faceOnly': face_only(p)}
        out[(p['who'], p['id'])] = p
    gen = {(p['who'], p['id']): p for p in _npc()}
    for key, nk in RECIPE.items():                          
        g, rg = gen.get(key), RECIPE_GROUPS[key]
        if not g or key in out:
            continue
        out[key] = {**g, 'name': 'Niko Bellic', 'about': '', 'src': 'community', 'gen': False, 'cw': True,
                    'community': True, 'recipe': True, 'whole': True, 'faceOnly': False,
                    **{x: [[k, nk.STATE] for k in rg[x]] for x in GROUPS + ('outfit',)},
                    'worn': [[k, nk.STATE] for k in nk.RECORDS[nk.ACTIVE] if k not in C.OWN[key[0]]],
                    'zone': [], 'after': [], 'looked': [], 'cache': {}}
    for key, w in _CM.items():                              
        g, c = gen.get(key), COMMUNITY.get(key)
        if not g or not c or key in out:
            continue
        out[key] = {**g, 'name': c['name'], 'about': c['about'], 'src': 'community', 'gen': False, 'cw': True,
                    'community': True, 'faceOnly': False, **{x: [list(y) for y in w[x]] for x in GROUPS + ('worn', 'outfit')},
                    'zone': list(w['zone']), 'after': list(w['after']), 'looked': list(w['looked']),
                    'cache': {k: v.encode() for k, v in w['cache'].items() if k in ALL_CACHE}}
    for p in gen.values():                                  
        fix = SAVE_LOOKS.get((p['who'], p['id']))
        if fix:                                             
            p.update({g: [[k, BASE] for k in fix[g]] for g in GROUPS}, save=True)
        p['worn'], p['faceOnly'] = worn_of(p), face_only(p)
        pc = LOOK_PIECES.get((p['who'], p['id']))
        if pc:                                              
            p['pieces'] = [list(x) for x in pc['kits']]
        out.setdefault((p['who'], p['id']), p)
    for who in WHO:
        out[(who, 'own')] = {'id': 'own', 'who': who, 'name': P.NAME[who], 'model': ('player_story000_00' if who == 'lucia'
                                                                                     else 'player_story000_01'),
                             'src': 'own', **{g: [[k, BASE] for k in OWN_LOOK[who][g]] for g in GROUPS}, 'outfit': []}
    return out


PRESETS = _presets()
_PRESET_KITS = {}                                           
for _p in PRESETS.values():
    for _g in GROUPS:
        for _k, _s in _p[_g]:
            _PRESET_KITS.setdefault(_k, _g)
 
 
WORN_KITS = CW_LOOK | {k for p in PRESETS.values() if not p.get('cw') for k, _ in p.get('worn') or []} | {
    k for p in PRESETS.values() if p.get('community') for g in GROUPS for k, _ in p[g] if k not in C.OWN[p['who']]} | (
    PIECE_KITS) | {k for ks in LEGACY.values() for k in ks}    
_ZRANK, _ARANK = {}, {}                                    
for _d in CW.LOOKS.values():
    for _i, _k in enumerate(_d['zone']):
        _ZRANK.setdefault(_k, _i)
    for _i, _k in enumerate(_d['after']):
        _ARANK.setdefault(_k, _i)
_HAIR = (SH.STORY_STYLE_IDS | hairdata.STYLES | hairdata.COLOURS | {SH.STORY_COLOUR}
         | {int(x, 16) for x in BD.ALL_STYLES} | {int(x, 16) for x in BD.ALL_COLOURS})
_FACE = BB.BROW_IDS | BB.LASH_IDS
_BEARD = BB.BEARD_KITS | set(BB.BC_ITEMS) | set(BB.BC_SUBS) | {int(x, 16) for x in BD.ALL_BEARD_COLOURS}


def group_of(who, kit):
     
    r = C.OWN[who].get(kit) or ROLES.get(kit)
    if r:
        return GROUP[r]
    if kit in _PRESET_KITS:
        return _PRESET_KITS[kit]
    h = int(kit, 16)
    if who == 'jason' and h in _BEARD:             
        return 'face'
    e = items.ITEMS.get(h)
    if e and e['k'] == 'hair':
        return 'face' if who == 'jason' and int(e['s'], 16) in (BB.SLOT['beard'], BB.SLOT['beardColour']) else 'hair'
    if h in _HAIR:
        return 'hair'
    if h in _FACE or (who == 'jason' and h in _BEARD):
        return 'face'
    return None


GROOMING = {'jason': ('brows', 'overlay'), 'lucia': ('brows', 'lashes')}    


def grooming(who, kit):
     
    r = C.OWN[who].get(kit)
    if r in GROOMING[who]:
        return r
    if who == 'jason':
        return 'brows' if HEX.match(kit or '') and int(kit, 16) in _BEARD else None
    k = _bkind(who, kit)
    return k if k in ('brows', 'lashes') else None


def own_grooming_out(who, kits, p):
     
    brings = {ROLES.get(k) for k, _ in p.get('face') or [] if k not in C.OWN[who]}
    mine = {k for k, _ in p.get('worn') or []}           
    return [(k, s) for k, s in kits if k in mine or not (grooming(who, k) and (who == 'jason' or grooming(who, k) in brings))]


_BRINGS = {}


def _brings(who, p):
     
    key = (who, p.get('id'), bool(p.get('ownSkin')))
    if key not in _BRINGS:
        kits = {k for g in GROUPS for k, _ in p.get(g) or []}
        kinds = {_bkind(who, k) for k in kits} - {None}
        if 'beardColour' in kinds or 'shade' in kinds:        
            kinds |= {'beardColour', 'shade'}
        _BRINGS[key] = (kits, {C.OWN[who].get(k) or ROLES.get(k) for k in kits}, kinds)
    return _BRINGS[key]


def keeps_own(who, kit, preset):
     
    kits, roles, kinds = _brings(who, preset)
    if kit in kits:
        return False
    r = C.OWN[who].get(kit)
    if r in SKIN_ROLES and preset.get('ownSkin'):         
        return True
    if r in OWN_ONE:
        return r not in roles
    if r in KEEP_ROLES or kit in OWN_KEEP[who]:
        return True
    k = _bkind(who, kit)
    return k in OWN_BARBER[who] and k not in kinds


def look_group(who, kit, preset):
     
    if preset.get('confirmed'):
        if kit in KEEP_KITS or C.OWN[who].get(kit) in KEEP_ROLES:
            return None
        return group_of(who, kit)
    g = group_of(who, kit)
    if g is None or preset.get('id') == 'own' or preset.get('src') in ('own', 'story'):
        return g
    return None if keeps_own(who, kit, preset) else g


def is_head(who, kit):
    return (C.OWN[who].get(kit) or ROLES.get(kit)) in HEAD_ROLES


def _entry(t, who):
    try:
        s, _ = fl.walk(t, fl.CODE, fl.key(LOOKS), K_OUTFITS)
        mine = []
        for a, _ in fl.elements(t, s):
            if t[a] != ord('{'):
                continue
            m = {k: (vs, ve) for k, vs, ve in fl.members(t, a)}
            if '$key' in m and t[slice(*m['$key'])] == b'"0x%08x"' % P.OUTFIT_KEY[who]:
                mine.append(m)
    except (fl.FeatureError, KeyError, IndexError, ValueError) as e:
        raise fl.FeatureError('looks_layout', 'entry') from e
    if len(mine) != 1:
        raise fl.FeatureError('looks_layout', 'entry_missing' if not mine else 'entry_twice')
    m = mine[0]
    if K_SAVED not in m or t[m[K_SAVED][0]] != ord('['):
        raise fl.FeatureError('looks_layout', 'records')
    return m


def records(t, who):
     
    m = _entry(t, who)
    out = []
    for ra, _ in fl.elements(t, m[K_SAVED][0]):
        if t[ra] != ord('{'):
            continue
        rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)}
        key = re.fullmatch(rb'"0x([0-9a-f]{8})"', t[slice(*rm.get('$key', (0, 0)))])
        if not key or K_KITS not in rm or t[rm[K_KITS][0]] != ord('['):
            continue
        slot = int(key.group(1), 16)
        if slot in OUTFIT_SLOTS or slot == WORN:                  
            continue
        kits, odd = [], False
        for ka, kz in fl.elements(t, rm[K_KITS][0]):
            k = KIT.fullmatch(t[ka:kz])
            if k:
                kits.append((k.group(1).decode(), k.group(2).decode()))
            else:
                odd = True
                hx = re.search(rb'"0x([0-9a-f]{8})"', t[ka:kz])       
                kits.append((hx.group(1).decode() if hx else '', None))
        if any(is_head(who, k) for k, _ in kits):
            out.append((slot, rm[K_KITS], None if odd else kits))
    return out


def kept(who, kits):
    return [(k, s) for k, s in kits if group_of(who, k) is None]


def reskin(who, kits, preset, parts):
     
    out, done, put = [], set(), set()
    mine = preset.get('ownSkin')
    has = {C.OWN[who].get(k) for k, _ in kits if k not in OWN_KEEP[who]} if mine else set()
    for k, s in kits:
        g = look_group(who, k, preset)
         
         
        mark = (g is None and mine and C.OWN[who].get(k) in SKIN_ROLES - KEEP_ROLES and k not in OWN_KEEP[who]
                and group_of(who, k) in parts)
        if g in parts or mark:
            gg = group_of(who, k) if mark else g
            if gg not in done:
                done.add(gg)
                put.update(range(len(out), len(out) + len(preset[gg])))
                out += [(x, y) for x, y in preset[gg]]
                if mine:
                    out += [(x, BASE) for r, xs in skin_fill(who, gg).items() if r not in has for x in xs]
            if not mark:
                continue
        out.append((k, s))
    brought = {kind for kind in BB.DOUBLED if any(_bkind(who, out[i][0]) == kind for i in put)}
    if brought:                                     
        out = [x for i, x in enumerate(out) if i in put or _bkind(who, x[0]) not in brought or group_of(who, x[0]) is None]
    return out


 
 
 
 
 
 
 
 
 
 
 
 
try:
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'bodysliders.json'), encoding='utf-8') as _f:
        _BS = json.load(_f)
    SLIDERS = _BS['sliders']
    SHAPE_LAYER = dict(_BS['layers'])
except Exception:                                   
    SLIDERS, SHAPE_LAYER = [], {}
SLIDER_KITS = {k: s['id'] for s in SLIDERS for _, k in s['opts']}
for _k in SHAPE_LAYER:                              
    ROLES.setdefault(_k, 'shape')


def _sliders(who, c):
     
    if not isinstance(c, dict) or not c or len(c) > len(SLIDERS):
        raise fl.FeatureError('bad_request', who)
    ids = {s['id'] for s in SLIDERS}
    for layer, kit in c.items():
        if layer not in ids or not isinstance(kit, str) or (kit and SLIDER_KITS.get(kit) != layer):
            raise fl.FeatureError('bad_request', who)
    return dict(c)


 
 
 
 
 
 
 
 
 
 
GROOM_FIRST = frozenset(('style', 'colour', 'beard', 'beardColour', 'shade'))
SLIDER_LAYERS = frozenset(s['id'] for s in SLIDERS)


def body_shape(who, kits, pick):
     
    if not pick:
        return kits
    new = [(k, BASE) for _layer, k in sorted(pick.items()) if k]
    rest = [(i, x) for i, x in enumerate(kits) if SHAPE_LAYER.get(x[0]) not in pick]
    shaped = [i for i, (k, _) in enumerate(kits) if k in SHAPE_LAYER]
    if shaped:
        at = shaped[-1] + 1
    else:                                           
        body = [i for i, (k, _) in enumerate(kits) if group_of(who, k) == 'body']
        if not body:
            return kits
        at = body[-1] + 1
    groom = next((i for i, (k, _) in enumerate(kits) if _bkind(who, k) in GROOM_FIRST), None)
    if groom is not None and groom < at:            
        at = groom
    late = {i for i, (k, _) in rest if i >= at and SHAPE_LAYER.get(k) in SLIDER_LAYERS}    
    return ([x for i, x in rest if i < at] + [x for i, x in rest if i in late] + new
            + [x for i, x in rest if i >= at and i not in late])


def shape_now(who, recs):
     
    for _slot, _span, kits in recs:
        if kits:
            return {SLIDER_KITS[k]: k for k, _ in kits if k in SLIDER_KITS}
    return {}


def _bkind(who, kit):
     
    return BB._kind(who, int(kit, 16)) if HEX.match(kit or '') else None


def now(who, recs):
     
    heads = {k for _, _, kits in recs if kits for k, _ in kits if is_head(who, k)}
    if not heads:
        return None
    head = lambda k: (C.OWN[who].get(k) or ROLES.get(k)) == 'head'           
    cands = {}                                              
    for (w, pid), p in PRESETS.items():
        if w == who and any(k in heads for k, _ in p['face'] if head(k)):
            cands.setdefault(pid, []).append({k for g in GROUPS for k, _ in p[g] if k not in C.OWN[who]})
    for (w, pid), ks in LEGACY.items():                     
        if w == who and any(head(k) for k in ks & heads):
            cands.setdefault(pid, []).append(ks)
    found = set(cands)
    if len(found) > 1:       
        have = {k for _, _, kits in recs if kits for k, _ in kits}        
        share = {}
        for pid in found:
            share[pid] = max(len(ks & have) / len(ks) if ks else 0 for ks in cands[pid])
        top = max(share.values())
        best = [pid for pid in found if share[pid] == top]
        if len(best) == 1:
            return best[0]
    if len(found) == 1:
        return found.pop()
    return 'mixed' if found else None


def _text(kits):
    return b'[' + b','.join(b'{"$0x65121749":{"$data":"0x%s"},"$0x3eaddcd7":{"$data":"0x%s"}}' % (k.encode(), s.encode())
                            for k, s in kits) + b']'


def _choice(who, c):
    if not isinstance(c, dict) or set(c) - {'preset', 'parts', 'restore', 'shape', 'size', 'ownSkin'} or ('preset' in c and 'restore' in c):
        raise fl.FeatureError('bad_request', who)
    if 'ownSkin' in c and (not isinstance(c['ownSkin'], bool) or 'preset' not in c):      
        raise fl.FeatureError('bad_request', who)
    shape = _sliders(who, c['shape']) if 'shape' in c else None           
    if 'preset' not in c and 'restore' not in c:
        if shape is None or 'parts' in c:
            raise fl.FeatureError('bad_request', who)
        size = c.get('size')                        
        if size is not None and (not isinstance(size, int) or isinstance(size, bool) or not 0 < size < 1 << 31):
            raise fl.FeatureError('bad_request', who)
        return ('shape', None, size, None, shape)
    if 'size' in c:
        raise fl.FeatureError('bad_request', who)
    if 'restore' in c and shape is not None:
        raise fl.FeatureError('bad_request', who)
    if 'restore' in c:
        r = c['restore']
        if not isinstance(r, dict) or set(r) - {'records', 'size', 'worn', 'barber', 'whole'} or not isinstance(r.get('records'), dict) or not r['records']:
            raise fl.FeatureError('bad_request', who)
        whole = _whole_copy(who, r['whole']) if r.get('whole') is not None else None      
        row = r.get('barber')
        if row is not None and not _row_copy_ok(who, row):
            raise fl.FeatureError('bad_request', who)
        ptr = None
        if r.get('worn') is not None:
            w = r['worn']
            if not isinstance(w, dict) or set(w) - {'active', 'last'} or not all(isinstance(v, str) and HEX.match(v) for v in w.values()):
                raise fl.FeatureError('bad_request', who)
            ptr = {{'active': K_ACTIVE, 'last': K_LAST}[k]: v for k, v in w.items()}
        size = r.get('size')
        if size is not None and (not isinstance(size, int) or isinstance(size, bool) or not 0 < size < 1 << 31):
            raise fl.FeatureError('bad_request', who)
        recs = {}
        for slot, kits in r['records'].items():
            if not isinstance(slot, str) or not HEX.match(slot) or not isinstance(kits, list):
                raise fl.FeatureError('bad_request', who)
            if not all(isinstance(x, list) and len(x) == 2 and all(isinstance(y, str) and HEX.match(y) for y in x) for x in kits):
                raise fl.FeatureError('bad_request', who)
            recs[int(slot, 16)] = [tuple(x) for x in kits]
        return ('restore', recs, size, ptr, row, whole)
    pid = c['preset']
    p = PRESETS.get((who, pid)) if isinstance(pid, str) else None
    parts = c.get('parts', list(PARTS if p and p.get('cw') else GROUPS))
    if not isinstance(pid, str) or not isinstance(parts, list) or not parts or set(parts) - set(PARTS):
        raise fl.FeatureError('bad_request', who)
    if (who, pid) not in PRESETS:
        other = next((w for w in WHO if (w, pid) in PRESETS), None)
        raise fl.FeatureError('not_offered', other)
    p = PRESETS[(who, pid)]
    if p.get('whole'):                 
        parts = list(PARTS)
    parts = [g for g in PARTS if g in parts and p.get(g) and (g != 'outfit' or p.get('cw') or p.get('pieces'))]
    if not parts:                      
         
        raise fl.FeatureError('bad_request', who)
    if c.get('ownSkin'):               
        if not skin_unsure(p):
            raise fl.FeatureError('bad_request', who)
        p = own_skin(p)                
    return ('preset', (p, parts), None, None, shape)


FIELD_TOKEN = re.compile(r'^(-?\d{1,64}(\.\d{1,12})?|true|false)$')


def _whole_copy(who, w):
     
    bad = fl.FeatureError('bad_request', who)
    if not any(w_ == who for w_, _ in RECIPE) or not isinstance(w, dict) or set(w) - {'records', 'cache', 'fields', 'director'}:
        raise bad
    out = {}
    recs = w.get('records', {})
    if not isinstance(recs, dict) or len(recs) > 8:
        raise bad
    out['records'] = {}
    for slot, kits in recs.items():
        if (not isinstance(slot, str) or not HEX.match(slot) or not isinstance(kits, list) or len(kits) > 512
                or not all(isinstance(x, list) and len(x) == 2 and all(isinstance(y, str) and HEX.match(y) for y in x) for x in kits)):
            raise bad
        out['records'][int(slot, 16)] = [tuple(x) for x in kits]
    if 'cache' in w:
        c = w['cache']
        if (not isinstance(c, list) or not len(c) <= 4096
                or not all(x is None or (isinstance(x, str) and len(x) <= 1 << 20 and x.isascii()) for x in c)):
            raise bad
        cb = b'[' + b','.join(EMPTY_ENTRY if x is None else x.encode('ascii') for x in c) + b']'
        try:
            v = json.loads(cb)
            els = fl.elements(cb, 0)
             
            if len(els) != len(c) or any(cb[a] != ord('{') for a, _ in els) or not all(isinstance(x, dict) for x in v):
                raise ValueError
        except (ValueError, IndexError, fl.FeatureError) as e:
            raise bad from e
        out['cache'] = cb
    if 'fields' in w:
        f = w['fields']
        keys = {NK.ARMOUR[0]} | set(NK.FIELDS)
        if not isinstance(f, dict) or set(f) - keys or not all(isinstance(v, str) and FIELD_TOKEN.match(v) for v in f.values()):
            raise bad
        out['fields'] = dict(f)
    if 'director' in w:
        d = w['director']
        if (not isinstance(d, dict) or set(d) != {'rows', 'n'} or not isinstance(d['n'], int) or isinstance(d['n'], bool)
                or not 0 <= d['n'] < 1 << 16 or not isinstance(d['rows'], list) or len(d['rows']) > 64):
            raise bad
        rows = []
        for x in d['rows']:
            if (not isinstance(x, list) or len(x) != 2 or not isinstance(x[0], int) or isinstance(x[0], bool)
                    or not 0 <= x[0] < d['n'] or not isinstance(x[1], str) or len(x[1]) > 4096):
                raise bad
            try:
                v = json.loads(x[1])
            except ValueError as e:
                raise bad from e
             
            if (not isinstance(v, dict) or json.dumps(v, separators=(',', ':')) != x[1]
                    or v.get(K_OWNER) != P.OUTFIT_KEY[who]):
                raise bad
            rows.append((x[0], x[1].encode('ascii')))
        if len({i for i, _ in rows}) != len(rows):
            raise bad
        out['director'] = {'rows': sorted(rows), 'n': d['n']}
    return out


def _row_copy_ok(who, c):
     
    ints = ('pos', 'at', 'n', 'items')
    return (who in WHO and isinstance(c, dict) and set(c) == set(ints) | {'row', 'entry', 'item', 'guid'}
            and all(isinstance(c[k], int) and not isinstance(c[k], bool) and 0 <= c[k] < 1 << 24 for k in ints)
            and isinstance(c['row'], list) and 0 < len(c['row']) < 64
            and all(isinstance(x, str) and ROW_TOKEN.match(x) for x in c['row'] + [c['entry']])
            and isinstance(c['item'], str) and HEX.match(c['item']) and isinstance(c['guid'], str)
            and re.fullmatch(r'-?\d{1,20}', c['guid']) is not None)


def _kitid(e):
    m = re.match(rb'\{"\$0x65121749":\{"\$data":"0x([0-9a-f]{8})"\}', e)
    if not m:
        raise fl.FeatureError('looks_layout', 'cache')
    return m.group(1).decode()


def worn_state(t, who):
     
    m = _entry(t, who)
    out = {'kits': None, 'cache': None, 'ptr': {}}
    for ra, _ in fl.elements(t, m[K_SAVED][0]):
        if t[ra] != ord('{'):
            continue
        rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)}
        if t[slice(*rm.get('$key', (0, 0)))] != b'"0x%08x"' % WORN or K_KITS not in rm or t[rm[K_KITS][0]] != ord('['):
            continue
        kits = []
        for ka, kz in fl.elements(t, rm[K_KITS][0]):
            k = KIT.fullmatch(t[ka:kz])
            if not k:
                kits = None
                break
            kits.append((k.group(1).decode(), k.group(2).decode()))
        out['kits'] = (rm[K_KITS], kits)
    if K_CACHE in m and t[m[K_CACHE][0]] == ord('['):
        out['cache'] = (m[K_CACHE], [bytes(t[x:y]) for x, y in fl.elements(t, m[K_CACHE][0])])
    for k in (K_ACTIVE, K_LAST):
        if k in m:
            v = re.fullmatch(rb'\{"\$data":"0x([0-9a-f]{8})"\}', t[slice(*m[k])])
            if v:
                out['ptr'][k] = (m[k], v.group(1).decode())
    return out


 
NK_CACHE = NK.CACHE.encode('ascii')                         
NK_SPLIT = [NK_CACHE[a:z] for a, z in fl.elements(NK_CACHE, 0)]
NK_ENTRIES = frozenset(e for e in NK_SPLIT if _kitid(e) != '00000000')     
NK_ROWS = [r.encode('ascii') for r in NK.DIRECTOR_ROWS]
if ([_kitid(e) for e in NK_SPLIT] != NK.CACHE_KITS + ['00000000'] * NK.CACHE_EMPTY
        or any(e in ALL_CACHE.values() for e in NK_ENTRIES)):
    raise ValueError('recipe cache')
K_RPG = '$0x86a96822'                                       
DIRECTOR = 0x20c37cf5                                       
K_DIRECTOR = ('$0x24d043f2', fl.key(DIRECTOR), '$0x45a134ec', '$0xb77ca06f')
K_OWNER = '$0x6930c493'                                     


def recipe_of(p):
     
    return RECIPE.get((p.get('who'), p.get('id'))) if p.get('recipe') else None


def _slots(t, who):
     
    m = _entry(t, who)
    out = {}
    for ra, _ in fl.elements(t, m[K_SAVED][0]):
        if t[ra] != ord('{'):
            continue
        rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)}
        key = re.fullmatch(rb'"0x([0-9a-f]{8})"', t[slice(*rm.get('$key', (0, 0)))])
        if not key or K_KITS not in rm or t[rm[K_KITS][0]] != ord('['):
            continue
        kits = []
        for ka, kz in fl.elements(t, rm[K_KITS][0]):
            k = KIT.fullmatch(t[ka:kz])
            if not k:
                kits = None
                break
            kits.append((k.group(1).decode(), k.group(2).decode()))
        out[int(key.group(1), 16)] = (rm[K_KITS], kits)
    return out


def recipe_list(nk, slot):
     
    ks = nk.RECORDS.get('%08x' % slot)
    return None if ks is None else [(k, nk.STATE) for k in ks]


def recipe_holds(who, slot, kits):
     
    if kits is None:
        return False
    plain = lambda ks: [x for x in ks if x[0] not in SLIDER_KITS]       
    return any(w == who and recipe_list(nk, slot) is not None and plain(kits) == plain(recipe_list(nk, slot))
               for (w, _), nk in RECIPE.items())


def recipe_plan(t, who, p, pick=None):
     
    nk = recipe_of(p)
    allr = _slots(t, who)
    if int(nk.BASE, 16) not in allr:
        raise fl.FeatureError('looks_layout', nk.BASE)
    out = []
    for name in (nk.BASE, nk.COPY, nk.STORY):
        slot = int(name, 16)
        if slot not in allr:
            continue
        span, kits = allr[slot]
        if kits is None:
            raise fl.FeatureError('looks_layout', name)
        new = body_shape(who, recipe_list(nk, slot), pick)
        if new != kits:
            out.append((slot, span, kits, new))
    return out


def field_spans(t, who):
     
    m = _entry(t, who)
    out = {}
    if NK.ARMOUR[0] in m:
        out[NK.ARMOUR[0]] = (m[NK.ARMOUR[0]], bytes(t[slice(*m[NK.ARMOUR[0]])]))
    if K_RPG in m and t[m[K_RPG][0]] == ord('{'):
        for k, vs, ve in fl.members(t, m[K_RPG][0]):
            if k in NK.FIELDS:
                out[k] = ((vs, ve), bytes(t[vs:ve]))
    for k, (_, tok) in out.items():
        if not FIELD_TOKEN.match(tok.decode('ascii', 'replace')):
            raise fl.FeatureError('looks_layout', k)
    return out


RECIPE_FIELDS = {NK.ARMOUR[0]: NK.ARMOUR[1], **NK.FIELDS}


def director_rows(t):
     
    try:
        s, e = fl.walk(t, *K_DIRECTOR)
        if t[s] != ord('['):
            raise ValueError
        rows = []
        for a, z in fl.elements(t, s):
            if t[a] != ord('{'):
                raise ValueError
            m = {k: (vs, ve) for k, vs, ve in fl.members(t, a)}
            rows.append((bytes(t[a:z]), int(t[slice(*m[K_OWNER])]) if K_OWNER in m else None))
    except (fl.FeatureError, KeyError, IndexError, ValueError) as ex:
        raise fl.FeatureError('looks_layout', 'director') from ex
    if t[s:e] != b'[' + b','.join(r for r, _ in rows) + b']':
        raise fl.FeatureError('looks_layout', 'director')
    return (s, e), rows


def _director_text(t, span, rows):
    return t[:span[0]] + b'[' + b','.join(rows) + b']' + t[span[1]:]


def director_put(t, owner, new_rows):
     
    span, rows = director_rows(t)
    keep, at = [], None
    for r, o in rows:
        if o == owner:
            at = len(keep) if at is None else at
        else:
            keep.append(r)
    at = 0 if at is None else at
    return _director_text(t, span, keep[:at] + list(new_rows) + keep[at:])


def director_back(t, owner, copy, nk):
     
    span, rows = director_rows(t)
    mine = [r for r, o in rows if o == owner]
    if mine == [r for _, r in copy['rows']]:
        return t, 'same'
    others = [r for r, o in rows if o != owner]
    if mine != [r.encode('ascii') for r in nk.DIRECTOR_ROWS] or len(others) + len(copy['rows']) != copy['n']:
        return t, 'changed'
    new = list(others)
    for i, r in copy['rows']:
        new.insert(i, r)
    return _director_text(t, span, new), None


def director_check(t0, t1, owner, rows):
     
    try:
        a, z = json.loads(t0), json.loads(t1)
    except ValueError:
        return False
    node, got = a, z
    for k in K_DIRECTOR[:-1]:
        node, got = node[k], got[k]
    old = node[K_DIRECTOR[-1]]
    new = got[K_DIRECTOR[-1]]
    if [r for r in old if r.get(K_OWNER) != owner] != [r for r in new if r.get(K_OWNER) != owner]:
        return False
    if [r for r in new if r.get(K_OWNER) == owner] != [json.loads(r) for r in rows]:
        return False
    node[K_DIRECTOR[-1]] = new
    return a == z


def recipe_copy(t, who, b, recs):
     
    nk = next((nk for (w, _), nk in RECIPE.items() if w == who), None)
    if nk is None:
        return None
    out = {}
    allr = _slots(t, who)
    have = {s for s, _, _ in recs}
    out['records'] = {'%08x' % s: [list(x) for x in allr[s][1]] for s in (int(x, 16) for x in nk.RECORDS)
                      if s in allr and s not in have and s != WORN and allr[s][1] is not None}
    st = worn_state(t, who)
    if st['cache'] is not None:                 
        raw, entries = bytes(t[slice(*st['cache'][0])]), st['cache'][1]
        if raw.isascii() and raw == b'[' + b','.join(entries) + b']':
            out['cache'] = [None if e == EMPTY_ENTRY else e.decode('ascii') for e in entries]
    try:
        out['fields'] = {k: tok.decode('ascii') for k, (_, tok) in field_spans(t, who).items()}
    except fl.FeatureError:
        pass
    try:
        _, rows = director_rows(fl.Save(b).text(DIRECTOR))
        owner = P.OUTFIT_KEY[who]
        out['director'] = {'rows': [[i, r.decode('ascii')] for i, (r, o) in enumerate(rows) if o == owner], 'n': len(rows)}
    except (fl.FeatureError, money.SaveError, KeyError, ValueError, IndexError, UnicodeDecodeError):
        pass
    return out


def cache_for(entries, worn, who='lucia', look=None):
     
    if len(entries) < CACHE_N:
        raise fl.FeatureError('looks_layout', 'cache')
    ours = [k for k in dict.fromkeys(k for k, _ in worn) if k in ALL_CACHE]
    src = ALL_CACHE
    if look and look.get('community'):
        src = {**ALL_CACHE, **look['cache']}
        zr = {k: i for i, k in enumerate(look['zone'])}
        ar = {k: i for i, k in enumerate(look['after'] + look['looked'])}
        zone = sorted((k for k in ours if k in zr), key=zr.get)
        after = sorted((k for k in ours if k not in zr), key=lambda k: ar.get(k, len(ar)))
        return _cache_seq(entries, zone, after, src)
     
    d = max(CW.LOOKS.values(), key=lambda d: len(set(d['zone'] + d['after']) & set(ours)), default=None)
    if d and set(ours) <= set(CW_CACHE):                   
        zr = {k: i for i, k in enumerate(d['zone'])}
        ar = {k: i for i, k in enumerate(d['after'])}
        inzone = lambda k: k in zr if k in zr or k in ar else k in _ZRANK   
        zone = sorted((k for k in ours if inzone(k)), key=lambda k: (zr.get(k, 99), _ZRANK.get(k, 99)))
        after = sorted((k for k in ours if not inzone(k)), key=lambda k: (ar.get(k, 99), _ARANK.get(k, 99)))
    else:                                                   
        wr, zr = worn_roles(who), zone_roles(who)           
        rank = lambda k: wr.index(ROLES[k]) if ROLES.get(k) in wr else 99   
        zone = sorted((k for k in ours if ROLES.get(k) in zr), key=lambda k: zr.index(ROLES[k]))
        after = sorted((k for k in ours if ROLES.get(k) not in zr), key=rank)
    return _cache_seq(entries, zone, after, src)


def _cache_seq(entries, zone, after, src):
     
    rest = entries[CACHE_A:CACHE_A + CACHE_B] + entries[CACHE_A + CACHE_B + 1:]
    user = [e for e in rest if _kitid(e) != '00000000' and _kitid(e) not in ALL_CACHE]
    seq = [src[k] for k in zone] + user + [src[k] for k in after]
    zb = seq[:CACHE_B] + [EMPTY_ENTRY] * max(0, CACHE_B - len(seq))
    return entries[:CACHE_A] + zb + [entries[CACHE_A + CACHE_B]] + seq[CACHE_B:]


def look_pieces(p, parts):
     
    return [tuple(x) for x in p.get('pieces') or []] if 'outfit' in parts else []


def pieces_out(who, kits, p, on):
     
    slots = set(LOOK_PIECES.get((who, p.get('id')), {}).get('slots', ())) if on else set()
    code = items.WHO_CODE[who]

    def theirs(k):
        e = items.ITEMS.get(int(k, 16)) if slots and HEX.match(k or '') else None
        return bool(e and e.get('s') in slots and code in e.get('c', ''))
    return [(k, s) for k, s in kits if k not in PIECE_KITS and not theirs(k)]


def worn_for(who, kits, choice):
     
    kind, arg, _size = choice[:3]
    if kind == 'restore':
        if WORN in arg:
            return list(arg[WORN])
        return [(k, s) for k, s in kits if k not in WORN_KITS]
    p, parts = arg
    groups = [g for g in parts if g in GROUPS]
    if not p.get('cw'):
        mine = {k: g for g in GROUPS for k, _ in p[g]}
        worn = [tuple(x) for x in p.get('worn') or [] if mine.get(x[0]) in groups]
        pieces = look_pieces(p, parts)                   
        if any(is_head(who, k) and k not in WORN_KITS for k, _ in kits):
             
             
             
            ks = {k for k, _ in worn}
            rest = pieces_out(who, reskin(who, kits, p, groups), p, bool(pieces))
            return [x for x in rest if x[0] not in ks] + worn + pieces
         
         
        ks = {k for k, _ in worn}
        new = [(k, s) for k, s in kits if not ((k in WORN_KITS or (k in _PRESET_KITS and k not in C.OWN[who]))
                                              and _PRESET_KITS.get(k) in groups and (k in ks or k not in mine))]
        if 'face' in groups and p['id'] != 'own':    
            new = own_grooming_out(who, new, p)
        have = {k for k, _ in new}
        return pieces_out(who, new, p, bool(pieces)) + [x for x in worn if x[0] not in have] + pieces
    drop = {k for k, _ in kits if look_group(who, k, p) in groups} | (PIECE_KITS & {k for k, _ in kits})
    if 'outfit' in parts:
        drop |= {k for k, _ in kits if look_group(who, k, p) is None}     
    new = [(k, s) for k, s in kits if k not in drop]
    have = {k for k, _ in new}
    out = set(k for k, _ in p['outfit'])
    grp = ({k: g for g in GROUPS for k, _ in p[g]}.get if p.get('community') else _PRESET_KITS.get)    
    new += [tuple(x) for x in p['worn'] if x[0] not in have
            and (('outfit' in parts) if x[0] in out else grp(x[0]) in groups)]
    return new


 
 
STYLE_SLOT = BB.SLOT['style']
ROW_TOKEN = BB.ROW_TOKEN


def look_styles(who, p):
     
    return {k for k, _ in p.get('hair') or []
            if (ROLES.get(k) or C.OWN[who].get(k)) == 'hair' or SH.is_style(int(k, 16))}


def cuts_style(who, p, parts):
     
    if 'hair' not in parts or p.get('id') == 'own':
        return False
    if recipe_of(p):                   
        return True
    if who == 'lucia':
        return bool(look_styles(who, p))
    return (who == 'jason' and not p.get('cw') and p.get('src') not in ('own', 'story')
            and any(ROLES.get(k) == 'hair' and k not in C.OWN[who] for k, _ in p.get('hair') or []))


def wears_row(who, recs, item):
     
    styles = {k for kits in recs.values() for k, _ in kits
              if (ROLES.get(k) or C.OWN[who].get(k)) == 'hair' or SH.is_style(int(k, 16))}
    return not styles or item in styles


ROW_LEFT = ('%s: the barber hairstyle row (%s) was left out, because the hair in the kept copy of %s\'s look is one the '
            'barber doesn\'t sell, and the game keeps no row beside it (players saw a ponytail and piercings come back '
            'with one there).')


 
 
_inv_spans, style_row, cut_style, put_style, _same_outside = (BB._inv_spans, BB.style_row, BB.cut_style, BB.put_style,
                                                              BB._same_outside)


 
CACHE_SKIP = {
    'missing': "the character's entry has no render cache",
    'short': "the render cache has fewer entries than the 23 every game-written save on hand has",
    'entry': 'an entry of the render cache is written in a way the game writes none on hand',
    'layout': "the render cache is laid out differently from every game-written save on hand, so taking the look off "
              "again couldn't give it back byte for byte"}


def extras(t, who, choice):
     
    kind, arg, _size = choice[:3]
    if kind == 'shape':                             
        return [], {}
    st = worn_state(t, who)
    if kind == 'preset' and recipe_of(arg[0]):      
        return recipe_extras(t, who, arg[0], st)
    whole = choice[5] if kind == 'restore' and len(choice) > 5 else None
    out, info = [], {}
    if st['kits'] is None:
        if kind == 'preset' and (arg[0].get('cw') or arg[0].get('worn')):      
            raise fl.FeatureError('looks_layout', '%08x' % WORN)
        return out, info
    span, kits = st['kits']
    if kits is None:
        raise fl.FeatureError('looks_layout', '%08x' % WORN)
    new = worn_for(who, kits, choice)
    if new != kits:
        out.append((span[0], span[1], _text(new)))
        info['worn'] = new
     
     
    look_worn = {k for k, _ in arg[0].get('worn') or []} if kind == 'preset' else set()
    drawn = [x for x in new if x[0] in look_worn or not grooming(who, x[0])]
    looked = []                          
    if kind == 'preset' and arg[0].get('cw'):
        mine = {k: g for g in GROUPS for k, _ in arg[0][g]}
        looked = [(k, BASE) for k in arg[0].get('looked') or [] if mine.get(k) in arg[1]]
     
     
     
     
     
     
    nk_on = st['cache'] is not None and any(e in NK_ENTRIES for e in st['cache'][1])
    if nk_on and whole and whole.get('cache') is not None:
        cspan, _ = st['cache']
        if bytes(t[cspan[0]:cspan[1]]) != whole['cache']:
            out.append((cspan[0], cspan[1], whole['cache']))
            info['cache'] = [whole['cache'][a:z] for a, z in fl.elements(whole['cache'], 0)]
    elif st['cache'] is not None:
        cspan, entries = st['cache']
        blank = [EMPTY_ENTRY if e in NK_ENTRIES else e for e in entries]
        try:
            ours = [_kitid(e) for e in entries]
        except fl.FeatureError:
            ours = None
        if ours is None:
            if any(k in ALL_CACHE for k, _ in drawn):
                info['cacheSkipped'] = 'entry'
        elif any(k in ALL_CACHE for k, _ in drawn) or any(k in ALL_CACHE for k in ours) or blank != entries:
            why = None
            if len(entries) < CACHE_N:
                why = 'short'
            else:
                got = cache_for(blank, drawn + looked, who, arg[0] if kind == 'preset' else None)
                if not any(k in ALL_CACHE for k in ours):                 
                    if cache_for(got, [x for x in new if x[0] not in ALL_CACHE], who) != entries:
                        why = 'layout'
            if why:
                if any(k in ALL_CACHE for k, _ in drawn):
                    info['cacheSkipped'] = why
            elif got != entries:
                out.append((cspan[0], cspan[1], b'[' + b','.join(got) + b']'))
                info['cache'] = got
    elif any(k in ALL_CACHE for k, _ in drawn):
        info['cacheSkipped'] = 'missing'
    want = None
    if kind == 'preset' and (arg[0].get('cw') or any(k in ALL_CACHE for k, _ in drawn)):
        want = {K_ACTIVE: '%08x' % WORN, K_LAST: '%08x' % WORN}       
    elif kind == 'restore' and len(choice) > 3 and choice[3]:
        want = choice[3]
    for k, v in (want or {}).items():
        if k in st['ptr'] and st['ptr'][k][1] != v:
            sp = st['ptr'][k][0]
            out.append((sp[0], sp[1], b'{"$data":"0x%s"}' % v.encode()))
            info.setdefault('ptr', {})[k] = v
    if whole and whole.get('fields'):               
        for k, (sp, tok) in field_spans(t, who).items():
            v = whole['fields'].get(k)
            if v is not None and tok == RECIPE_FIELDS[k].encode() and tok != v.encode():
                out.append((sp[0], sp[1], v.encode()))
                info.setdefault('fields', {})[k] = v
    return out, info


def recipe_extras(t, who, p, st):
     
    nk = recipe_of(p)
    out, info = [], {}
    if st['kits'] is None or st['kits'][1] is None:
        raise fl.FeatureError('looks_layout', '%08x' % WORN)
    span, kits = st['kits']
    new = recipe_list(nk, WORN)
    if new != kits:
        out.append((span[0], span[1], _text(new)))
        info['worn'] = new
    if st['cache'] is None:
        info['cacheSkipped'] = 'missing'
    elif bytes(t[st['cache'][0][0]:st['cache'][0][1]]) != NK_CACHE:
        out.append((st['cache'][0][0], st['cache'][0][1], NK_CACHE))
        info['cache'] = list(NK_SPLIT)
    if K_ACTIVE not in st['ptr']:
        raise fl.FeatureError('looks_layout', K_ACTIVE)
    for k in (K_ACTIVE, K_LAST):
        if k in st['ptr'] and st['ptr'][k][1] != '%08x' % WORN:
            sp = st['ptr'][k][0]
            out.append((sp[0], sp[1], b'{"$data":"0x%08x"}' % WORN))
            info.setdefault('ptr', {})[k] = '%08x' % WORN
    for k, (sp, tok) in field_spans(t, who).items():
        if tok != RECIPE_FIELDS[k].encode():
            out.append((sp[0], sp[1], RECIPE_FIELDS[k].encode()))
            info.setdefault('fields', {})[k] = RECIPE_FIELDS[k]
    return out, info


def plan(t, who, choice):
     
    kind, arg, _size = choice[:3]
    recs = records(t, who)
    if kind == 'restore':
        by = {s: (span, kits) for s, span, kits in recs}
        out = []
        for slot, back in arg.items():
            if slot == WORN and slot not in by:
                continue                                          
            if slot not in by:
                raise fl.FeatureError('restore_mismatch', '%08x' % slot)
            span, kits = by[slot]
            if kits is None:
                raise fl.FeatureError('looks_layout', '%08x' % slot)
             
             
            if kept(who, kits) != kept(who, back) and not recipe_holds(who, slot, kits):
                raise fl.FeatureError('restore_mismatch', '%08x' % slot)
            if not any(is_head(who, k) for k, _ in back):
                raise fl.FeatureError('restore_mismatch', '%08x' % slot)
            if back != kits:
                out.append((slot, span, kits, list(back)))
        whole = choice[5] if len(choice) > 5 else None
        if whole and whole.get('records'):                      
            allr = _slots(t, who)
            for slot, back in whole['records'].items():
                if slot in arg or slot == WORN or slot not in allr:
                    continue
                span, kits = allr[slot]
                if recipe_holds(who, slot, kits) and back != kits:
                    out.append((slot, span, kits, list(back)))
        return out
    pick = choice[4] if len(choice) > 4 else None   
    if kind == 'preset' and recipe_of(arg[0]):      
        return recipe_plan(t, who, arg[0], pick)
    if not recs:
        raise fl.FeatureError('no_look')
    if kind == 'preset':
        preset, parts = arg
        parts = [g for g in parts if g in GROUPS]
    out = []
    for slot, span, kits in recs:
        if kits is None:
            raise fl.FeatureError('looks_layout', '%08x' % slot)
        new = body_shape(who, reskin(who, kits, preset, parts) if kind == 'preset' else kits, pick)
        if new != kits:
            out.append((slot, span, kits, new))
    return out


def slot_wearable(who, kit):
     
    try:
        g = int(kit, 16)
    except (TypeError, ValueError):
        return False
    e = items.ITEMS.get(g)
    return bool(e and e.get('l') == 4 and items.WHO_CODE[who] in e.get('c', '') and g not in items.OWNER_ONLY)


def npc_only(who, kits):
     
    return [list(k) for k in kits if not slot_wearable(who, k[0])]


def _short(p):
     
    kits = [k for k in p['outfit'] if k[1] in OUTFIT_STATES]
    return {'id': p['id'], 'name': p['name'], 'model': p['model'], 'src': 'gen', 'gen': True, 'kind': p['kind'],
            'faceOnly': bool(p.get('faceOnly')), 'tested': proven(p), **({'skinUnsure': True} if skin_unsure(p) else {}),
            'kits': {g: len(p[g]) for g in GROUPS}, 'parts': [g for g in GROUPS if p.get(g)],
            'outfit': {'kits': ' '.join(k if s == BASE else '%s.%s' % (k, s) for k, s in kits), 'label': 'cbe62f7c',
                       'flag': 0, 'allowUnwritten': True} if kits else None,
            'left': sum(1 for k in p['outfit'] if k[1] not in OUTFIT_STATES),
            'npcOnly': len(npc_only(p['who'], kits)), **pieces_entry(p)}


def pieces_entry(p):
     
    d = LOOK_PIECES.get((p['who'], p['id'])) if p.get('pieces') else None
    if not d:
        return {}
    return {'parts': [g for g in PARTS if p.get(g)],
            'pieces': {'kits': ' '.join(k if st == BASE else '%s.%s' % (k, st) for k, st in d['kits']),
                       'label': d['label'], 'note': d['note'], **({'rest': d['rest']} if d.get('rest') else {})}}


_GEN = None


def generated():
     
    global _GEN
    if _GEN is None:
        _GEN = {w: [_short(p) for (x, _), p in PRESETS.items() if x == w and p.get('gen')] for w in WHO}
    if not PLAYER_CONFIRMED:
        return _GEN
    return {w: [_players(e, PRESETS[(w, e['id'])]) for e in g] for w, g in _GEN.items()}    


def cache_missing(t, who):
     
    try:
        st = worn_state(t, who)
    except fl.FeatureError:
        return False
    worn = {k for k, _ in (st['kits'] or (None, []))[1] or [] if k in ALL_CACHE and k not in C.OWN[who]}
    if not worn:
        return False
    try:
        have = {_kitid(e) for e in st['cache'][1]} if st['cache'] else set()
    except fl.FeatureError:
        have = set()
    return not (worn & have)


def read(b, lazy=False):
     
    out = {'presets': {w: [] for w in WHO}, 'characters': {}, 'sliders': SLIDERS}
    if lazy:                               
        out['more'] = {w: len(g) for w, g in generated().items()}
    for (who, pid), p in PRESETS.items():
        if p.get('gen'):
            if not lazy:
                out['presets'][who].append(_players(_short(p), p))
            continue
        kits = [k for k in p['outfit'] if k[1] in OUTFIT_STATES]
        out['presets'][who].append(_players({'id': pid, 'name': p['name'], 'about': p.get('about', ''), 'model': p['model'],
                                    'src': p['src'], 'outfits': p.get('outfits', 0),
                                    'kits': {g: len(p[g]) for g in GROUPS},
                                    'outfit': {'kits': kits, 'label': 'cbe62f7c', 'flag': 0, 'allowUnwritten': True} if kits else None,
                                    'left': [k for k in p['outfit'] if k[1] not in OUTFIT_STATES],
                                    'npcOnly': npc_only(who, kits),
                                    'confirmed': bool(p.get('confirmed')), 'tested': proven(p), 'note': p.get('note'),
                                    'parts': [g for g in PARTS if p.get(g)],
                                    'gen': bool(p.get('gen')), 'kind': p.get('kind') or 'cast',
                                    'faceOnly': bool(p.get('faceOnly')),
                                    **({'skinUnsure': True} if skin_unsure(p) else {}),
                                    **({'fromSave': True} if p.get('community') else {}), **pieces_entry(p)}, p))
    try:
        t = fl.Save(b).text(LOOKS)
    except Exception:
        t = None
    for who in WHO:
        c = {'problem': None, 'detail': None, 'records': [], 'now': None, 'own': None, 'shape': {}}
        try:
            if t is None:
                raise fl.FeatureError('looks_layout', 'section')
            recs = records(t, who)
            c['records'] = ['%08x' % s for s, _, _ in recs]
            odd = next(('%08x' % s for s, _, k in recs if k is None), None)
            if odd:
                c['problem'], c['detail'] = 'looks_layout', odd
            elif not recs:
                c['problem'] = 'no_look'
            else:
                c['shape'] = shape_now(who, recs)
                c['lookTattoos'] = look_tattoos(who, recs)
                c['now'] = now(who, recs) or ('own' if not any(_PRESET_KITS.get(k) and k not in C.OWN[who]
                                                               for _, _, kits in recs for k, _ in kits) else 'mixed')
                if c['now'] not in (None, 'own'):
                    c['cacheMissing'] = cache_missing(t, who)
                if c['now'] == 'own':
                    c['own'] = {'records': {'%08x' % s: [list(x) for x in kits] for s, _, kits in recs}, 'size': len(b)}
                    st = worn_state(t, who)                   
                     
                     
                    if st['kits'] and st['kits'][1] is not None and not any(k in WORN_KITS and not grooming(who, k)
                                                                            for k, _ in st['kits'][1]):
                        c['own']['records']['%08x' % WORN] = [list(x) for x in st['kits'][1]]
                    if len(st['ptr']) == 2:
                        c['own']['worn'] = {'active': st['ptr'][K_ACTIVE][1], 'last': st['ptr'][K_LAST][1]}
                     
                    try:
                        row, _ = style_row(fl.Save(b).text(money.SEC_INV), who)
                    except (fl.FeatureError, money.SaveError, KeyError, ValueError, IndexError, TypeError):
                        row = None
                    if row:
                        c['own']['barber'] = row
                     
                    whole = recipe_copy(t, who, b, recs)
                    if whole:
                        c['own']['whole'] = whole
        except fl.FeatureError as e:
            c['problem'], c['detail'] = str(e), getattr(e, 'detail', None)
        n = shop_piercings(b, who)                     
        if n:
            c['piercingRows'] = n
        out['characters'][who] = c
    return out


def look_tattoos(who, recs):
     
    return sorted({k for _, _, kits in recs for k, _ in kits or ()
                   if ROLES.get(k) == 'tattoo' and k not in C.OWN[who]})


 
PIERCINGS_MAX = BB.PIERCINGS_MAX


def shop_piercings(b, who):
     
    try:
        _, invs = guns._inventories(fl.Save(b).text(money.SEC_INV))
        return BB.piercing_rows(BB._state(invs, who))
    except (fl.FeatureError, money.SaveError, KeyError, ValueError, IndexError, TypeError):
        return 0


def apply(b, choice):
     
    if not isinstance(choice, dict) or set(choice) - {'experimental', 'lucia', 'jason'}:
        raise fl.FeatureError('bad_request')
    if choice.get('experimental') is not True:
        raise fl.FeatureError('experimental_off')
    s = fl.Save(b)
    try:
        t = s.text(LOOKS)
    except Exception as e:
        raise fl.FeatureError('looks_layout', 'section') from e
    t2, log, size = t, [], None
    inv0 = inv2 = None                                
    dir0 = dir2 = None                                
    for who in WHO:
        if who not in choice:
            continue
        ch = _choice(who, choice[who])
        found = plan(t2, who, ch)
        more, info = extras(t2, who, ch)
        row_kept = row_why = row_done = None
        if (ch[0] == 'preset' and cuts_style(who, *ch[1])) or (ch[0] == 'restore' and len(ch) > 4 and ch[4]):
            if inv0 is None:
                try:
                    inv0 = inv2 = s.text(money.SEC_INV)
                except Exception:                         
                    if ch[0] != 'preset':
                        raise
            if inv0 is None:
                row_why = 'layout'
            elif ch[0] == 'preset':
                keep = look_styles(who, ch[1][0])
                new_inv, row_kept, row_why = cut_style(inv2, who, keep)
                if row_kept is not None:
                    row_done = 'out'
                    if cut_style(new_inv, who, keep)[1] is not None:       
                        raise fl.FeatureError('verify_failed')
            elif not wears_row(who, ch[1], ch[4]['item']):
                new_inv, row_why = inv2, 'mismatch'      
            else:
                new_inv = put_style(inv2, who, ch[4])
                if new_inv != inv2:
                    row_done = 'back'
                    if put_style(new_inv, who, ch[4]) != new_inv:
                        raise fl.FeatureError('verify_failed')
            if inv0 is not None:
                inv2 = new_inv
         
        dir_done = dir_why = None
        whole = ch[5] if ch[0] == 'restore' and len(ch) > 5 else None
        nk = recipe_of(ch[1][0]) if ch[0] == 'preset' else None
        if nk or (whole and whole.get('director')):
            if dir0 is None:
                try:
                    dir0 = dir2 = s.text(DIRECTOR)
                except Exception:                         
                    dir_why = 'missing'
            if dir0 is not None:
                owner = P.OUTFIT_KEY[who]
                try:
                    if nk:
                        new_dir, rows = director_put(dir2, owner, NK_ROWS), NK_ROWS
                    else:
                        rk = next(r for (w, _), r in RECIPE.items() if w == who)
                        new_dir, dir_why = director_back(dir2, owner, whole['director'], rk)
                        rows = [r for _, r in whole['director']['rows']]
                except fl.FeatureError:
                    new_dir, dir_why = dir2, 'layout'
                if new_dir != dir2:
                    if not director_check(dir2, new_dir, owner, rows) or (nk and director_put(new_dir, owner, NK_ROWS) != new_dir):
                        raise fl.FeatureError('verify_failed')
                    dir_done, dir2 = ('written' if nk else 'back'), new_dir
        if not found and not more and not row_done and not dir_done:
            continue
        cuts = [(x, y, _text(new)) for _slot, (x, y), _old, new in found] + more
        for x, y, new in sorted(cuts, key=lambda c: -c[0]):
            t2 = t2[:x] + new + t2[y:]
         
         
        try:
            exp, got = json.loads(t), json.loads(t2)           
        except ValueError as e:
            raise fl.FeatureError('verify_failed') from e
        want = {sl: new for sl, _, _, new in found}
        if 'worn' in info:
            want[WORN] = info['worn']
        e = next(x for x in exp[fl.CODE][fl.key(LOOKS)][K_OUTFITS] if x.get('$key') == '0x%08x' % P.OUTFIT_KEY[who])
        for r in e[K_SAVED]:
            if isinstance(r, dict) and r.get('$key') and int(r['$key'], 16) in want:
                r[K_KITS] = [{K_KIT: {'$data': '0x' + k}, K_STATE: {'$data': '0x' + st}} for k, st in want[int(r['$key'], 16)]]
        if 'cache' in info:
            e[K_CACHE] = [json.loads(x) for x in info['cache']]
        for k, v in info.get('ptr', {}).items():
            e[k] = {'$data': '0x' + v}
        for k, v in info.get('fields', {}).items():       
            (e if k == NK.ARMOUR[0] else e[K_RPG])[k] = json.loads(v)
        if exp != got or plan(t2, who, ch) or extras(t2, who, ch)[0]:
            raise fl.FeatureError('verify_failed')
        if nk and 'cache' in info and bytes(t2[slice(*worn_state(t2, who)['cache'][0])]) != NK_CACHE:
            raise fl.FeatureError('verify_failed')       
        t = t2
        kind, arg, sz = ch[:3]
        size = sz or size
        pick = ch[4] if kind in ('preset', 'shape') else None       
        if kind == 'restore':
            label, what = 'Own look put back (%s)' % P.NAME[who], 'restore'
        elif kind == 'shape':
            label, what = 'Body sliders (%s)' % P.NAME[who], 'sliders'
        else:
            label, what = '%s look (%s)' % (arg[0]['name'], P.NAME[who]), arg[0]['id']
        log.append({'what': FEATURE, 'feature': FEATURE, 'character': who, 'label': label, 'look': what,
                    'parts': arg[1] if kind == 'preset' else [], 'sliders': len(pick or {}), 'records': sorted('%08x' % sl for sl, _, _, _ in found),
                    'from': sum(len(o) for _, _, o, _ in found), 'to': sum(len(n) for _, _, _, n in found),
                    'worn': 'worn' in info, 'cache': 'cache' in info, 'pointers': sorted(info.get('ptr', {})),
                    'confirmed': bool(kind == 'preset' and arg[0].get('confirmed')),
                    'tested': bool(kind == 'preset' and proven(arg[0])),
                    'players': bool(kind == 'preset' and player_confirmed(arg[0])), 'experimental': True})
        if kind == 'preset' and arg[0].get('ownSkin'):      
            log[-1]['ownSkin'] = True
        if kind == 'preset' and look_pieces(arg[0], arg[1]):    
            log[-1]['pieces'] = [k for k, _ in look_pieces(arg[0], arg[1])]
        if row_done:                                   
            log[-1]['styleRow'] = row_done
            log[-1]['styleItem'] = (row_kept or ch[4])['item']
            if row_kept and row_kept.get('several'):   
                log[-1]['styleItems'] = row_kept['items']
                log[-1]['note'] = BB.several_note(label, who, row_kept)
        elif row_why == 'mismatch':                     
            log[-1]['styleRow'], log[-1]['styleItem'] = 'left', ch[4]['item']
            log[-1]['note'] = ROW_LEFT % (label, BB.name(ch[4]['item']) or ch[4]['item'], P.NAME[who])
        elif row_why in ('several', 'kids', 'layout'):
            log[-1]['styleRow'] = 'kept'
            log[-1]['note'] = ('%s: the barber hairstyle row was left as it is, because %s.' % (label, {
                'several': '%s has more than one (Tools & hair\'s Remove button clears them)' % P.NAME[who],
                'kids': 'it has rows under it', 'layout': 'it is laid out differently from the game\'s rows, or the inventory can\'t be read'}[row_why]))
        if info.get('cacheSkipped'):                   
            log[-1]['cacheSkipped'] = info['cacheSkipped']
            log[-1]['note'] = ('%s: the look was written without its render-cache entries, because %s. The game may not '
                               'draw it until it adds them itself.' % (label, CACHE_SKIP[info['cacheSkipped']]))
        if 'fields' in info:                           
            log[-1]['fields'] = sorted(info['fields'])
        if dir_done:
            log[-1]['director'] = dir_done
        elif dir_why in ('missing', 'layout', 'changed'):
            log[-1]['director'] = 'kept'
            note = '%s: the director rows were left as they are, because %s.' % (label, {
                'missing': 'this save has none', 'layout': 'they are laid out differently from the game\'s rows',
                'changed': 'they changed since the look was written'}[dir_why])
            log[-1]['note'] = (log[-1]['note'] + ' ' + note) if log[-1].get('note') else note
    if not log:
        return b, []
    s.set_text(LOOKS, t2)
    if inv2 is not None and inv2 != inv0:
        s.set_text(money.SEC_INV, inv2)
    if dir2 is not None and dir2 != dir0:
        s.set_text(DIRECTOR, dir2)
    out = s.build()
    if size:                                        
        bare = money.repad(out)                     
        if len(bare) <= size:
            out = bare + b'\0' * (size - len(bare))
        else:                                       
            ents, _, _, _, tail = money._load(out)   
            end = ents[-1][3] + ents[-1][4] + len(tail)
            if end < size and not out[end:].strip(b'\0'):
                out = out[:end] + b'\0' * (size - end)
    s2, s0 = fl.Save(out), fl.Save(b)
    edited = {s0.index(LOOKS)} | ({s0.index(money.SEC_INV)} if inv2 is not None and inv2 != inv0 else set()) | (
        {s0.index(DIRECTOR)} if dir2 is not None and dir2 != dir0 else set())
    if len(s0.secs) != len(s2.secs) or any(x != y for i, (x, y) in enumerate(zip(s0.secs, s2.secs)) if i not in edited):
        raise fl.FeatureError('verify_failed')
    if (s2.text(LOOKS) != t2 or (inv2 is not None and s2.text(money.SEC_INV) != inv2)
            or (dir2 is not None and s2.text(DIRECTOR) != dir2)):
        raise fl.FeatureError('verify_failed')
    return out, log
