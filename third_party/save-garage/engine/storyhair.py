# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
import re

import featurelib as fl
import gamenames
import garmentdata
import hairdata
import items
import money
import outfitdata as D
import player as P

FEATURE = 'storyhair'
LOOKS, K_OUTFITS, K_SAVED, K_KITS = P.LOOKS, P.K_OUTFITS, P.K_SAVED, P.K_KITS
BASE = P.KIT_BASE                                             
STYLE_SLOT, COLOUR_SLOT = 0x68146fbf, 0xc428c925              
BASE_RECORD = 0x3db5f65a                                      
OUTFIT_SLOTS = frozenset(int(x, 16) for x in D.OUTFIT_SLOTS)   
WHO = ('lucia',)                                              
 
STYLES = (('a187dec1', 'Chapter 2 waves', 'hairlob_fr1_016_wavy_l07', True),
          ('6680f06e', 'Long braid', 'long French braid', True),
          ('15a16cb0', 'Curly side ponytail', 'hairponytail_fr1_014_wavy_l08', True),
          ('45cbd48b', 'Sleek high ponytail', 'hairponytail_fr1_012_straight_l08', True),
          ('f7d5f3de', 'Mid-length wavy ponytail', 'hairponytail_fr1_013_wavy_l08', False),
          ('a1d959d6', 'Curly low ponytail', 'player_story000_00_hairponytail_fr1_001_wavy_l08', False),
          ('afbc682d', 'Messy curly loose bun', 'hairbun_fr1_006_wavy_l06', False),
          ('1b4a8b04', 'Braided high bun', 'hairtopknot_fr1_008_wavy_l06', False),
          ('c3705dc9', 'Default ponytail', 'her default story ponytail', False),
           
           
          ('09ceab10', 'Disguise bob wig 1', 'wigsbob_fr1_000_straight_l05 (Tourist Trap)', False),
          ('44cb5cfa', 'Disguise bob wig 2', 'wigsbob_fr1_001_straight_l05 (Tourist Trap)', False),
          ('050c999f', 'Story bob', 'player_story000_00_hairbob_fr1_000_straight_l06', False),
          ('a5b42fb1', 'Straight bob', 'hairbob_fr1_002_straight_l05', False),
          ('4d8422af', 'Buzz cut', 'player_story000_00_hairbuzzcut_fr1_000_straight_l01', False),
          ('02b84ee7', 'Wavy story ponytail', 'player_story000_00_hairponytail_fr1_002_wavy_l08', False),
          ('ffcbd49f', 'Wavy story ponytail, pulled back', 'player_story000_00_hairponytail_fr1_002_wavy_l08 (p)', False),
          ('c7b76657', 'Default ponytail, loose', 'player_story000_00_hairponytail_fr1_000_wavy_l08', False),
          ('8833040c', 'Long straight ponytail', 'hairponytail_fr1_033_straight_l08', False),
          ('9ee358b2', 'Long wavy ponytail', 'hairponytail_fr1_041_wavy_l08', False),
          ('9bd7726a', 'Wavy top knot', 'hairtopknot_fr1_000_wavy_l08 (Dealer\'s Choice)', False),
          ('df8014a3', 'Wavy top knot, tight', 'hairtopknot_fr1_000_wavy_l08', False),
          ('979f39ea', 'Straight top knot', 'hairtopknot_fr1_005_straight_l07', False),
          ('291da2db', 'Sleek low bun', 'hairbun_fr1_015_straight_l08', False),
          ('c1795585', 'Sleek bun', 'hairbun_fr1_016_straight_l08 (VCIA Takedown)', False),
          ('6e3c12fe', 'Wavy half bun', 'hairhalfbun_fr1_004_wavy_l05', False),
          ('c9a9a5c6', 'Long Dutch braids', 'hairdutchbraid_fr1_000_wavy_l09', False),
          ('07bac6e5', 'Dutch braid', 'hairdutchbraid_fr1_001_wavy_l08 (Bird in the Hand)', False),
          ('b28999cf', 'Braided Dutch braids', 'hairdutchbraid_fr1_002_braided_l08', False),
          ('c1b05a8b', 'Short Dutch braids', 'hairdutchbraid_fr1_003_wavy_l06', False),
          ('d3f83be7', 'Mid-length Dutch braids', 'hairdutchbraid_fr1_004_wavy_l07', False),
          ('334ba74a', 'Wavy Dutch braids', 'hairdutchbraid_fr1_005_wavy_l08', False),
          ('79c71a69', 'Braided cornrows', 'haircornrows_fr1_004_braided_l07 (Cooties)', False),
          ('1fb2996c', 'Long wavy lob', 'hairlob_fr1_035_wavy_l08', False),
          ('b8ac9d96', 'Straight lob', 'hairlob_fr1_020_straight_l07', False),
          ('50c92797', 'Wavy shoulder lob', 'cs_lori_heder_hairlob_fr1_000_wavy_l07', False))
