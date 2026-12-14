# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import copy
import json

import checklist
import featurelib as fl
import sidemissionsdata as SMD
import socialposts
import tasks

FEATURE = 'sidemissions'
SEC_COMPLETION, SEC_DISCOVERY, SEC_AMBIENT = tasks.SEC_COMPLETION, tasks.SEC_DISCOVERY, tasks.SEC_AMBIENT
EDITED = (SEC_COMPLETION, SEC_DISCOVERY, SEC_AMBIENT, fl.STATS)
SCRIPT, INNER = tasks.SCRIPT, tasks.SCRIPT_INNER
K_RECORDS, K_ID, K_TYPE = tasks.K_RECORDS, tasks.K_ID, tasks.K_TYPE
K_FLAGSTATE, K_NAME, K_STATEFLAGS = tasks.K_FLAGSTATE, tasks.K_NAME, tasks.K_STATEFLAGS
K_AO, K_AO_ID, K_AO_FLAGS, K_AO_STATE = tasks.K_AO, tasks.K_AO_ID, tasks.K_AO_FLAGS, tasks.K_AO_STATE
K_ACTIVE = '$0x94a3467d'              
DONE_STATE, DONE_FLAGS, MAP_DONE = 3, 0x41, 0x80
OFFERED_STATES = (1, 2)
OPTIONAL_TYPES = (2, 3)
MAX_PICK = 400
STATUS = 'experimental'
TESTED = 'NexusRisen, PS5, Dec 2026: the save loads and plays. Not tested: rewards, re-offers, side-mission strands.'


def _id(v):
    return int(v['$data'], 16) & fl.M32 if isinstance(v, dict) else v & fl.M32


def _s32(x):
    return x - (1 << 32) if x & 0x80000000 else x


def _hexid(v):
    if isinstance(v, int) and not isinstance(v, bool):
        return v & fl.M32
    if isinstance(v, str):
        s = v.strip().lower()
        s = s[2:] if s.startswith('0x') else s
        if 1 <= len(s) <= 8 and all(c in '0123456789abcdef' for c in s):
            return int(s, 16)
    raise fl.FeatureError('bad_request', 'not a content id: %r' % (v,))


def _docs(s):
     
    recs = tasks.script_payload(s.text(SEC_COMPLETION), SEC_COMPLETION)[K_RECORDS]
    ao = tasks.script_payload(s.text(SEC_AMBIENT), SEC_AMBIENT)
    disc = fl.payload(s.text(SEC_DISCOVERY), SEC_DISCOVERY)
    return recs, ao, disc


def _state(h, info, recs, objectives, pins):
     
    if recs.get(h) in OPTIONAL_TYPES:
        return 'done', None
    if h in recs:
        return 'refused', 'story_record'
    ao = objectives.get(h)
    if ao is not None:
        if ao in OFFERED_STATES:
            return 'offered', None
        if ao == 0:
            return 'withdrawn', None           
        return 'refused', 'objective_state'    
    if info['objective']:
        return 'not_offered', None             
    flags = pins.get(h)
    if flags is not None and flags & MAP_DONE:
        return 'refused', 'map_state'          
    if flags is not None and info['map']:
        return 'offered', None                 
    return 'not_offered', None


def _chapter(s):
    ch = socialposts.chapter(s)
    return (ch[0] or ch[1]) if ch else None


def _scan(b):
    s = fl.Save(b)
    recs_l, ao, disc = _docs(s)
    recs = {_id(e[K_ID]): e[K_TYPE] for e in recs_l}
    objectives = {_id(e[K_AO_ID]): e[K_AO_STATE] for e in ao.get(K_AO, [])}
    pins = {_id(e[K_NAME]): e[K_STATEFLAGS] for e in disc.get(K_FLAGSTATE, [])}
    chapter = _chapter(s)
    states = {h: _state(h, info, recs, objectives, pins) for h, info in SMD.TASKS.items()}
    return s, recs, chapter, states


def read(b):
     
    s, recs, chapter, states = _scan(b)
    st = fl.Stats(s.text(fl.STATS))
    rows = []
    for h, info in SMD.TASKS.items():
        state, why = states[h]
        rows.append({'id': fl.hexid(h), 'title': info['title'], 'kind': 'objective' if info['objective'] else 'mission',
                     'chapter': info['chapter'], 'players': info['players'], 'state': state, 'why': why})
    count = {}
    for r in rows:
        count[r['state']] = count.get(r['state'], 0) + 1
    return {'feature': FEATURE, 'status': STATUS, 'tested': TESTED, 'chapter': chapter, 'tasks': rows, 'count': count,
            'records': sum(1 for t in recs.values() if t in OPTIONAL_TYPES),
            'counter': st.value(*tasks.COUNTER), 'of': len(SMD.TASKS)}


