# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import featurelib as fl

FEATURE = 'missedEvents'
SEC = 0x557e6aef                                   
SCRIPT = '$0x24d043f2'                             
INNER = '$0x45a134ec'
K_POSTS = '$0x480afae2'                            
K_POSTID = '$0x08a36043'                           
K_PFLAGS = '$0x56350faf'                           

 
 
MODES = {'read': 1, 'delivered': 131075}
DEFAULT_MODE = 'read'

 
 
EVENTS = [
    {'key': 'collab1010', 'post': 0x5f5eeb7e, 'slot': 89, 'account': 0xed8520c2,
     'name': '1010 x Grotti Collab', 'chapter': 3, 'status': 'tested', 'donePost': 0x7ee3eb93},
]
BY_KEY = {e['key']: e for e in EVENTS}
SEEN = 0x10001                                     

 
 
 
 
 
 
 
NP_BOOLS = {0x170620f5: True, 0x2831d744: False, 0x2cd19999: True, 0xaa20df6a: True}    
NOPAWS_REOFFER = True                             
NP_MET = 0x222ce3c0                                
 
 
NP_TAG = 0x289f15b1                                
NP_RESCUED_TAG = 0x0308b043                        
NP_FLOW_DONE = [0x7393ef18, 0xed699cde]            
NP_FLOW_WAIT = 0xa3cc9723                          
NP_FLOW_WAIT_ROW = b'{"$0xe30a73b2":%d,"$0xfd24cf9c":1,"$0x7c27f103":0}' % (NP_FLOW_WAIT - (1 << 32))    
MISSABLES = [
    {'key': 'noPawsClause', 'name': 'No Paws Clause', 'chapter': 3, 'kind': 'encounter', 'label': 0x4e808b50,
     'missed': [('bools', NP_BOOLS), ('article', 0xed837404)],
     'done': [('int', NP_MET), ('post', 0x43eb0f17),                                     
              ('tags', (NP_TAG, NP_RESCUED_TAG))], 'doneGrade': 'confirmed',              
     'reoffer': 'experimental'},
    {'key': 'badDriver', 'name': 'Bad Driver!', 'chapter': 4, 'kind': 'task',
     'done': [('record', 0x0aabbf63)], 'closed': 4, 'doneGrade': 'confirmed'},
]
MISSABLE_KEYS = {m['key'] for m in MISSABLES}
REOFFER_MISSABLES = {m['key'] for m in MISSABLES if m.get('reoffer')}

 
SEC_TAGS = 0x8496351d                              
CODE = '$0x7a47cb05'
K_ACTIVE_TAGS, K_TAG_ID = '$0x87fcfc4b', '$0x964561c1'
SEC_NEWS = 0x94038a79                              
K_ARTICLES, K_ARTICLE_ID = '$0xfd98f03c', '$0x4e58752b'
SEC_COMPLETION = 0x5299e475                        
K_RECORDS, K_RECORD_ID = '$0x7ed0c5af', '$0xea0ddfb4'
 
CHAPTER_TAGS = {0x01612dbb: 1, 0x63f7f2eb: 2, 0x35c1167e: 3, 0x47b03a5c: 4, 0x98175b29: 5}
CHAPTER_DONE_TAGS = {0xb09393b7: 1, 0xb3156907: 2, 0xcc9b51b9: 3, 0x009dfbed: 4}
SEC_SCP = 0xc5c89169                               
K_GP_INTS, K_GP_BOOLS = '$0x0924889d', '$0x7e28a2a9'    
K_GP_ID, K_GP_VAL = '$0x6098a50e', '$0xf4e53011'        
SEC_FLOW = 0xd9851844                              
K_FLOW = '$0xb1c573d9'
K_FLOW_ACTIVE, K_FLOW_DONE = '$0xaabfe8db', '$0xe528edb8'    
K_FLOW_ID = '$0xe30a73b2'                          


 
def _posts(t):
     
    inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC), INNER)
    posts_s, _ = fl.member(t, inner_s, K_POSTS)
    return posts_s, fl.elements(t, posts_s)


def _fields(t, span):
     
    return {k: (vs, ve) for k, vs, ve in fl.members(t, span[0])}


def _post_id(t, span):
     
    vs, ve = _fields(t, span)[K_POSTID]
    ds, de = {k: (a, z) for k, a, z in fl.members(t, vs)}['$data']
    return int(t[ds + 1:de - 1], 16) & fl.M32           


