# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import featurelib as fl
import socialposts

FEATURE = 'storyFixes'
SEC = 0xd9851844                                    
SCRIPT, INNER = '$0x24d043f2', '$0x45a134ec'        
K_FLOW = '$0xb1c573d9'                              
K_STATE = '$0x34a340f1'                             
K_CMDS = '$0xaabfe8db'                              
K_NODES = '$0xe528edb8'                             
K_ID = '$0xe30a73b2'                                
K_ACT = '$0xfd24cf9c'                               
K_TRIG = '$0x7c27f103'                              
CMD_KEYS = (K_ID, K_ACT, K_TRIG)                    

 
HEAVY_LIFTING = 0xc78679a8
PHOTO_SHOOT = 0xb8033a30
MAKING_GAINZ = 0x5184743f

FIXES = [
    {'key': 'raulCall', 'name': 'Raul won’t call Lucia (Chapter 4)', 'flow': 0x377f9929, 'chapter': 4,
     'after': HEAVY_LIFTING, 'until': MAKING_GAINZ, 'activationCount': 1, 'triggeredResults': 0,
     'status': 'reported'},
]
BY_KEY = {f['key']: f for f in FIXES}


def _s32(x):
    x &= fl.M32
    return x - (1 << 32) if x & 0x80000000 else x


 
def _spans(t):
     
    inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC), INNER)
    flow_s, _ = fl.member(t, inner_s, K_FLOW)
    cmds_s, _ = fl.member(t, flow_s, K_CMDS)
    nodes_s, _ = fl.member(t, flow_s, K_NODES)
    return cmds_s, nodes_s, flow_s


def _int(t, vs, ve):
    tok = t[vs:ve]
    if not tok or not tok.lstrip(b'-').isdigit():
        raise fl.FeatureError('layout_changed')
    return int(tok)


def _commands(t, cmds_s):
     
    out = []
    for s, e in fl.elements(t, cmds_s):
        m = fl.members(t, s)
        keys = [k for k, _, _ in m]
        if sorted(keys) != sorted(CMD_KEYS):
            raise fl.FeatureError('layout_changed')
        v = {k: _int(t, vs, ve) for k, vs, ve in m}
        out.append((v[K_ID], v[K_ACT], v[K_TRIG], (s, e), keys))
    return out


def _nodes(t, nodes_s):
     
    out = []
    for s, e in fl.elements(t, nodes_s):
        m = fl.members(t, s)
        if [k for k, _, _ in m] != [K_ID]:
            raise fl.FeatureError('layout_changed')
        out.append((_int(t, m[0][1], m[0][2]), (s, e)))
    return out


def _lists(t):
    cmds_s, nodes_s, _ = _spans(t)
    return cmds_s, nodes_s, _commands(t, cmds_s), _nodes(t, nodes_s)


def _flow_state(t, fix):
     
    _, _, cmds, nodes = _lists(t)
    fid = _s32(fix['flow'])
    c = [x for x in cmds if x[0] == fid]
    n = [x for x in nodes if x[0] == fid]
    if len(c) > 1 or len(n) > 1 or (c and n):
        return 'both', None
    if c:
        return 'command', {'activationCount': c[0][1], 'triggeredResults': c[0][2]}
    return ('node' if n else 'absent'), None


def _state(ch, records, flow):
     
    if flow == 'both':
        return 'unknown'
    if records is not None and MAKING_GAINZ in records:
        return 'done'
    if flow == 'command':
        return 'armed'
    if ch is None or records is None:
        return 'unknown'
    cur, done = ch
    if done >= 4 or (cur or 0) > 4:
        return 'unknown'                
    if (cur or 0) < 4 or HEAVY_LIFTING not in records:
        return 'not_reached'
    return 'stuck' if flow == 'node' else 'no_sign'


def read(b):
     
    s = fl.Save(b)
    try:
        t = s.text(SEC)
        _lists(t)
    except (fl.money.SaveError, ValueError, KeyError, IndexError):
        return {'feature': FEATURE, 'fixes': [], 'problem': 'layout_changed', 'risk': 'experimental'}
    ch = socialposts.chapter(s)
    records = socialposts._records(s)
    fixes = []
    for f in FIXES:
        flow, cmd = _flow_state(t, f)
        state = _state(ch, records, flow)
        fixes.append({'key': f['key'], 'name': f['name'], 'flowId': fl.hexid(f['flow']), 'flow': flow, 'command': cmd,
                      'state': state, 'canFix': state == 'stuck', 'status': f['status'], 'chapterWindow': f['chapter'],
                      'heavyLifting': None if records is None else f['after'] in records,
                      'photoShoot': None if records is None else PHOTO_SHOOT in records,
                      'makingGainz': None if records is None else f['until'] in records})
    return {'feature': FEATURE, 'fixes': fixes, 'risk': 'experimental', 'chapter': list(ch) if ch else None}


 
def _array_without(t, arr_s, span):
     
    els = fl.elements(t, arr_s)
    i = els.index(span)
    if len(els) == 1:
        return fl.splice(t, span[0], span[1], b'')
    if i < len(els) - 1:                                      
        return fl.splice(t, span[0], els[i + 1][0], b'')
    return fl.splice(t, els[i - 1][1], span[1], b'')         