def _picked(choice, states):
     
    want = choice.get('tasks')
    if want == 'offered':
        return [h for h, (st, _) in states.items() if st == 'offered']
    if not isinstance(want, list) or not want or len(want) > MAX_PICK:
        raise fl.FeatureError('bad_request', 'tasks must be "offered" or a list of 1 to %d ids' % MAX_PICK)
    out = []
    for v in want:
        h = _hexid(v)
        if h in SMD.REFUSED:
            raise fl.FeatureError('task_refused', '%s: %s' % (fl.hexid(h), SMD.REFUSED[h]))
        if h not in SMD.TASKS:
            raise fl.FeatureError('task_unknown', fl.hexid(h))
        state = states[h][0]
        if state == 'done':
            continue
        if state != 'offered':
            raise fl.FeatureError('task_' + state, fl.hexid(h))
        if h not in out:
            out.append(h)
    return out


def _ao_entry(t, start, end, flags):
     
    raw = t[start:end]
    fs, fe = fl.member(raw, 0, K_AO_FLAGS)
    ss, se = fl.member(raw, 0, K_AO_STATE)
    parts = sorted(((fs, fe, b'%d' % flags), (ss, se, b'%d' % DONE_STATE)), reverse=True)
    for a, z, v in parts:
        raw = raw[:a] + v + raw[z:]
    return raw


def _write(s, picked):
     
    pick = set(picked)
    recs_l, ao, disc = _docs(s)
    exp_recs, exp_ao, exp_disc = copy.deepcopy(recs_l), copy.deepcopy(ao), copy.deepcopy(disc)

     
    t = s.text(SEC_COMPLETION)
    arr_s, arr_e = fl.walk(t, SCRIPT, fl.key(SEC_COMPLETION), INNER, K_RECORDS)
    items = [(_id(json.loads(t[a:z])[K_ID]), t[a:z]) for a, z in fl.elements(t, arr_s)]
    have = {h for h, _ in items}
    for h in picked:
        if h in have:
            raise fl.FeatureError('verify_failed', 'record %s already there' % fl.hexid(h))
        raw = b'{"%s":{"$data":"0x%08x"},"%s":%d}' % (K_ID.encode(), h, K_TYPE.encode(), SMD.TASKS[h]['type'])
        items.append((h, raw))
        exp_recs.append({K_ID: {'$data': '0x%08x' % h}, K_TYPE: SMD.TASKS[h]['type']})
    items.sort(key=lambda x: _s32(x[0]))
    exp_recs.sort(key=lambda e: _s32(_id(e[K_ID])))
    s.set_text(SEC_COMPLETION, fl.splice(t, arr_s, arr_e, b'[' + b','.join(raw for _, raw in items) + b']'))

     
    t = s.text(SEC_AMBIENT)
    arr_s, arr_e = fl.walk(t, SCRIPT, fl.key(SEC_AMBIENT), INNER, K_AO)
    out, changed = [], set()
    for a, z in fl.elements(t, arr_s):
        e = json.loads(t[a:z])
        h = _id(e[K_AO_ID])
        if h in pick:
            out.append(_ao_entry(t, a, z, e[K_AO_FLAGS] | DONE_FLAGS))
            changed.add(h)
        else:
            out.append(t[a:z])
    if changed:
        t = fl.splice(t, arr_s, arr_e, b'[' + b','.join(out) + b']')
        for e in exp_ao[K_AO]:
            if _id(e[K_AO_ID]) in changed:
                e[K_AO_STATE], e[K_AO_FLAGS] = DONE_STATE, e[K_AO_FLAGS] | DONE_FLAGS
    try:
        act_s, act_e = fl.walk(t, SCRIPT, fl.key(SEC_AMBIENT), INNER, K_ACTIVE)
    except (fl.FeatureError, KeyError, ValueError):
        act_s = None
    if act_s is not None:
        keep = [t[a:z] for a, z in fl.elements(t, act_s) if _id(json.loads(t[a:z])[K_AO_ID]) not in pick]
        if len(keep) != len(list(fl.elements(t, act_s))):
            t = fl.splice(t, act_s, act_e, b'[' + b','.join(keep) + b']')
            exp_ao[K_ACTIVE] = [e for e in exp_ao[K_ACTIVE] if _id(e[K_AO_ID]) not in pick]
    s.set_text(SEC_AMBIENT, t)

     
    t = s.text(SEC_DISCOVERY)
    arr_s, arr_e = fl.walk(t, fl.CODE, fl.key(SEC_DISCOVERY), K_FLAGSTATE)
    out, seen = [], set()
    for a, z in fl.elements(t, arr_s):
        raw = t[a:z]
        e = json.loads(raw)
        h = _id(e[K_NAME])
        seen.add(h)
        if h in pick and not e[K_STATEFLAGS] & MAP_DONE:
            vs, ve = fl.member(raw, 0, K_STATEFLAGS)
            raw = raw[:vs] + b'%d' % (e[K_STATEFLAGS] | MAP_DONE) + raw[ve:]
        out.append(raw)
    for e in exp_disc[K_FLAGSTATE]:
        if _id(e[K_NAME]) in pick:
            e[K_STATEFLAGS] |= MAP_DONE
    for h in picked:
        if h not in seen and SMD.TASKS[h]['map']:
            out.append(b'{"%s":{"$data":"0x%08x"},"%s":%d}' % (K_NAME.encode(), h, K_STATEFLAGS.encode(), MAP_DONE))
            exp_disc[K_FLAGSTATE].append({K_NAME: {'$data': '0x%08x' % h}, K_STATEFLAGS: MAP_DONE})
    s.set_text(SEC_DISCOVERY, fl.splice(t, arr_s, arr_e, b'[' + b','.join(out) + b']'))
    return exp_recs, exp_ao, exp_disc