def _flags_span(t, span):
    return _fields(t, span)[K_PFLAGS]


def _find(t, els, post):
     
    needle = b'"$data":"0x%08x"' % post
    for i, span in enumerate(els):
        if t.find(needle, span[0], span[1]) != -1:
            return i
    return None


def _state(t, els, ev):
     
    idx = ev['slot']
    if not (0 <= idx < len(els)) or _post_id(t, els[idx]) != ev['post']:
        idx = _find(t, els, ev['post'])
        if idx is None:
            return None, None, None
    fs, fe = _flags_span(t, els[idx])
    return idx, (fs, fe), int(t[fs:fe])


def _id(v):
     
    if isinstance(v, dict):
        v = v.get('$data')
        try:
            return int(v, 16) & fl.M32
        except (TypeError, ValueError):
            return None
    return v & fl.M32 if isinstance(v, int) and not isinstance(v, bool) else None


def _section_doc(save, sec, wrapper):
     
    import json
    try:
        d = json.loads(save.text(sec))
        if wrapper == 'code':
            return d[CODE][fl.key(sec)]
        return d[SCRIPT][fl.key(sec)][INNER]
    except (fl.money.SaveError, ValueError, KeyError, TypeError, IndexError, AttributeError):
        return None        


def chapter(save):
     
    d = _section_doc(save, SEC_TAGS, 'code')
    if not isinstance(d, dict) or not isinstance(d.get(K_ACTIVE_TAGS), list):
        return None
    tags = {_id(e.get(K_TAG_ID)) for e in d[K_ACTIVE_TAGS] if isinstance(e, dict)}
    cur = [n for h, n in CHAPTER_TAGS.items() if h in tags]
    done = [n for h, n in CHAPTER_DONE_TAGS.items() if h in tags]
    if not cur and not done:
        return None
    return (max(cur) if cur else None, max(done) if done else 0)


def _articles(save):
    d = _section_doc(save, SEC_NEWS, 'script')
    if not isinstance(d, dict) or not isinstance(d.get(K_ARTICLES), list):
        return None
    return {_id(e.get(K_ARTICLE_ID)) for e in d[K_ARTICLES] if isinstance(e, dict)}


def _records(save):
    d = _section_doc(save, SEC_COMPLETION, 'script')
    if not isinstance(d, dict) or not isinstance(d.get(K_RECORDS), list):
        return None
    return {_id(e.get(K_RECORD_ID)) for e in d[K_RECORDS] if isinstance(e, dict)}


def _reached(ch, n):
     
    if ch is None:
        return None
    cur, done = ch
    return done >= n or (cur or 0) >= n


def _post_state(ch, present, flags, done=False):
     
    if not present:
        return 'not_reached'
    if done:
        return 'done'
    if flags & SEEN:
        return 'opened'
    return 'missed' if ch is not None and ch[1] >= 3 else 'unopened'


def _globals(save):
     
    d = _section_doc(save, SEC_SCP, 'script')
    if not isinstance(d, dict):
        return None
    out = []
    for k in (K_GP_BOOLS, K_GP_INTS):
        lst = d.get(k)
        if not isinstance(lst, list):
            return None
        got = {}
        for e in lst:
            h = _id(e.get(K_GP_ID)) if isinstance(e, dict) else None
            if h is None or K_GP_VAL not in e:
                return None
            got.setdefault(h, []).append(e[K_GP_VAL])
        out.append(got)
    return tuple(out)


def _bools_match(bools, want):
     
    return all(bools.get(k) == [v] for k, v in want.items())


def _missable_state(m, ch, articles, post_ids, records, gp=None, tags=None):
     
    bools, ints = gp if gp else (None, None)
    stores = {'article': articles, 'post': post_ids, 'record': records, 'int': ints, 'tags': tags}
    for kind, x in m.get('missed', ()):
        if kind == 'bools':
            if bools is not None and _bools_match(bools, x):
                return 'missed', ('bools', '/'.join(fl.hexid(k) for k in x))
        elif stores[kind] is not None and x in stores[kind]:
            return 'missed', (kind, fl.hexid(x))
    done = 'done' if m.get('doneGrade') == 'confirmed' else 'done_likely'
    for kind, x in m.get('done', ()):
        if kind == 'tags':                             
            if tags is not None and all(h in tags for h in x):
                return done, ('tags', '/'.join(fl.hexid(h) for h in x))
        elif stores[kind] is not None and x in stores[kind]:
            return done, (kind, fl.hexid(x))
    reached = _reached(ch, m['chapter'])
    if 'closed' in m and ch is not None and ch[1] >= m['closed']:
        need = [k for k, _ in m['done']]
        if all(stores[k] is not None for k in need):
            return 'missed', ('chapter', '%d' % m['closed'])
        return 'unknown', None
    if reached is None:
        return 'unknown', None
    if not reached:
        return 'not_reached', None
    return ('unknown' if 'closed' in m else 'open'), None


 
