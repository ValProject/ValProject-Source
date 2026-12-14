# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import json

import activities2 as A
import challenges
import featurelib as fl
import guns
import money

FEATURE = 'rangeRewards'
OWNED = 15                       
FLAGS = 14                       
BLOCK0_MAX, BLOCK1_MIN = 0x88cf, 0x88fb       
K_IDS, K_STATES, K_BLOCK = challenges.K_UNLOCK_IDS, challenges.K_UNLOCK_STATES, '$0x56585b94'
PICK = {'experimental': True, 'give': 'all'}

 
 
REWARDS = (
    (0x0bf0ba90, 'Pocketblast DSG', 'gun', (0x21c5830f, 0x3b209582, 0x6c7d23b8)),        
    (0xea4df887, 'Nightmare KZ-59', 'gun', (0x0d05319f, 0x5dd5e66d, 0x619a96e0)),        
    (0xd5b837eb, 'Stainless Steel', 'finish', (0x1b24390f, 0x40a4e837, 0x49bec8f8, 0xbf23b9b4)),
    (0xba8df3b2, 'Gold Plating', 'finish', (0x10ada8f2, 0x7cb117e3, 0xafbd4838, 0xc2198643)),
    (0x148edd82, 'Bronze Plating', 'finish', (0x1396d48f, 0x98bae716, 0xb776ec38, 0xe6d657ac)),
    (0x1f8c7cee, 'Triggered', 'wrap', (0x51b9222f,)),
    (0xc6a9fc86, 'Urban Zebra', 'wrap', (0x9d42c684,)),
    (0x15f7e9f1, 'Blood Marks', 'wrap', (0xa05055a1,)),
    (0xb0668c5b, 'Underground Camo', 'wrap', (0xa3e0dec4,)),
    (0x43e73c7a, 'Blood Moon', 'wrap', (0xb4e1bd58,)),
    (0xc6746711, 'Griffin Range Adept', 'tattoo', (0x0b405a7c, 0x1d4dfe97)),
    (0xb84b4abf, None, 'tattoo', (0x0274b368, 0xf80a9e94)),                                
)
AWARDS = {a: ('%s (%s)' % (name, kind) if name else 'unnamed ' + kind, ids) for a, name, kind, ids in REWARDS}


def _gold(s):
     
    st = fl.Stats(s.text(fl.STATS))
    return sum(1 for _, r, t in A._courses() if (st.value('highestmedal', t, r) or 0) >= A.GOLD)


def _given(invs):
     
    out = {}
    for who, _, nth in guns.CHARACTERS:
        aw = guns._award_ids(invs[nth], missing_ok=True)
        if aw is None:
            raise fl.FeatureError('range_rewards_layout')
        for a in aw[0]:
            if a in AWARDS:
                out.setdefault(a, who)
    return out


def _blocks(s):
     
    import weaponunlocks
    weaponunlocks._lists(s)                                    
    out = {}
    for n, (e, t) in enumerate(zip(s.ents, s.secs)):
        if K_IDS.encode() not in t:
            continue
        pl = json.loads(t)[fl.CODE][fl.key(e[0])]
        blk = pl.get(K_BLOCK)
        if not isinstance(blk, int) or isinstance(blk, bool) or blk in out:
            raise fl.FeatureError('range_rewards_layout')
        out[blk] = (n, [x & fl.M32 for x in pl[K_IDS].get('$data', [])], list(pl[K_STATES].get('$data', [])))
    if 0 not in out or 1 not in out or not out[0][1] or not out[1][1]:
        raise fl.FeatureError('range_rewards_layout')
    return out


def block_of(u):
     
    lo = u & 0xffff
    return 0 if lo <= BLOCK0_MAX else 1 if lo >= BLOCK1_MIN else None


def _plan(s):
     
    _, invs = guns._inventories(s.text(money.SEC_INV))
    given = _given(invs)
    todo = [a for a, _, _, _ in REWARDS if a not in given]
    blocks = _blocks(s)
    where = {u: (blk, i) for blk, (_, ids, _) in blocks.items() for i, u in enumerate(ids)}
    new = {blk: (n, list(ids), list(st)) for blk, (n, ids, st) in blocks.items()}
    raised, added = [], []
    for a in todo:
        for u in AWARDS[a][1]:
            if u in where:
                blk, i = where[u]
                old = new[blk][2][i]
                if old & FLAGS != FLAGS:
                    new[blk][2][i] = old | OWNED
                    raised.append((u, old, old | OWNED))
            elif u not in (x for x, _, _ in added):
                blk = block_of(u)
                if blk is None:
                    raise fl.FeatureError('range_rewards_layout')
                added.append((u, blk, OWNED))
    for u, blk, state in added:                       
        _, ids, st = new[blk]
        pos = next((i for i, x in enumerate(ids) if x & 0xffff > u & 0xffff), len(ids))
        ids.insert(pos, u)
        st.insert(pos, state)
    changed = {blk: v for blk, v in new.items() if v[1] != blocks[blk][1] or v[2] != blocks[blk][2]}
    return _gold(s), given, todo, changed, raised, added