STYLE_IDS = {int(i, 16) for i, _, _, _ in STYLES}
 
 
 
JASON_STYLES = (('8e45b3e6', 'Prison buzz cut', 'player_story000_01_hairbuzzcut_mr1_000_straight_l01', False),
                ('f9b3548c', 'Faux hawk', 'player_story000_01_hairfohawk_mr1_001_wavy_l03', False),
                ('d03f4354', 'Story mullet', 'player_story000_01_hairmullet_mr1_000_wavy_l05', False),
                ('84bd05a4', 'Wavy mullet', 'hairmullet_mr1_013_wavy_l05', False),
                ('ee6f675b', 'Short straight bob', 'hairbob_mr1_022_straight_l03', False))
BEARDS = (('8580b9d6', 'Prologue stubble', 'player_story000_01_beardstubble_mr1_000_straight_l02', False),
          ('1f9f4954', 'Short stubble', 'beardstubble_mr1_003_straight_l01', False),
          ('6bfbdc1a', 'Story stubble', 'cs_jason_beardstubble_mr1_000_straight_l02', False),
          ('aa650a4e', 'Grown-out story stubble', 'cs_jason_beardstubble_mr1_000_straight_l04', False),
          ('f96ef537', 'Medium stubble', 'beardstubble_mr1_005_straight_l03', False),
          ('61eede34', 'Heavy stubble', 'beardstubble_mr1_006_straight_l04', False),
          ('a5d7a767', 'Goatee', 'beardgoatee_mr1_003_straight_l05', False),
          ('dd236196', 'Full beard', 'beardfull_mr1_008_straight_l05', False))
BROWS = (('2e50b2e8', 'Her own brows', 'player_story000_00_browsangle_fr1_000_medium', False),
         ('ed030e9a', 'Angled brows', 'browsangle_fr1_000_medium', False),
         ('20eaffa6', 'Rounded long brows', 'browsround_fr1_002_long', False))
LASHES = (('5305781b', 'Her own lashes', 'player_story000_00_lashesnatural_fr1_000', False),
          ('dc8c5595', 'Natural lashes', 'lashesnatural_fr1_000', False),
          ('da4d2c04', 'Cat-eye lashes', 'lashescat_fr1_000', False),
          ('6fc9c623', 'Open lashes', 'lashesopen_fr1_002', False))
 
 
 
 
 
 
 
 
 
 
 
 
NPC_STYLES = (('d0ca3df5', 'Very long straight, centre part', 'hairlob_fr1_040_straight_l09_non_sm_n',
               ('Camila Fuentes', 'Gator Trainer')),
              ('9e2dd625', 'Very long straight, centre part, second style', 'hairlob_fr1_041_straight_l09_non_sm_n', ('Gator Trainer',)),
              ('f8a00219', 'Very long straight, swept back', 'hairlob_fr1_023_straight_l09_non_sb_m', ('Blair',)),
              ('9b3c1601', 'Very long straight, like Jojo’s', 'cs_jojo_hairbob_fr1_000_straight_l09_non_sm_m', ('Jojo',)),
              ('274607d2', 'Long straight, side part', 'hairlob_fr1_013_straight_l08_non_sl_n', ('Andrea',)),
              ('1e21faa6', 'Long straight with bangs, like Vicki’s', 'cs_vicki_hairlob_fr1_000_straight_l08_non_sf_n', ('Vicki',)))