NP_EMPTY = {'ints': [], 'bools': [], 'tags': [], 'flowDone': [], 'flowWait': False}


def _signed(h):
     
    return h - (1 << 32) if h & 0x80000000 else h


def _flow(save):
     
    d = _section_doc(save, SEC_FLOW, 'script')
    try:
        f = d[K_FLOW]
        act, done = f[K_FLOW_ACTIVE], f[K_FLOW_DONE]
        rows = {}
        for e in act:
            rows.setdefault(e[K_FLOW_ID] & fl.M32, []).append(e)
        return [e[K_FLOW_ID] & fl.M32 for e in act], [e[K_FLOW_ID] & fl.M32 for e in done], rows
    except (KeyError, TypeError, AttributeError):
        return None


def _tag_ids(save):
     
    d = _section_doc(save, SEC_TAGS, 'code')
    if not isinstance(d, dict) or not isinstance(d.get(K_ACTIVE_TAGS), list):
        return None
    return [_id(e.get(K_TAG_ID)) if isinstance(e, dict) else None for e in d[K_ACTIVE_TAGS]]


def _nopaws_plan(s):
     
    gp = _globals(s)
    if gp is None:
        raise fl.FeatureError('event_layout')
    bools, ints = gp
    have = [k for k in NP_BOOLS if k in bools]
    if have and not _bools_match(bools, NP_BOOLS):
        raise fl.FeatureError('event_layout')                 
    met = ints.get(NP_MET)
    if met is not None and (len(met) != 1 or not isinstance(met[0], int) or isinstance(met[0], bool)):
        raise fl.FeatureError('event_layout')
    tags, flow = _tag_ids(s), _flow(s)
    if tags is None or None in tags or flow is None or tags.count(NP_TAG) > 1:
        raise fl.FeatureError('event_layout')
    act, done, rows = flow
    if any(done.count(h) > 1 for h in NP_FLOW_DONE) or len(rows.get(NP_FLOW_WAIT, ())) > 1:
        raise fl.FeatureError('event_layout')
    wait = rows.get(NP_FLOW_WAIT)
    if wait and wait[0] != {K_FLOW_ID: _signed(NP_FLOW_WAIT), '$0xfd24cf9c': 1, '$0x7c27f103': 0}:
        raise fl.FeatureError('event_layout')                 
    return {'ints': [NP_MET] if met is not None else [], 'bools': have, 'tags': [NP_TAG] if NP_TAG in tags else [],
            'flowDone': [h for h in NP_FLOW_DONE if h in done], 'flowWait': not wait}


def _plan_keys(plan):
     
    return ([fl.hexid(k) for k in plan['ints'] + plan['bools'] + plan['tags'] + plan['flowDone']],
            [fl.hexid(NP_FLOW_WAIT)] if plan['flowWait'] else [])


def _nopaws_info(s, state):
     
    if state != 'missed':
        return {'canReoffer': False, 'alreadyOn': False, 'reason': 'not_missed', 'remove': [], 'restore': []}
    try:
        keys, back = _plan_keys(_nopaws_plan(s))
    except fl.FeatureError:
        return {'canReoffer': False, 'alreadyOn': False, 'reason': 'layout', 'remove': [], 'restore': []}
    todo = bool(keys or back)
    if not NOPAWS_REOFFER:
        return {'canReoffer': False, 'alreadyOn': not todo, 'reason': 'not_working', 'remove': keys, 'restore': back}
    return {'canReoffer': todo, 'alreadyOn': not todo, 'reason': None if todo else 'nothing_to_remove',
            'remove': keys, 'restore': back}


