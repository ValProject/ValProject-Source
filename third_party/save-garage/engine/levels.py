# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json
import re

import featurelib as fl
import growth

FEATURE = 'levels'
SEC = 0x46f14889                                      
PATH = ('$0x24d043f2', fl.key(SEC), '$0x45a134ec')    
RECORD = {'lucia': '$0x149f1b42', 'jason': '$0x6e3c5198'}
OWNER = {'lucia': 'charlucia', 'jason': 'charjason'}
NAME = {'lucia': 'Lucia', 'jason': 'Jason'}
ATTRS = ('muscle', 'cardio', 'focus')
LEVEL = {'muscle': '$0x2c4379f2', 'cardio': '$0x381bd0ae', 'focus': '$0xd3de8c6b'}
POINTS = {'muscle': '$0x6d5fdcac', 'cardio': '$0xbbacaf36', 'focus': '$0x168792d9'}
PROGRESS = '$0x98a91935'                              
LEVEL_MAX = {'muscle': 4, 'cardio': 3, 'focus': 3}    
 
CHAR_MAX = {'lucia': dict(LEVEL_MAX), 'jason': dict(LEVEL_MAX, muscle=3)}
LABEL = {'muscle': 'Strength', 'cardio': 'Cardio', 'focus': 'Focus'}
KEEP_COUNTS = ('cardio', 'focus', 'weight')           
WEIGHT_LEVEL, WEIGHT_POINTS = '$0x1f03ac22', '$0x08afad69'    
WEIGHT_MAX = 3                                        
WEIGHT_AT_TOP = 0                                     
WEIGHT_OFFERED = True                                 
 
METER = {'muscle': '$0x9e5680ec', 'cardio': '$0x62d12a89'}
 
SLOT_MUSCLE, SLOT_WEIGHT = 29, 14                     
MUSCLE_LOOK = {'lucia': (40, 60, 80, 90, 100), 'jason': (40, 60, 80, 100)}    
WEIGHT_LOOK = (40, 60, 80, 100)                       
_INT = re.compile(rb'-?(?:0|[1-9][0-9]*)')


def _token(t, who, k):
    try:
        s, e = fl.walk(t, *PATH, RECORD[who], k)
    except (fl.FeatureError, IndexError):
        raise fl.FeatureError('levels_layout')
    if not _INT.fullmatch(t[s:e]):
        raise fl.FeatureError('levels_layout')
    return (s, e), int(t[s:e])


def _physique(t):
     
    out = {who: {a: {'level': _token(t, who, LEVEL[a]), 'points': _token(t, who, POINTS[a])} for a in ATTRS}
           for who in RECORD}
    for who in RECORD:
        out[who]['muscle']['progress'] = _token(t, who, PROGRESS)
        for a, k in METER.items():                     
            try:
                out[who][a]['meter'] = _token(t, who, k)
            except fl.FeatureError:
                out[who][a]['meter'] = None
        try:                                           
            out[who]['weight'] = {'level': _token(t, who, WEIGHT_LEVEL), 'points': _token(t, who, WEIGHT_POINTS)}
        except fl.FeatureError:
            out[who]['weight'] = None
    return out


def _load(b):
     
    s = fl.Save(b)
    try:
        t = s.text(SEC)
    except fl.money.SaveError:                        
        raise fl.FeatureError('levels_layout')
    ph = _physique(t)
    st = fl.Stats(s.text(fl.STATS))
    if any(st.row('currentlevel', a, o) is None for a in ATTRS for o in OWNER.values()):
        raise fl.FeatureError('levels_layout')
    for who in RECORD:                                
        w = ph[who]['weight']
        if w is not None and any(not isinstance(st.value(k, 'weight', OWNER[who]), int)
                                 for k in ('currentlevel', 'numlevelups', 'numleveldowns')):
            ph[who]['weight'] = None                  
    return s, ph, st


