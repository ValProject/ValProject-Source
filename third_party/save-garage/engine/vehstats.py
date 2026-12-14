# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
import struct

M32 = 0xffffffff
DIRT_DEF = 0x947ec73d                                    
FUEL_TAG, DIRT_TAG = 5, 6
DAMAGE_TAGS = (2, 3, 4, 8, 9)
 
 
REPAIRED = {2: struct.pack('<IIII', 0x10, 0, 0, 0), 3: bytes(4), 4: bytes(4), 8: bytes(4), 9: bytes(4)}
 
EMPTY_DEFORM = bytes(16)
REPAIR_COST_MAX = 100000                                 

ENGINE, TRANSMISSION, INDUCTION, BOOST = 'engine', 'transmission', 'induction', 'boost'
 
 
 
_PERF = (
    (ENGINE, 1, '13910c13 1d07c02c 1e8930a1 71f2d7bb 77b196af a6445f6c ad4b8624 b5a62d4f c0b22743 d11fcc53 e138dc3e'),
    (ENGINE, 2, '1046941c 202b6be6 21d5a89c 84e1fd99 86eb3522 8824d259 a06346e5 a80762f2 b2780acf df3a6888 efeb79a3'),
    (ENGINE, 3, '04bf7d0e 11edcf6b 194a586e 2711e7f7 55231e1c 78871b1f 93cc2db7 a4136f72 ba45b69a c2fb98da eab2ba57'),
    (ENGINE, 4, '05f7b77f 2894c4fc 2d588206 390a5705 659a0d44 83fd8e1a 86e837e1 af0083dc b46a82a2 d4aa3c37 ee815092'),
    (TRANSMISSION, 1, 'fb581211'),
    (TRANSMISSION, 2, '31ca7ef5'),
    (TRANSMISSION, 3, '20d4dd0a'),
    (INDUCTION, 'turbo', '03b0dbd7'),
    (INDUCTION, 'supercharger', 'a543027c'),
    (BOOST, 'nitrous', '587b20f4'),
    (BOOST, 'kers', '1b6f6504'),
)
PERF = {int(w, 16): (slot, level) for slot, level, ws in _PERF for w in ws.split()}


def perf(words):
     
    out = {ENGINE: 0, TRANSMISSION: 0, INDUCTION: None, BOOST: None}
    for w in words or ():
        hit = PERF.get(w & M32)
        if hit:
            out[hit[0]] = hit[1]
    return out


def perf_words():
     
    return {'%08x' % w: [s, lv] for w, (s, lv) in sorted(PERF.items())}


def _by_tag(raw, tlvs):
     
    if not tlvs:
        return None
    tags = [t for t, _, _, _ in tlvs]
    if tags != [2, 3, 4, 5, 6, 7, 8, 9]:
        return None
    return {t: (off, n, flag) for t, off, n, flag in tlvs}


def condition(raw, tlvs):
     
    t = _by_tag(raw, tlvs)
    if t is None:
        return None
    off, n, _ = t[FUEL_TAG]
    fuel = struct.unpack_from('<f', raw, off)[0] if n >= 4 else None
    if fuel is not None and not 0.0 <= fuel <= 1.0:
        fuel = None
    off, n, _ = t[DIRT_TAG]
    dirt = None
    if n == 12 and struct.unpack_from('<I', raw, off + 4)[0] == DIRT_DEF:
        dirt = struct.unpack_from('<f', raw, off + 8)[0]
        if not 0.0 <= dirt <= 1.0:
            dirt = None
    damaged = False
    for tag in DAMAGE_TAGS:
        off, n, _ = t[tag]
        data = raw[off:off + n]
        if data != REPAIRED[tag] and not (tag == 2 and data == EMPTY_DEFORM):
            damaged = True
    return {'fuel': None if fuel is None else round(fuel, 4), 'dirt': None if dirt is None else round(dirt, 4),
            'damaged': damaged}


def restore(raw, tlvs, repair=False, refuel=False, clean=False):
     
    t = _by_tag(raw, tlvs)
    if t is None:
        return None
    cond = condition(raw, tlvs)
    out = bytearray()
    pos = 42 + 4 * struct.unpack_from('<H', raw, 38)[0]
    out += raw[:pos]
    for tag, off, n, flag in tlvs:
        data = bytearray(raw[off:off + n])
        if repair and tag in DAMAGE_TAGS and cond['damaged']:
            data = bytearray(REPAIRED[tag])
        elif refuel and tag == FUEL_TAG and cond['fuel'] is not None:
            struct.pack_into('<f', data, 0, 1.0)
        elif clean and tag == DIRT_TAG and cond['dirt'] is not None:
            struct.pack_into('<f', data, 8, 0.0)
        out += struct.pack('<III', tag, len(data), flag) + data
    end = tlvs[-1][1] + tlvs[-1][2]
    out += raw[end:]
    struct.pack_into('<I', out, 0, len(out))
    return bytes(out)


def repair_cost(value):
     
    return value if isinstance(value, int) and not isinstance(value, bool) and 0 < value <= REPAIR_COST_MAX else None