def read(b):
     
    s = fl.Save(b)
    t = s.text(SEC)
    try:
        _, els = _posts(t)
    except (fl.FeatureError, ValueError, KeyError, IndexError):
        return {'feature': FEATURE, 'events': [], 'problem': 'layout_changed', 'risk': 'tested'}
    ch = chapter(s)
    try:
        post_ids = {_post_id(t, span) for span in els}
    except (fl.FeatureError, ValueError, KeyError, IndexError):
        post_ids = None
    events = []
    for ev in EVENTS:
        idx, _, flags = _state(t, els, ev)
        present = idx is not None
        state = _post_state(ch, present, flags or 0, done=bool(post_ids and ev.get('donePost') in post_ids))
        events.append({'key': ev['key'], 'name': ev['name'], 'kind': 'post', 'post': fl.hexid(ev['post']),
                       'account': fl.hexid(ev['account']), 'slot': idx if present else ev['slot'], 'present': present,
                       'flags': flags if present else None, 'alreadyOn': bool(present and flags in MODES.values()),
                       'state': state, 'canReoffer': state in ('missed', 'unopened'), 'status': ev['status'],
                       'chapterWindow': ev['chapter']})
    articles, records, gp, tags = _articles(s), _records(s), _globals(s), _tag_ids(s)
    for m in MISSABLES:
        state, evidence = _missable_state(m, ch, articles, post_ids, records, gp, tags)
        ev = {'key': m['key'], 'name': m['name'], 'kind': m['kind'], 'state': state,
              'evidence': list(evidence) if evidence else None, 'canReoffer': False, 'status': None,
              'reason': 'edit_unknown', 'chapterWindow': m['chapter']}
        if m.get('label') is not None:
            ev['label'] = fl.hexid(m['label'])                 
        if m.get('reoffer'):
            ev.update(_nopaws_info(s, state), status=m['reoffer'])
        events.append(ev)
    return {'feature': FEATURE, 'events': events, 'values': dict(MODES), 'default': DEFAULT_MODE, 'risk': 'tested',
            'chapter': list(ch) if ch else None}


 
def _pairs(t):
     
    _, els = _posts(t)
    return [(_post_id(t, s), int(t[slice(*_flags_span(t, s))])) for s in els]


def apply(b, choice):
     
    choice = choice or {}
    if not isinstance(choice, dict):
        raise fl.FeatureError('bad_request')
    wanted, nopaws = {}, False
    for key, val in choice.items():
        if not val:
            continue
        if key in REOFFER_MISSABLES:
            if val is not True and val != 'remove':
                raise fl.FeatureError('bad_request')
            nopaws = True
            continue
        if key in MISSABLE_KEYS:
            raise fl.FeatureError('not_reofferable')       
        if key not in BY_KEY:
            raise fl.FeatureError('unknown_event')
        mode = DEFAULT_MODE if val is True else val
        if mode not in MODES:
            raise fl.FeatureError('bad_request')
        wanted[key] = mode
    log = []
    if wanted:
        b, log = _apply_posts(b, wanted)
    if nopaws:
        b, more = _apply_nopaws(b)
        log += more
    return b, log


def _apply_posts(b, wanted):
     
    s = fl.Save(b)
    t = s.text(SEC)
    posts_s, els = _posts(t)
    plans = []                                                
    for key, mode in wanted.items():
        ev = BY_KEY[key]
        idx, span, old = _state(t, els, ev)
        if idx is None:
            raise fl.FeatureError('post_missing')             
        new = old | MODES[mode]                               
        if old != new:
            plans.append((ev, idx, span, old, new))
    if not plans:
        return b, []
    before = t
    posts_end = fl.value_end(before, posts_s)
     
    for ev, idx, (fs, fe), old, new in sorted(plans, key=lambda p: -p[2][0]):
        if int(t[fs:fe]) != old:
            raise fl.FeatureError('verify_failed')
        t = fl.splice(t, fs, fe, b'%d' % new)
     
     
    new_posts_s, new_els = _posts(t)
    if new_posts_s != posts_s or len(new_els) != len(els):
        raise fl.FeatureError('verify_failed')
    if before[:posts_s] != t[:posts_s] or before[posts_end:] != t[fl.value_end(t, posts_s):]:
        raise fl.FeatureError('verify_failed')
    want = {idx: new for _, idx, _, _, new in plans}
    before_pairs, after_pairs = _pairs(before), _pairs(t)
    for i, (bp, ap) in enumerate(zip(before_pairs, after_pairs)):
        if ap != ((bp[0], want[i]) if i in want else bp):
            raise fl.FeatureError('verify_failed')
    s.set_text(SEC, t)
    log = [{'what': 'missed_event', 'event': ev['key'], 'label': 'Re-offer: ' + ev['name'], 'name': ev['name'],
            'mode': mode, 'slot': idx, 'post': fl.hexid(ev['post']), 'from': old, 'to': new}
           for (ev, idx, _, old, new), mode in zip(plans, (wanted[p[0]['key']] for p in plans))]
    return s.build(), log