NPC_STYLE_IDS = {int(i, 16) for i, _, _, _ in NPC_STYLES}
STORY_STYLE_IDS = STYLE_IDS | {int(i, 16) for i, _, _, _ in JASON_STYLES} | NPC_STYLE_IDS
STORY_COLOUR = 0xb9691420
BARBER_COLOUR = 0xafa8b4c2                                    
COLOUR_NAMES = {STORY_COLOUR: 'Story dark', BARBER_COLOUR: 'Brown Dark 001'}
COLOURS = ('story', 'keep')
KIT = re.compile(rb'\{"\$0x65121749":\{"\$data":"0x([0-9a-f]{8})"\},"\$0x3eaddcd7":\{"\$data":"0x([0-9a-f]{8})"\}\}')
TOKEN_AT = len(b'{"$0x65121749":{"$data":"0x')                


def _catalogue_slot(h):
     
    e = items.ITEMS.get(h)
    return int(e['s'], 16) if e and e['k'] == 'hair' else None


def _never_hair(h, slot):
     
    e = items.ITEMS.get(h)
    if e:
        return e['k'] != 'hair' or int(e['s'], 16) != slot
    return '%08x' % h in garmentdata.FOUND


def is_style(h):
     
    return (h in STORY_STYLE_IDS or h in hairdata.STYLES or _catalogue_slot(h) == STYLE_SLOT) and not _never_hair(h, STYLE_SLOT)


def is_colour(h):
     
    return (h == STORY_COLOUR or h in hairdata.COLOURS or _catalogue_slot(h) == COLOUR_SLOT) and not _never_hair(h, COLOUR_SLOT)


def name(h):
     
    hair = '%08x' % h in hairdata.NAMES or _catalogue_slot(h) is not None or h in COLOUR_NAMES
    return (next((n for i, n, _, _ in STYLES + JASON_STYLES + BEARDS + BROWS + LASHES + NPC_STYLES if int(i, 16) == h), None)
            or (gamenames.text(h) if hair else None)
            or COLOUR_NAMES.get(h) or hairdata.NAMES.get('%08x' % h))


def _named(hs):
     
    return '; '.join(sorted({name(h) or '%08x' % h for h in hs}))


 
REASONS = ('entry_missing', 'entry_twice', 'records_layout', 'record_layout', 'kit_layout', 'two_styles', 'two_colours')
KIT_NAME = re.compile(rb'"\$0x65121749":\{"\$data":"0x([0-9a-f]{8})"\}')
KIT_STATE = re.compile(rb'"\$0x3eaddcd7":\{"\$data":"0x([0-9a-f]{8})"\}')


def _layout(reason=None):
     
    return fl.FeatureError('hair_layout', reason)


def _kit(t, ka, kz):
     
    k = KIT.fullmatch(t[ka:kz])
    if k:
        return int(k.group(1), 16), int(k.group(2), 16), ka + TOKEN_AT
    try:
        o = json.loads(t[ka:kz])
        name_ = int(o[P.K_KIT]['$data'], 16)
    except (ValueError, KeyError, TypeError, IndexError):
        o, name_ = None, None
    if name_ is not None and not (is_style(name_) or is_colour(name_)):
        return None                                         
    names, states = list(KIT_NAME.finditer(t, ka, kz)), list(KIT_STATE.finditer(t, ka, kz))
    if o is None or len(names) != 1 or len(states) != 1 or int(names[0].group(1), 16) != name_:
        raise _layout('kit_layout')
    return name_, int(states[0].group(1), 16), names[0].start(1)


def _hair(t, who, notes=None):
     
    try:
        s, _ = fl.walk(t, fl.CODE, fl.key(LOOKS), K_OUTFITS)
        entries = fl.elements(t, s)
    except (fl.FeatureError, ValueError, IndexError, KeyError, TypeError) as e:
        raise _layout('entry_missing') from e
    mine = []
    for a, _ in entries:
        if t[a] != ord('{'):
            continue
        m = {k: (vs, ve) for k, vs, ve in fl.members(t, a)}
        if '$key' in m and t[slice(*m['$key'])] == b'"0x%08x"' % P.OUTFIT_KEY[who]:
            mine.append(m)
    if not mine:
        raise _layout('entry_missing')
    if len(mine) > 1:
        raise _layout('entry_twice')
    if K_SAVED not in mine[0] or t[mine[0][K_SAVED][0]] != ord('['):
        raise _layout('records_layout')
    out = []
    for ra, _ in fl.elements(t, mine[0][K_SAVED][0]):
        twoc = []
        try:
            rec = _record(t, ra, twoc)
        except fl.FeatureError as e:                        
            if notes is not None:
                notes.setdefault('skipped', []).append((e.slot, e.detail))
            continue
        if rec is None:
            continue
        slot, style, colour, other = rec
        if other and notes is not None:
            notes.setdefault('other', []).append((slot,) + other)
        if twoc and style and notes is not None:
            notes.setdefault('twoColours', []).append((slot, twoc))
        if style or colour:
            out.append((slot, style, None if other else colour))
    return out