def read(b):
     
    base = {'feature': FEATURE, 'risk': 'experimental', 'total': len(REWARDS), 'courses': len(A.COURSE_IDS)}
    try:
        s = fl.Save(b)
        gold, given, todo, _, _, _ = _plan(s)
    except fl.FeatureError as e:
        return dict(base, gold=0, given=0, missing=0, rewards=[], eligible=False, canGive=False, problem=str(e))
    except (money.SaveError, ValueError, KeyError, TypeError, IndexError):
        return dict(base, gold=0, given=0, missing=0, rewards=[], eligible=False, canGive=False, problem='range_rewards_layout')
    rewards = [{'id': fl.hexid(a), 'name': name, 'kind': kind, 'given': a in given, 'character': given.get(a)}
               for a, name, kind, _ in REWARDS]
    eligible = gold >= len(A.COURSE_IDS)
    return dict(base, gold=gold, given=len(given), missing=len(todo), rewards=rewards, eligible=eligible,
                canGive=eligible and bool(todo), problem=None)


def _write_lists(s, changed):
     
    expect = {}
    for blk, (n, ids, st) in changed.items():
        t = s.secs[n]
        doc = json.loads(t)
        pl = doc[fl.CODE][fl.key(s.ents[n][0])]
        mem = {k: a for k, a, _ in fl.members(t, fl.walk(t, fl.CODE, fl.key(s.ents[n][0]))[0])}
        id_span, id_toks = challenges._typed(t, mem[K_IDS], 'int_array')
        st_span, st_toks = challenges._typed(t, mem[K_STATES], 'char_array')
        if id_span is None or st_span is None or len(id_toks) != len(st_toks):
            raise fl.FeatureError('range_rewards_layout')
        signed = any(x.startswith(b'-') for x in id_toks)       
        old = {x & fl.M32: tok for x, tok in zip((int(v) for v in id_toks), id_toks)}
        new_ids = [old.get(u) or (b'%d' % (u - (1 << 32) if signed and u & 0x80000000 else u)) for u in ids]
        new_st = [b'%d' % v for v in st]
        edits = sorted([(id_span, b','.join(new_ids)), (st_span, b','.join(new_st))], key=lambda x: -x[0][0])
        for (a, z), rep in edits:
            t = t[:a] + rep + t[z:]
        s.secs[n] = t
        pl[K_IDS]['$data'] = [int(x) for x in new_ids]
        pl[K_STATES]['$data'] = list(st)
        expect[n] = doc
    return expect


def apply(b, choice):
     
    if not isinstance(choice, dict) or set(choice) - {'experimental', 'give'} or choice.get('give') not in ('all', None):
        raise fl.FeatureError('bad_request')
    if not choice.get('give'):
        return b, []
    if choice.get('experimental') is not True:
        raise fl.FeatureError('experimental_off', 'the shooting range rewards are experimental')
    s = fl.Save(b)
    gold, given, todo, changed, raised, added = _plan(s)
    if not todo:
        return b, []
    if gold < len(A.COURSE_IDS):
        raise fl.FeatureError('range_not_gold', '%d of %d courses at gold' % (gold, len(A.COURSE_IDS)))
    try:
        who = guns._active_character(b)
    except fl.FeatureError:
        raise fl.FeatureError('range_character')
    t = s.text(money.SEC_INV)
    _, invs = guns._inventories(t)
    views = {who: guns._view(invs[guns.NTH[who]], who)}
    t2, _ = guns._write_kits(t, invs, views, {who: {'rows': [], 'off': [], 'awards': list(todo)}})
    s.set_text(money.SEC_INV, t2)
    expect = _write_lists(s, changed)
    expect[s.index(money.SEC_INV)] = json.loads(t2)
    out = s.build()
    challenges._verify(b, out, expect)
    g2, given2, todo2, changed2, _, _ = _plan(fl.Save(out))               
    if todo2 or changed2 or set(given2) != set(given) | set(todo) or any(given2[a] != who for a in todo):
        raise fl.FeatureError('verify_failed')
    return out, [{'what': 'range_rewards', 'label': 'Shooting range rewards given (experimental)', 'from': len(given),
                  'to': len(given) + len(todo), 'character': who, 'rewards': [AWARDS[a][0] for a in todo],
                  'awards': [fl.hexid(a) for a in todo], 'raised': {fl.hexid(u): [o, n] for u, o, n in raised},
                  'added': [fl.hexid(u) for u, _, _ in added], 'experimental': True}]