def _nopaws_state(s):
     
    m = next(x for x in MISSABLES if x['key'] == 'noPawsClause')
    try:
        t = s.text(SEC)
        post_ids = {_post_id(t, span) for span in _posts(t)[1]}
    except (fl.FeatureError, fl.money.SaveError, ValueError, KeyError, IndexError):
        post_ids = None
    return _missable_state(m, chapter(s), _articles(s), post_ids, _records(s), _globals(s), _tag_ids(s))


def _compact(t, span, els):
     
    return t[span[0]:span[1]] == b'[' + b','.join(t[x:y] for x, y in els) + b']'


def _rewrite(before, edits):
     
    t = before
    for (ls, le), chunks in sorted(edits, key=lambda e: -e[0][0]):    
        t = fl.splice(t, ls, le, b'[' + b','.join(chunks) + b']')
    pos_b = pos_a = 0
    for (ls, le), chunks in sorted(edits, key=lambda e: e[0][0]):
        n = len(b'[' + b','.join(chunks) + b']')
        if before[pos_b:ls] != t[pos_a:pos_a + ls - pos_b]:
            raise fl.FeatureError('verify_failed')
        pos_a += ls - pos_b + n
        pos_b = le
    if before[pos_b:] != t[pos_a:]:
        raise fl.FeatureError('verify_failed')
    return t


def _gp_lists(t):
     
    try:
        inner_s, _ = fl.walk(t, SCRIPT, fl.key(SEC_SCP), INNER)
        out = {}
        for k in (K_GP_INTS, K_GP_BOOLS):
            ls, le = fl.member(t, inner_s, k)
            els = fl.elements(t, ls)
            if not _compact(t, (ls, le), els):
                raise fl.FeatureError('event_layout')
            ids = []
            for x, _ in els:
                vs, ve = fl.member(t, x, K_GP_ID)
                ds, de = fl.member(t, vs, '$data')
                ids.append(int(t[ds + 1:de - 1], 16) & fl.M32)
            out[k] = ((ls, le), els, ids)
        return out
    except (fl.FeatureError, ValueError, IndexError):
        raise fl.FeatureError('event_layout')


def _np_scp(before, plan):
     
    import json
    lists = _gp_lists(before)
    remove = {K_GP_INTS: set(plan['ints']), K_GP_BOOLS: set(plan['bools'])}
    edits = []
    for k, ((ls, le), els, ids) in lists.items():
        hit = [i for i, h in enumerate(ids) if h in remove[k]]
        if len(hit) != len(remove[k]):
            raise fl.FeatureError('event_layout')              
        keep = [before[x:y] for i, (x, y) in enumerate(els) if i not in hit]
        if not keep:
            raise fl.FeatureError('event_layout')              
        edits.append(((ls, le), keep))
    t = _rewrite(before, edits)
    exp = json.loads(before)
    inner = exp[SCRIPT][fl.key(SEC_SCP)][INNER]
    for k in (K_GP_INTS, K_GP_BOOLS):
        inner[k] = [e for e in inner[k] if _id(e[K_GP_ID]) not in remove[k]]
    if json.loads(t) != exp:
        raise fl.FeatureError('verify_failed')
    return t


def _np_tags(before):
     
    import json
    try:
        ls, le = fl.walk(before, CODE, fl.key(SEC_TAGS), K_ACTIVE_TAGS)
        els = fl.elements(before, ls)
        ids = [_id(json.loads(before[x:y]).get(K_TAG_ID)) for x, y in els]
    except (fl.FeatureError, ValueError, IndexError, AttributeError):
        raise fl.FeatureError('event_layout')
    hit = [i for i, h in enumerate(ids) if h == NP_TAG]
    if not _compact(before, (ls, le), els) or len(hit) != 1 or len(els) < 2:
        raise fl.FeatureError('event_layout')
    t = _rewrite(before, [((ls, le), [before[x:y] for i, (x, y) in enumerate(els) if i != hit[0]])])
    exp = json.loads(before)
    lst = exp[CODE][fl.key(SEC_TAGS)][K_ACTIVE_TAGS]
    exp[CODE][fl.key(SEC_TAGS)][K_ACTIVE_TAGS] = [e for e in lst if _id(e[K_TAG_ID]) != NP_TAG]
    if json.loads(t) != exp:
        raise fl.FeatureError('verify_failed')
    return t