def _record(t, ra, twoc=None):
     
    def bad(reason, slot=None):
        e = _layout(reason)
        e.slot = slot
        return e
    if t[ra] != ord('{'):
        raise bad('record_layout')
    rm = {k: (vs, ve) for k, vs, ve in fl.members(t, ra)}
    key = re.fullmatch(rb'"0x([0-9a-f]{8})"', t[slice(*rm.get('$key', (0, 0)))])
    if not key:
        raise bad('record_layout')
    slot = int(key.group(1), 16)
    if slot in OUTFIT_SLOTS:
        return None                                         
    if K_KITS not in rm or t[rm[K_KITS][0]] != ord('['):
        raise bad('record_layout', slot)
    style = colour = other = None
    colours = []
    for ka, kz in fl.elements(t, rm[K_KITS][0]):
        try:
            k = _kit(t, ka, kz)
        except fl.FeatureError:
            raise bad('kit_layout', slot) from None
        if k is None:
            continue
        h, state, at = k
        kind = 'style' if is_style(h) else 'colour' if is_colour(h) else None
        if kind is None:
            continue
        if kind == 'colour':
            colours.append(h)
        if (style if kind == 'style' else colour) is not None and not (kind == 'colour' and twoc is not None):
            raise bad('two_styles' if kind == 'style' else 'two_colours', slot)
        if state != BASE and other is None:
            other = (h, state)
        if kind == 'style':
            style = (h, at)
        elif colour is None:
            colour = (h, at)
    if len(colours) > 1:                                    
        twoc[:] = colours
        colour = None
    return slot, style, colour, other


def _current(recs, i):
     
    for slot, *kits in sorted(recs, key=lambda r: r[0] != BASE_RECORD):
        if kits[i - 1]:
            return kits[i - 1][0]
    return None


 
def read(b):
     
    t = fl.Save(b).text(LOOKS)
    chars = []
    for who in WHO:
        c = {'key': who, 'name': P.NAME[who], 'style': None, 'colour': None, 'records': 0, 'styles': [], 'colours': [],
             'problem': None, 'problemReason': None, 'problemRecord': None, 'otherState': [], 'skipped': [], 'twoColours': []}
        notes = {}
        try:
            recs = _hair(t, who, notes)
        except fl.FeatureError as e:
            c['problem'] = str(e)
            c['problemReason'] = getattr(e, 'detail', None)
            chars.append(c)
            continue
        other, skipped = notes.get('other', []), notes.get('skipped', [])
        styles = [r[1][0] for r in recs if r[1]]
        colours = [r[2][0] for r in recs if r[2]]
        st, co = _current(recs, 1), _current(recs, 2)
        c.update(style='%08x' % st if st is not None else None, colour='%08x' % co if co is not None else None,
                 styleName=name(st) if st is not None else None, colourName=name(co) if co is not None else None,
                 records=len(styles), styles=sorted({'%08x' % h for h in styles}), colours=sorted({'%08x' % h for h in colours}),
                 names={'%08x' % h: name(h) for h in set(styles) | set(colours) | {x[1] for x in other} if name(h)},
                 problem=None if styles else 'no_hair',
                 otherState=[{'record': '%08x' % sl, 'kit': '%08x' % h, 'state': '%08x' % stt} for sl, h, stt in other],
                 skipped=[{'record': '%08x' % sl if sl is not None else None, 'reason': why} for sl, why in skipped],
                 twoColours=[{'record': '%08x' % sl, 'kits': ['%08x' % h for h in hs]} for sl, hs in notes.get('twoColours', [])])
        if not styles:                      
            c['problemReason'] = skipped[0][1] if skipped else 'style_unknown' if colours else None
            c['problemRecord'] = '%08x' % skipped[0][0] if skipped and skipped[0][0] is not None else None
        chars.append(c)
    import lookrepair                                     
    try:
        repair = lookrepair.read(b)
    except (fl.FeatureError, ValueError, KeyError, TypeError, IndexError):
        repair = {'problem': 'look_layout', 'detail': None, 'lucia': []}
    return {'characters': chars, 'repair': repair, 'storyColour': '%08x' % STORY_COLOUR, 'barberColour': '%08x' % BARBER_COLOUR,
            'styles': [{'id': i, 'name': n, 'model': m, 'tested': tested} for i, n, m, tested in STYLES]}


 