def _norm(v):
     
    if isinstance(v, dict):
        if set(v) == {'$data'} and isinstance(v['$data'], str):
            return {'$data': v['$data'].lower()}
        return {k: _norm(x) for k, x in v.items()}
    if isinstance(v, list):
        return [_norm(x) for x in v]
    return v


def _stat_rows(txt):
    st = fl.Stats(txt)
    out = {}
    for k, (g, r) in st.where.items():
        out[k] = st.groups[g]['value'][r]
    return out


def verify(orig, out, expect, stat_changes):
     
    s0, s1 = fl.Save(orig), fl.Save(out)
    if len(s0.secs) != len(s1.secs):
        raise fl.FeatureError('verify_failed', 'section count')
    edited = {s0.index(x) for x in EDITED}
    for i, (a, z) in enumerate(zip(s0.secs, s1.secs)):
        if i not in edited and a != z:
            raise fl.FeatureError('verify_failed', 'section %d changed' % i)
    recs, ao, disc = _docs(s1)
    for name, got, want in (('records', recs, expect[0]), ('objectives', ao, expect[1]), ('map', disc, expect[2])):
        if _norm(got) != _norm(want):
            raise fl.FeatureError('verify_failed', name)
    ids = [_id(e[K_ID]) for e in recs]
    if ids != sorted(ids, key=_s32) or len(ids) != len(set(ids)):
        raise fl.FeatureError('verify_failed', 'record order')
    before, after = _stat_rows(s0.text(fl.STATS)), _stat_rows(s1.text(fl.STATS))
    if set(before) != set(after):
        raise fl.FeatureError('verify_failed', 'stats rows')
    for k, v in after.items():
        want = stat_changes.get(k, before[k])
        if isinstance(want, float) or isinstance(v, float):
            if fl.f32(float(v)) != fl.f32(float(want)):
                raise fl.FeatureError('verify_failed', 'stat %r' % (k,))
        elif v != want:
            raise fl.FeatureError('verify_failed', 'stat %r' % (k,))


def apply(b, choice=None):
     
    if not isinstance(choice, dict):
        raise fl.FeatureError('bad_request')
    if choice.get('experimental') is not True:
        raise fl.FeatureError('experimental_off', 'recording optional tasks is experimental')
    s, recs, _, states = _scan(b)
    picked = _picked(choice, states)
    if not picked:
        return b, []                             
    expect = _write(s, picked)

    st = fl.Stats(s.text(fl.STATS))
    medals = 0
    for h in picked:
        if st.value('highestmedal', 0, h) == 0:
            st.set('highestmedal', 0, 1, 'Optional task %s passed' % fl.hexid(h), h)
            medals += 1
    before = sum(1 for t in recs.values() if t in OPTIONAL_TYPES)
    count = before + len(picked)
    cur = st.value(*tasks.COUNTER)
    if cur is not None and count > cur:
        st.set(tasks.COUNTER[0], tasks.COUNTER[1], count, 'Optional tasks completed')
    new_cnt = max(cur or 0, count)
    if st.value(*tasks.PCT) is not None:
        st.set(tasks.PCT[0], tasks.PCT[1], tasks.percent_for(new_cnt), 'Optional tasks, part of 100% completion')
    checklist.refresh_overall(st)
    A, Q, O = st.tables['base'], st.tables['qual'], st.tables['owner']
    stat_changes = {(A[c['base']], Q[c['qual']], O[c['owner']]): c['newValue'] for c in st.changes.values()}
    txt, slog = st.apply()
    if slog:
        s.set_text(fl.STATS, txt)
    out = s.build()
    verify(b, out, expect, stat_changes)
    log = [{'what': 'optional_tasks', 'label': 'Optional tasks recorded as done', 'from': before, 'to': count,
            'ids': [fl.hexid(h) for h in picked], 'medals': medals, 'confidence': STATUS}] + slog
    return out, log