def _looks(s):
     
    out = {}
    try:
        t = s.text(growth.SEC)
        start, _ = fl.walk(t, *growth.PATH)
        for es, _ in fl.elements(t, start):
            name = growth._hash(t, *fl.member(t, es, growth.K_NAME))
            who = next((w for w in RECORD if fl.h(w) == name), None)
            if who is None or who in out:
                continue
            data, tokens = fl.typed_values(t, fl.member(t, es, growth.K_ATTRS)[0])
            if data is None or len(tokens) <= max(SLOT_MUSCLE, SLOT_WEIGHT):
                continue
            spans, at = [], data[0]
            for tok in tokens:
                spans.append((at, at + len(tok)))
                at += len(tok) + 1
            if all(_INT.fullmatch(tokens[i]) for i in (SLOT_MUSCLE, SLOT_WEIGHT)):
                out[who] = {i: (spans[i], int(tokens[i])) for i in (SLOT_MUSCLE, SLOT_WEIGHT)}
    except (fl.money.SaveError, fl.FeatureError, IndexError, ValueError, KeyError):
        return {}
    return out


def _look_of(who, strength, weight):
     
    return {SLOT_MUSCLE: MUSCLE_LOOK[who][strength], SLOT_WEIGHT: WEIGHT_LOOK[weight]}


def _in_range(v):
    return min(max(v, 0), WEIGHT_MAX)


def _weight_with(who, strength, weight):
     
    return WEIGHT_AT_TOP if strength >= CHAR_MAX[who]['muscle'] else weight


def _count(st, a, o, v, label):
     
    ups, downs = st.value('numlevelups', a, o), st.value('numleveldowns', a, o)
    if not isinstance(ups, int) or not isinstance(downs, int) or ups - downs == v:
        return
    if ups - downs < v:
        st.set('numlevelups', a, v + downs, label, owner=o)
    else:
        st.set('numleveldowns', a, ups - v, label, owner=o)


def _body(ph, st, who, look=None):
     
    w = ph[who]['weight']
    if w is None:
        return None
    o = OWNER[who]
    lvl, prog, raw = ph[who]['muscle']['level'][1], ph[who]['muscle']['progress'][1], w['level'][1]
    stat, ups, downs = (st.value(k, 'weight', o) for k in ('currentlevel', 'numlevelups', 'numleveldowns'))
    top = CHAR_MAX[who]['muscle']
    problems = []
    if lvl > top or (st.value('currentlevel', 'muscle', o) or 0) > top or prog // 4 > top:
        problems.append('above_top')                  
    if prog != 4 * lvl + raw:
        problems.append('body_value')                 
    if not 0 <= raw <= WEIGHT_MAX or not 0 <= stat <= WEIGHT_MAX:
        problems.append('weight_range')               
    if stat != raw or ups - downs != stat:
        problems.append('weight_copies')              
    if ph[who]['muscle']['points'][1] or w['points'][1]:
        problems.append('points')                     
    if (lvl >= top and raw > WEIGHT_AT_TOP) or 4 * top + WEIGHT_AT_TOP < prog < 4 * (top + 1):
        problems.append('top_weight')                 
    pick, weight = min(lvl, top), _in_range(raw)
    shown = None
    if look:
        shown = {'muscle': look[SLOT_MUSCLE][1], 'weight': look[SLOT_WEIGHT][1]}
        want = _look_of(who, pick, weight)
        if any(look[i][1] != v for i, v in want.items()):
            problems.append('look')                   
    if pick == top and weight > WEIGHT_AT_TOP:
        pick = top - 1                                
    return {'value': prog, 'level': lvl, 'weight': weight, 'pick': pick,
            'expected': 4 * pick + _weight_with(who, pick, weight), 'look': shown, 'problems': problems,
            'needsRepair': bool(problems)}