def _norm(edit):
     
    if not isinstance(edit, dict):
        raise fl.FeatureError('bad_request')
    out = {}
    for who, v in edit.items():
        if who not in WHO:
            raise fl.FeatureError('not_offered', 'Story hairstyles are for Lucia only, not %s' % who)
        if not isinstance(v, dict) or not isinstance(v.get('style'), str):
            raise fl.FeatureError('bad_request')
        colour = v.get('colour', 'keep')
        if colour not in COLOURS:
            raise fl.FeatureError('bad_request')
        g = re.fullmatch(r'(?:0x)?([0-9a-fA-F]{8})', v['style'])
        if not g or int(g.group(1), 16) not in STYLE_IDS:
            raise fl.FeatureError('not_offered', 'Story hairstyle %s is not one this version offers' % v['style'])
        out[who] = (int(g.group(1), 16), colour)
    return out


def _plan(t, who, style, colour):
     
    notes = {}
    recs = _hair(t, who, notes)
    if not any(r[1] for r in recs):
        sk = notes.get('skipped')
        raise fl.FeatureError('no_hair', ('%s (record %s)' % (sk[0][1], '%08x' % sk[0][0] if sk[0][0] is not None else '?')) if sk
                              else 'style_unknown' if any(r[2] for r in recs) else None)
    if colour == 'story' and not any(r[2] for r in recs if r[1]) and not notes.get('other') and not notes.get('twoColours'):
        raise fl.FeatureError('no_hair')                   
    out = []
    for _slot, st, co in recs:
        if not st:
            continue                                        
        if st[0] != style:
            out.append((st[1], st[0], style))
        if colour == 'story' and co and co[0] != STORY_COLOUR:
            out.append((co[1], co[0], STORY_COLOUR))
    return out


def _verify(t0, t, plan, who, style, colour):
     
    if len(t) != len(t0):
        raise fl.FeatureError('verify_failed')
    for _, old, new in plan:                              
        if not ((is_style(old) and is_style(new)) or (is_colour(old) and is_colour(new))):
            raise fl.FeatureError('verify_failed')
    at = 0
    for p in sorted(p for p, _, _ in plan) + [len(t)]:    
        if t0[at:p] != t[at:p]:
            raise fl.FeatureError('verify_failed')
        at = p + 8
    try:
        json.loads(t)
        recs = _hair(t, who)
    except (ValueError, fl.FeatureError) as e:
        raise fl.FeatureError('verify_failed') from e
    for _slot, st, co in recs:
        if st and st[0] != style:
            raise fl.FeatureError('verify_failed')
        if st and co and colour == 'story' and co[0] != STORY_COLOUR:
            raise fl.FeatureError('verify_failed')


def preview(b, edit):
     
    t = fl.Save(b).text(LOOKS)
    return {who: {'records': sum(1 for r in _hair(t, who) if r[1]),
                  'changes': [('%08x' % o, '%08x' % n) for _, o, n in _plan(t, who, style, colour)]}
            for who, (style, colour) in _norm(edit).items()}


def apply(b, edit):
     
    if not isinstance(edit, dict):
        raise fl.FeatureError('bad_request')
    styles, log = {}, []
    for who, v in edit.items():
        if who not in WHO:
            raise fl.FeatureError('not_offered', 'Story hairstyles are for Lucia only, not %s' % who)
        if not isinstance(v, dict) or not isinstance(v.get('repair', False), bool):
            raise fl.FeatureError('bad_request')
        if v.get('repair'):
            import lookrepair
            b, rlog = lookrepair.apply(b, who)
            log += rlog
        rest = {k: x for k, x in v.items() if k != 'repair'}
        if rest or not v.get('repair'):
            styles[who] = rest
    if not styles:
        return b, log
    out, slog = _apply_style(b, styles)
    return out, log + slog


