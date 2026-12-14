# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import zlib

import featurelib as fl
import sharecode2_data as D

M32 = 0xffffffff
CHECK_BITS = 24
CROCKFORD = '0123456789ABCDEFGHJKMNPQRSTVWXYZ'
_CROCK_IN = {c: i for i, c in enumerate(CROCKFORD)}
_CROCK_IN.update({c.lower(): i for c, i in list(_CROCK_IN.items())})
_CROCK_IN.update({'O': 0, 'o': 0, 'I': 1, 'i': 1, 'L': 1, 'l': 1})
BASE62 = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz'
_B62_IN = {c: i for i, c in enumerate(BASE62)}
GROUP = 5                                                  
SETS = len(D.VERSIONS)


def _err(code, detail=None):
    e = fl.FeatureError(code)
    if detail:
        e.detail = detail
    return e


 
class Writer:
    def __init__(self):
        self.v, self.n = 0, 0

    def put(self, x, k):
        if k:
            self.v = (self.v << k) | (x & ((1 << k) - 1))
            self.n += k

    def gamma(self, n):
         
        x = n + 1
        L = x.bit_length()
        self.put(0, L - 1)
        self.put(x, L)

    def bits(self):
        return self.v, self.n


class Reader:
    def __init__(self, v, n):
        self.v, self.n, self.at = v, n, 0

    def get(self, k):
        if self.at + k > self.n:
            raise ValueError('bits missing')
        x = (self.v >> (self.n - self.at - k)) & ((1 << k) - 1) if k else 0
        self.at += k
        return x

    def gamma(self):
        z = 0
        while self.get(1) == 0:
            z += 1
            if z > 24:
                raise ValueError('number too large')
        return ((1 << z) | self.get(z)) - 1

    def left(self):
        return self.n - self.at


def gamma_bits(n):
    return 2 * (n + 1).bit_length() - 1


 
_IDX = {}


def table(name, t):
     
    return D.TABLES[name][:D.VERSIONS[t - 1][name]]


def index(name, t):
    k = (name, t)
    if k not in _IDX:
        _IDX[k] = {v: i for i, v in enumerate(table(name, t))}
    return _IDX[k]


def ref_width(name, t):
    return D.VERSIONS[t - 1][name].bit_length()


def put_ref(w, name, t, value):
    n, k = D.VERSIONS[t - 1][name], ref_width(name, t)
    i = index(name, t).get(value)
    if i is None:
        w.put(n, k)
        w.put(value, 32)
    else:
        w.put(i, k)


def ref_bits(name, t, value):
    return ref_width(name, t) + (0 if value in index(name, t) else 32)


def get_ref(r, name, t):
    n = D.VERSIONS[t - 1][name]
    i = r.get(ref_width(name, t))
    if i == n:
        return r.get(32)
    if i > n:
        raise ValueError('%s index' % name)
    return D.TABLES[name][i]


def put_set(w, t):
    w.gamma(t - 1)


def get_set(r):
    t = r.gamma() + 1
    if t > SETS:
        raise _err('share_version', 'table set %d' % t)
    return t


 
def _pack(v, n):
    pad = -n % 8
    return (v << pad).to_bytes((n + pad) // 8, 'big') + n.to_bytes(2, 'big')


def check(head, v, n):
    return zlib.crc32(head.encode('ascii') + _pack(v, n)) & ((1 << CHECK_BITS) - 1)


def to_crockford(head, v, n):
     
    pad = -(CHECK_BITS + n) % 5
    v, n = v << pad, n + pad
    allv, alln = (check(head, v, n) << n) | v, CHECK_BITS + n
    s = ''.join(CROCKFORD[(allv >> (alln - 5 * (i + 1))) & 31] for i in range(alln // 5))
    return '-'.join(s[k:k + GROUP] for k in range(0, len(s), GROUP))


def from_crockford(head, data):
     
    s = data.replace('-', '')
    if not s or any(c not in _CROCK_IN for c in s) or 5 * len(s) <= CHECK_BITS:
        raise _err('share_checksum')
    allv = 0
    for c in s:
        allv = (allv << 5) | _CROCK_IN[c]
    n = 5 * len(s) - CHECK_BITS
    v, crc = allv & ((1 << n) - 1), allv >> n
    if check(head, v, n) != crc:
        raise _err('share_checksum')
    return v, n


def to_base62(head, v, n):
    allv = (1 << (CHECK_BITS + n)) | (check(head, v, n) << n) | v       
    out = []
    while allv:
        allv, d = divmod(allv, 62)
        out.append(BASE62[d])
    return ''.join(reversed(out))


def from_base62(head, data):
    if not data or any(c not in _B62_IN for c in data) or data[0] == '0':
        raise _err('share_checksum')
    allv = 0
    for c in data:
        allv = allv * 62 + _B62_IN[c]
    alln = allv.bit_length() - 1
    if alln <= CHECK_BITS:
        raise _err('share_checksum')
    allv ^= 1 << alln
    n = alln - CHECK_BITS
    v, crc = allv & ((1 << n) - 1), allv >> n
    if check(head, v, n) != crc:
        raise _err('share_checksum')
    return v, n


def end(r, step=5):
     
    rest = r.left()
    if rest >= step or r.get(rest) != 0:
        raise ValueError('bits left over')


 
OUTFIT_VERSION = 2
MAX_KITS = 60


def _outfit_bits(t, ks, lab, flag):
    w = Writer()
    put_set(w, t)
    w.put(1 if lab else 0, 1)
    w.put(1 if flag else 0, 1)
    if lab:
        put_ref(w, 'labels', t, lab)
    if flag:
        w.put(flag, 10)
    states = []
    for _, s in ks:
        if s not in states:
            states.append(s)
    w.gamma(len(states))
    for s in states:
        put_ref(w, 'states', t, s)
    w.put(len(ks), 6)
    sw = max(len(states) - 1, 0).bit_length()
    for g, s in ks:
        put_ref(w, 'garments', t, g)
        w.put(states.index(s), sw)
    return w.bits()


def encode_outfit(letter, ks, lab, flag):
     
    head = 'SG%d%s' % (OUTFIT_VERSION, letter)
    best = None
    for t in range(1, SETS + 1):
        v, n = _outfit_bits(t, ks, lab, flag)
        if best is None or n < best[1]:
            best = (v, n)
    return 'SG%d-%s-%s' % (OUTFIT_VERSION, letter, to_crockford(head, *best))


def decode_outfit(letter, data):
     
    head = 'SG%d%s' % (OUTFIT_VERSION, letter)
    v, n = from_crockford(head, data)
    try:
        r = Reader(v, n)
        t = get_set(r)
        has_label, has_flag = r.get(1), r.get(1)
        lab = get_ref(r, 'labels', t) if has_label else 0
        flag = r.get(10) if has_flag else 0
        ns = r.gamma()
        if ns > MAX_KITS:
            raise ValueError('states')
        states = [get_ref(r, 'states', t) for _ in range(ns)]
        nk = r.get(6)
        if nk > MAX_KITS:
            raise ValueError('kits')
        sw = max(ns - 1, 0).bit_length()
        ks = []
        for _ in range(nk):
            g = get_ref(r, 'garments', t)
            i = r.get(sw)
            if i >= ns:
                raise ValueError('state index')
            ks.append((g, states[i]))
        if (has_label and not lab) or (has_flag and not flag):
            raise ValueError('empty field')
         
        if _outfit_bits(t, ks, lab, flag) != (v >> (n - r.at), r.at):
            raise ValueError('not the way it is written')
        end(r)
    except ValueError as e:
        raise _err('share_bad_code', str(e)) from e
    return lab, flag, ks