def read(b):
    try:
        sv, ph, st = _load(b)
        looks, problem = _looks(sv), None
    except fl.FeatureError as e:
        ph, st, looks, problem = None, None, {}, str(e)
    chars = []
    for who in RECORD:
        lv = {}
        if not problem:
            for a in ATTRS:
                lv[a] = {'value': ph[who][a]['level'][1], 'stat': st.value('currentlevel', a, OWNER[who]),
                         'max': CHAR_MAX[who][a]}
            prog = ph[who]['muscle']['progress'][1]
            lv['muscle'].update(progress=prog, progressConsistent=prog // 4 == lv['muscle']['value'])
            for a in ATTRS:                                
                top, x = CHAR_MAX[who][a], lv[a]
                x['stuck'] = x['value'] > top or (x['stat'] or 0) > top or (a == 'muscle' and prog // 4 > top)
        weight = body = None
        if not problem and ph[who]['weight'] is not None:
            wv = ph[who]['weight']['level'][1]
            stat = st.value('currentlevel', 'weight', OWNER[who])
            out = any(not 0 <= x <= WEIGHT_MAX for x in (wv, stat, prog % 4))
            weight = {'value': _in_range(wv), 'raw': wv, 'stat': stat, 'max': WEIGHT_MAX, 'outOfRange': out,
                      'inShape': prog % 4, 'consistent': prog % 4 == wv, 'bodyShape': prog}
            body = _body(ph, st, who, looks.get(who))
        chars.append({'key': who, 'name': NAME[who], 'levels': lv, 'weight': weight, 'body': body})
    return {'feature': FEATURE, 'characters': chars, 'max': LEVEL_MAX, 'charMax': CHAR_MAX, 'weightMax': WEIGHT_MAX,
            'weightOffered': WEIGHT_OFFERED, 'problem': problem, 'repair': _repair_choice(chars), 'risk': 'experimental'}


def _repair_choice(chars):
     
    out = {}
    for ch in chars:
        body = ch.get('body')
        for a, x in ch['levels'].items():
            if x.get('stuck') and not (a == 'muscle' and body):
                out.setdefault(ch['key'], {})[a] = CHAR_MAX[ch['key']][a]
        if body and body['needsRepair']:
            out.setdefault(ch['key'], {})['body'] = body['pick']
    return out or None


def _checked(choice):
     
    if not isinstance(choice, dict) or not choice or set(choice) - set(RECORD):
        raise fl.FeatureError('bad_request')
    out = {}
    for who, c in choice.items():
        if not isinstance(c, dict) or set(c) - set(ATTRS) - {'weight', 'body'}:
            raise fl.FeatureError('bad_request')
        for a, v in c.items():
            if isinstance(v, bool) or not isinstance(v, int):
                raise fl.FeatureError('bad_request')
            if a == 'weight' and not WEIGHT_OFFERED:
                raise fl.FeatureError('weight_withdrawn')
            top = WEIGHT_MAX if a == 'weight' else CHAR_MAX[who]['muscle' if a == 'body' else a]
            if not 0 <= v <= top:
                raise fl.FeatureError('out_of_range')
            out.setdefault(who, {})[a] = v
        if 'body' in c and 'muscle' in c and c['body'] != c['muscle']:
            raise fl.FeatureError('bad_request')
    return out


def apply(b, choice):
     
    want = _checked(choice)
    s, ph, st = _load(b)
    if any(('body' in c or 'weight' in c) and ph[who]['weight'] is None for who, c in want.items()):
        raise fl.FeatureError('levels_layout', "this save doesn't hold the weight where the game keeps it")
    t = s.text(SEC)
    looks = _looks(s)
    edits, log, look_edits = [], [], []

    def meter(who, a):                                 
        m = ph[who][a].get('meter')
        if m is not None and m[1]:
            edits.append((m[0], 0))

    for who, c in want.items():
        o = OWNER[who]
        c = dict(c)
        if 'body' in c:
            c['muscle'] = c.pop('body')
        w = ph[who]['weight']
        if w is not None and ('weight' in c or 'muscle' in c):
             
            (span, now), (pspan, points) = ph[who]['muscle']['level'], ph[who]['muscle']['points']
            (wspan, raw), (wpspan, wpoints) = w['level'], w['points']
            prog_span, prog = ph[who]['muscle']['progress']
            sv = c.get('muscle', min(now, CHAR_MAX[who]['muscle']))
            wv = _weight_with(who, sv, c.get('weight', _in_range(raw)))    
            label, wlabel = 'Strength level (%s)' % NAME[who], 'Weight level (%s)' % NAME[who]
            stat_now, wstat = st.value('currentlevel', 'muscle', o), st.value('currentlevel', 'weight', o)
            ups, downs = st.value('numlevelups', 'weight', o), st.value('numleveldowns', 'weight', o)
            if now != sv:
                edits.append((span, sv))
                meter(who, 'muscle')
            if points:
                edits.append((pspan, 0))
            if raw != wv:
                edits.append((wspan, wv))
            if wpoints:
                edits.append((wpspan, 0))
            if prog != 4 * sv + wv:
                edits.append((prog_span, 4 * sv + wv))
            st.set('currentlevel', 'muscle', sv, label, owner=o)
            st.set('currentlevel', 'weight', wv, wlabel, owner=o)
            _count(st, 'weight', o, wv, wlabel)
             
            moved = set()
            for i, v in _look_of(who, sv, wv).items() if who in looks else ():
                if looks[who][i][1] != v:
                    look_edits.append((looks[who][i][0], v))
                    moved.add(i)
             
            if now != sv or stat_now != sv or prog // 4 != sv or points or SLOT_MUSCLE in moved:
                log.append({'what': 'world', 'label': label, 'from': now + 1, 'to': sv + 1})
            if raw != wv or wstat != wv or ups - downs != wv or wpoints or prog % 4 != wv or SLOT_WEIGHT in moved:
                log.append({'what': 'world', 'label': wlabel, 'from': raw + 1, 'to': wv + 1})
            c.pop('muscle', None)
            c.pop('weight', None)
        for a, v in c.items():                         
            (span, now), (pspan, points) = ph[who][a]['level'], ph[who][a]['points']
            label = '%s level (%s)' % (LABEL[a], NAME[who])
            stat_now = st.value('currentlevel', a, o)
            if now != v:
                edits.append((span, v))
                meter(who, a)
                if points:
                    edits.append((pspan, 0))
            moved = False
            if a == 'muscle':                          
                prog_span, prog = ph[who][a]['progress']
                if prog // 4 != v or prog % 4 > WEIGHT_MAX:
                    edits.append((prog_span, 4 * v))
                    moved = True
            st.set('currentlevel', a, v, label, owner=o)
            if a in KEEP_COUNTS:
                _count(st, a, o, v, label)
            if now != v or stat_now != v or moved:
                log.append({'what': 'world', 'label': label, 'from': now + 1, 'to': v + 1})
    if not log:
        return b, []
    for (vs, ve), v in sorted(edits, reverse=True):       
        t = fl.splice(t, vs, ve, b'%d' % v)
    json.loads(t)
    s.set_text(SEC, t)
    if look_edits:
        at = s.text(growth.SEC)
        for (vs, ve), v in sorted(look_edits, reverse=True):
            at = fl.splice(at, vs, ve, b'%d' % v)
        json.loads(at)
        s.set_text(growth.SEC, at)
    txt, _ = st.apply()
    s.set_text(fl.STATS, txt)
    out = s.build()
    after = read(out)                                      
    if after['problem']:
        raise fl.FeatureError('verify_failed')
    for ch in after['characters']:
        c = dict(want.get(ch['key'], {}))
        if 'body' in c:
            c['muscle'] = c.pop('body')
        for a, v in c.items():
            if a == 'weight':                          
                v = _weight_with(ch['key'], ch['levels']['muscle']['value'], v)
                if not ch['weight'] or ch['weight']['raw'] != v or ch['weight']['stat'] != v:
                    raise fl.FeatureError('verify_failed')
                continue
            if ch['levels'][a]['value'] != v or ch['levels'][a]['stat'] != v:
                raise fl.FeatureError('verify_failed')
            if a == 'muscle' and not ch['levels'][a]['progressConsistent']:
                raise fl.FeatureError('verify_failed')
        if ('muscle' in c or 'weight' in c) and ch['body'] is not None:
            body = ch['body']
            if body['needsRepair'] or body['value'] != 4 * ch['levels']['muscle']['value'] + ch['weight']['raw']:
                raise fl.FeatureError('verify_failed')
    return out, log


def repair(b):
     
    choice = read(b)
    if choice['problem']:
        raise fl.FeatureError(choice['problem'])
    return apply(b, choice['repair']) if choice['repair'] else (b, [])