def _np_flow(before, plan):
     
    import json
    try:
        obj, _ = fl.walk(before, SCRIPT, fl.key(SEC_FLOW), INNER, K_FLOW)
        lists = {}
        for k in (K_FLOW_ACTIVE, K_FLOW_DONE):
            span = fl.member(before, obj, k)
            els = fl.elements(before, span[0])
            ids = [json.loads(before[x:y])[K_FLOW_ID] for x, y in els]
            if not _compact(before, span, els) or any(not isinstance(i, int) or isinstance(i, bool) for i in ids) \
                    or ids != sorted(set(ids)):
                raise fl.FeatureError('event_layout')
            lists[k] = (span, els, ids)
    except (fl.FeatureError, ValueError, IndexError, KeyError, TypeError):
        raise fl.FeatureError('event_layout')
    edits = []
    rm = {_signed(h) for h in plan['flowDone']}
    if rm:
        span, els, ids = lists[K_FLOW_DONE]
        keep = [before[x:y] for (x, y), i in zip(els, ids) if i not in rm]
        if len(keep) != len(els) - len(rm) or not keep:
            raise fl.FeatureError('event_layout')
        edits.append((span, keep))
    wait = _signed(NP_FLOW_WAIT)
    if plan['flowWait']:
        span, els, ids = lists[K_FLOW_ACTIVE]
        if wait in ids:
            raise fl.FeatureError('event_layout')
        at = sum(1 for i in ids if i < wait)
        chunks = [before[x:y] for x, y in els]
        edits.append((span, chunks[:at] + [NP_FLOW_WAIT_ROW] + chunks[at:]))
    t = _rewrite(before, edits)
    exp = json.loads(before)
    f = exp[SCRIPT][fl.key(SEC_FLOW)][INNER][K_FLOW]
    f[K_FLOW_DONE] = [e for e in f[K_FLOW_DONE] if e[K_FLOW_ID] not in rm]
    if plan['flowWait']:
        act = f[K_FLOW_ACTIVE]
        at = sum(1 for e in act if e[K_FLOW_ID] < wait)
        f[K_FLOW_ACTIVE] = act[:at] + [{K_FLOW_ID: wait, '$0xfd24cf9c': 1, '$0x7c27f103': 0}] + act[at:]
    if json.loads(t) != exp:
        raise fl.FeatureError('verify_failed')
    return t


def _apply_nopaws(b):
     
    s = fl.Save(b)
    state, _ = _nopaws_state(s)
    if state != 'missed' or not NOPAWS_REOFFER:
        raise fl.FeatureError('event_not_missed')
    plan = _nopaws_plan(s)
    if plan == NP_EMPTY:
        return b, []
    new = {}
    if plan['ints'] or plan['bools']:
        new[SEC_SCP] = _np_scp(s.text(SEC_SCP), plan)
    if plan['tags']:
        new[SEC_TAGS] = _np_tags(s.text(SEC_TAGS))
    if plan['flowDone'] or plan['flowWait']:
        new[SEC_FLOW] = _np_flow(s.text(SEC_FLOW), plan)
    for sec, t in new.items():
        s.set_text(sec, t)
    out = s.build()
    s2, s0 = fl.Save(out), fl.Save(b)
    if [e[0] for e in s2.ents] != [e[0] for e in s0.ents] or \
            any(x != (new[e[0]] if e[0] in new else y) for e, x, y in zip(s2.ents, s2.secs, s0.secs)):
        raise fl.FeatureError('verify_failed')                 
    try:
        if _nopaws_plan(s2) != NP_EMPTY:
            raise fl.FeatureError('verify_failed')             
    except fl.FeatureError:
        raise fl.FeatureError('verify_failed')
    keys, back = _plan_keys(plan)
    return out, [{'what': 'missed_event', 'event': 'noPawsClause', 'label': 'Re-offer: No Paws Clause',
                  'name': 'No Paws Clause', 'mode': 'remove', 'sections': [fl.hexid(x) for x in new],
                  'removed': keys, 'restored': back, 'experimental': True}]
