# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import featurelib as fl
import heistprep

FEATURE = 'radio'
SEC = 0x1ed95b5e                                    
SCRIPT, INNER = '$0x24d043f2', '$0x45a134ec'
K_TRACKS = '$0xbc15b440'                            
K_STATION, K_TRACK, K_ON = '$0x3a1b32bb', '$0x30712217', '$0xfc48fc80'
K_STATIONS = '$0x9628c93b'                          
VCRR = 0xa7e557a1
VAULT = 0x914c61b6                                  
NO_STATION = b'[{"$0x3a1b32bb":{"$data":"0x00000000"}}]'       
VAULT_ON = b'[{"$0x3a1b32bb":{"$data":"0x%08x"}}]' % VAULT      
 
STATIONS = {0x48548c26: 'Media Player', 0x89290e4e: 'Flash FM', 0xa7e557a1: 'VCRR', 0xc93a6878: 'V-Rock',
            0xf7aa5da0: 'Vice City FM', 0xbd4f1e73: 'Honey FM', 0xa9a65866: 'Cocoteo FM', 0x5869fb39: 'The Chamber 106.6',
            0xcbecb4f9: 'Stockyard FM', 0xef31c3e4: 'Kaleidoscope FM', 0xf3992334: 'AfroBank FM', 0xbd3ee99f: 'Gloriana Blues Radio',
            0x6c585bec: 'Emotion 98.3', 0x52d5c2c4: 'Symphony FM', 0x1e46dd6f: 'Radio La Ola', 0xf2082835: 'Back Country Radio',
            0xcbc02b72: 'Dirty South Classics', 0x914c61b6: 'The Vault Radio'}


def _rows(t):
     
    inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC), INNER)
    lst, _ = fl.member(t, inner_s, K_TRACKS)
    out = []
    for s, e in fl.elements(t, lst):
        m = fl.members(t, s)
        if sorted(k for k, _, _ in m) != sorted((K_STATION, K_TRACK, K_ON)):
            raise fl.FeatureError('layout_changed')
        v = {}
        for k, vs, ve in m:
            if k == K_ON:
                tok = t[vs:ve]
                if tok not in (b'true', b'false'):
                    raise fl.FeatureError('layout_changed')
                v[k] = (tok == b'true', (vs, ve))
            else:
                v[k] = heistprep._id(t, vs)
        out.append((v[K_STATION], v[K_TRACK], v[K_ON][0], v[K_ON][1]))
    return lst, out


def _stations(t):
     
    inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC), INNER)
    vs, ve = fl.member(t, inner_s, K_STATIONS)
    return (vs, ve), {NO_STATION: 'off', VAULT_ON: 'on'}.get(t[vs:ve])


def read(b):
     
    try:
        t = fl.Save(b).text(SEC)
        _, rows = _rows(t)
    except (fl.money.SaveError, ValueError, KeyError, IndexError):
        return {'feature': FEATURE, 'stations': [], 'problem': 'layout_changed', 'risk': 'experimental'}
    try:
        state = _stations(t)[1]
    except (fl.FeatureError, ValueError, IndexError):
        state = None
    by = {}
    for st, _, on, _ in rows:
        x = by.setdefault(st, {'id': fl.hexid(st), 'name': STATIONS.get(st), 'rows': 0, 'locked': 0, 'talk': st == VCRR})
        x['rows'] += 1
        x['locked'] += not on
    stations = sorted(by.values(), key=lambda x: (x['talk'], x['name'] is None, x['name'] or '', x['id']))
    music = sum(x['locked'] for x in stations if not x['talk'])
    talk = sum(x['locked'] for x in stations if x['talk'])
    vault = {'id': fl.hexid(VAULT), 'name': STATIONS[VAULT], 'unlocked': state == 'on', 'canUnlock': state == 'off',
             'problem': None if state else 'layout_changed'}
    return {'feature': FEATURE, 'stations': stations, 'rows': len(rows), 'lockedMusic': music, 'lockedTalk': talk,
            'vault': vault, 'risk': 'experimental'}


def apply(b, choice):
     
    if not isinstance(choice, dict) or set(choice) - {'unlock', 'vault'} or choice.get('unlock') not in ('music', 'all', None) \
            or choice.get('vault') not in (True, False, None):
        raise fl.FeatureError('bad_request')
    if not choice.get('unlock') and not choice.get('vault'):
        return b, []
    talk = choice.get('unlock') == 'all'
    s = fl.Save(b)
    before = s.text(SEC)
    _, rows = _rows(before)
    pick = [i for i, (st, _, on, _) in enumerate(rows) if not on and (talk or st != VCRR)] if choice.get('unlock') else []
    vault = False
    if choice.get('vault'):
        (vs, ve), state = _stations(before)
        if state is None:
            raise fl.FeatureError('layout_changed')
        vault = state == 'off'
    if not pick and not vault:
        return b, []
    t = before
    if vault:                                       
        t = t[:vs] + VAULT_ON + t[ve:]              
    for i in reversed(pick):                        
        vs2, ve2 = rows[i][3]
        t = t[:vs2] + b'true' + t[ve2:]
    _, rows2 = _rows(t)
    want = [(st, tr, on or i in set(pick)) for i, (st, tr, on, _) in enumerate(rows)]
    if [(st, tr, on) for st, tr, on, _ in rows2] != want or len(t) != len(before) - len(pick):
        raise fl.FeatureError('verify_failed')
    if vault and _stations(t)[1] != 'on':
        raise fl.FeatureError('verify_failed')
    d0, d1 = json.loads(before), json.loads(t)
    for d in (d0, d1):
        inner = d[SCRIPT][fl.key(SEC)][INNER]
        for r in inner[K_TRACKS]:
            r[K_ON] = None
        if vault:
            inner[K_STATIONS] = None
    if d0 != d1:
        raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    out = s.build()
    heistprep._others_unchanged(b, out, SEC, t)
    log = []
    if pick:
        n_talk = sum(1 for i in pick if rows[i][0] == VCRR)
        log.append({'what': 'radio', 'label': 'Locked radio tracks', 'from': len([r for r in rows if not r[2]]),
                    'to': len([r for r in rows2 if not r[2]]), 'unlocked': len(pick) - n_talk, 'talk': n_talk})
    if vault:
        log.append({'what': 'radio_station', 'label': 'Radio station: ' + STATIONS[VAULT], 'station': fl.hexid(VAULT),
                    'from': 'locked', 'to': 'unlocked'})
    return out, log