def _array_insert(t, arr_s, at, rec):
     
    els = fl.elements(t, arr_s)
    if not els:
        return fl.splice(t, arr_s + 1, arr_s + 1, rec)
    if at < len(els):
        return fl.splice(t, els[at][0], els[at][0], rec + b',')
    return fl.splice(t, els[-1][1], els[-1][1], b',' + rec)


def _record(keys, fix):
    vals = {K_ID: _s32(fix['flow']), K_ACT: fix['activationCount'], K_TRIG: fix['triggeredResults']}
    return b'{' + b','.join(b'"%s":%d' % (k.encode(), vals[k]) for k in keys) + b'}'


def _sorted_unique(ids):
    return all(a < b for a, b in zip(ids, ids[1:]))


def apply(b, choice):
     
    choice = choice or {}
    if not isinstance(choice, dict):
        raise fl.FeatureError('bad_request')
    wanted = []
    for key, val in choice.items():
        if not val:
            continue
        if val is not True:
            raise fl.FeatureError('bad_request')
        if key not in BY_KEY:
            raise fl.FeatureError('unknown_fix')
        wanted.append(BY_KEY[key])
    if not wanted:
        return b, []
    s = fl.Save(b)
    before = s.text(SEC)
    ch = socialposts.chapter(s)
    records = socialposts._records(s)
    t = before
    log = []
    for fix in wanted:
        flow, _ = _flow_state(t, fix)
        state = _state(ch, records, flow)
        if state == 'armed':
            continue
        if state != 'stuck':
            raise fl.FeatureError('fix_not_applicable', detail=state)
        fid = _s32(fix['flow'])
        cmds_s, nodes_s, cmds, nodes = _lists(t)
        key_orders = {tuple(c[4]) for c in cmds} or {CMD_KEYS}    
        if len(key_orders) != 1:                                  
            raise fl.FeatureError('layout_changed')
        keys = list(key_orders.pop())
        if not _sorted_unique([c[0] for c in cmds]) or not _sorted_unique([n[0] for n in nodes]):
            raise fl.FeatureError('layout_changed')
        node_span = next(sp for i, sp in nodes if i == fid)
        if t[node_span[0]:node_span[1]] != b'{"%s":%d}' % (K_ID.encode(), fid):
            raise fl.FeatureError('layout_changed')
        at = sum(1 for c in cmds if c[0] < fid)
        old_cmds = [(c[0], c[1], c[2]) for c in cmds]
        old_nodes = [n[0] for n in nodes]
         
        if nodes_s < cmds_s:
            raise fl.FeatureError('layout_changed')
        t = _array_without(t, nodes_s, node_span)
        t = _array_insert(t, cmds_s, at, _record(keys, fix))
         
        new_cmds_s, new_nodes_s, new_cmds, new_nodes = _lists(t)
        want_cmds = old_cmds[:at] + [(fid, fix['activationCount'], fix['triggeredResults'])] + old_cmds[at:]
        if [(c[0], c[1], c[2]) for c in new_cmds] != want_cmds or [n[0] for n in new_nodes] != [n for n in old_nodes if n != fid]:
            raise fl.FeatureError('verify_failed')
        if any(tuple(c[4]) != tuple(keys) for c in new_cmds):
            raise fl.FeatureError('verify_failed')
        if not _sorted_unique([c[0] for c in new_cmds]) or not _sorted_unique([n[0] for n in new_nodes]):
            raise fl.FeatureError('verify_failed')
        if fid in {n[0] for n in new_nodes} or sum(1 for c in new_cmds if c[0] == fid) != 1:
            raise fl.FeatureError('verify_failed')
        log.append({'what': 'story_fix', 'fix': fix['key'], 'label': 'Story fix: ' + fix['name'], 'name': fix['name'],
                    'flowId': fl.hexid(fix['flow']), 'from': 'FlowNode', 'to': 'FlowCommand',
                    'activationCount': fix['activationCount'], 'triggeredResults': fix['triggeredResults']})
    if not log:
        return b, []
     
     
    c0, n0, _ = _spans(before)
    c1, n1, _ = _spans(t)
    if before[:c0] != t[:c1] or before[fl.value_end(before, c0):n0] != t[fl.value_end(t, c1):n1] \
            or before[fl.value_end(before, n0):] != t[fl.value_end(t, n1):]:
        raise fl.FeatureError('verify_failed')
    d0, d1 = json.loads(before), json.loads(t)
    f0 = d0[SCRIPT][fl.key(SEC)][INNER][K_FLOW]
    f1 = d1[SCRIPT][fl.key(SEC)][INNER][K_FLOW]
    for k in (K_CMDS, K_NODES):
        f0.pop(k), f1.pop(k)
    if d0 != d1:
        raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    out = s.build()
     
    s2 = fl.Save(out)
    if len(s2.secs) != len(s.secs) or [e[0] for e in s2.ents] != [e[0] for e in fl.Save(b).ents]:
        raise fl.FeatureError('verify_failed')
    orig = fl.Save(b)
    idx = orig.index(SEC)
    for i, (x, y) in enumerate(zip(orig.secs, s2.secs)):
        if i == idx:
            if y != t:
                raise fl.FeatureError('verify_failed')
        elif x != y:
            raise fl.FeatureError('verify_failed')
    return out, log