def _apply_style(b, edit):
    plans = _norm(edit)
    s = fl.Save(b)
    t0 = s.text(LOOKS)
    t = bytearray(t0)
    log = []
    for who, (style, colour) in plans.items():
        before = bytes(t)
        plan = _plan(before, who, style, colour)
        for pos, old, new in plan:
            if t[pos:pos + 8] != b'%08x' % old:
                raise fl.FeatureError('verify_failed')
            t[pos:pos + 8] = b'%08x' % new
        _verify(before, bytes(t), plan, who, style, colour)
        to = name(style)
        notes = {}
        recs = sum(1 for r in _hair(bytes(t), who, notes) if r[1])
        olds = {o for _, o, n in plan if n == style}
        if olds:
            log.append({'what': FEATURE, 'feature': FEATURE, 'character': who,
                        'label': 'Story hairstyle (%s)' % P.NAME[who], 'from': _named(olds), 'to': to, 'records': recs,
                        'otherState': ['%08x' % x[0] for x in notes.get('other', [])],        
                        'skipped': ['%s %s' % ('%08x' % sl if sl is not None else '?', why) for sl, why in notes.get('skipped', [])],
                        'twoColours': ['%08x' % sl for sl, _ in notes.get('twoColours', [])]})    
        cols = {o for _, o, n in plan if n == STORY_COLOUR}
        if cols:
            log.append({'what': FEATURE, 'feature': FEATURE, 'character': who,
                        'label': 'Story hair colour (%s)' % P.NAME[who], 'from': _named(cols), 'to': COLOUR_NAMES[STORY_COLOUR],
                        'records': recs})
     
     
    import barber as BB                                       
    inv0 = inv = None
    for who, (style, colour) in plans.items():
        held = [r[1][0] for r in _hair(bytes(t), who) if r[1]]
        if not held or any(k != style for k in held):
            continue
        if inv is None:
            try:
                inv0 = inv = s.text(money.SEC_INV)
            except Exception:                                 
                break
        new, kept, why = BB.cut_style(inv, who, {'%08x' % style})
        entry = next((x for x in log if x['character'] == who and x['label'].startswith('Story hairstyle')), None)
        if kept is not None:
            if BB.cut_style(new, who)[1] is not None:          
                raise fl.FeatureError('verify_failed')
            inv = new
            if entry is None:                                
                entry = {'what': FEATURE, 'feature': FEATURE, 'character': who, 'label': 'Story hairstyle (%s)' % P.NAME[who],
                         'from': name(style), 'to': name(style), 'records': 0, 'otherState': [], 'skipped': [], 'twoColours': []}
                log.insert(0, entry)
            entry['styleRow'], entry['styleItem'] = 'out', kept['item']
            if kept.get('several'):                          
                entry['styleItems'] = kept['items']
                entry['note'] = BB.several_note(entry['label'], who, kept)
        elif why in BB.ROW_WHY and entry is not None:
            entry['styleRow'] = 'kept'
            entry['note'] = BB.ROW_KEPT % (entry['label'], P.NAME[who], BB.ROW_WHY[why])
    if bytes(t) == t0 and inv == inv0:
        return b, log
    if bytes(t) != t0:
        s.set_text(LOOKS, bytes(t))
    if inv != inv0:
        s.set_text(money.SEC_INV, inv)
    out = s.build()
     
    s2, s0 = fl.Save(out), fl.Save(b)
    edited = {s0.index(LOOKS)} | ({s0.index(money.SEC_INV)} if inv != inv0 else set())
    if len(s2.secs) != len(s0.secs) or any(x != y for i, (x, y) in enumerate(zip(s0.secs, s2.secs)) if i not in edited) \
            or s2.text(LOOKS) != bytes(t) or (inv != inv0 and s2.text(money.SEC_INV) != inv):
        raise fl.FeatureError('verify_failed')
    return out, log
