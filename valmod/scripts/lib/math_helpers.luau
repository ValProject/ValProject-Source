
local MathHelpers = {}

function MathHelpers.clamp(v: number, lo: number, hi: number): number
    if v < lo then
        return lo
    end
    if v > hi then
        return hi
    end
    return v
end

function MathHelpers.lerp(a: number, b: number, t: number): number
    return a + (b - a) * t
end

function MathHelpers.inv_lerp(a: number, b: number, v: number): number
    local span = b - a
    if span == 0 then
        return 0
    end
    return (v - a) / span
end

function MathHelpers.remap(
    v: number,
    in_lo: number,
    in_hi: number,
    out_lo: number,
    out_hi: number,
    clamp_output: boolean?
): number
    local t = MathHelpers.inv_lerp(in_lo, in_hi, v)
    if clamp_output == true then
        t = MathHelpers.clamp(t, 0, 1)
    end
    return MathHelpers.lerp(out_lo, out_hi, t)
end

function MathHelpers.smoothstep(edge0: number, edge1: number, x: number): number
    local t = MathHelpers.clamp(MathHelpers.inv_lerp(edge0, edge1, x), 0, 1)
    return t * t * (3 - 2 * t)
end

function MathHelpers.deg_to_rad(deg: number): number
    return deg * (math.pi / 180)
end

function MathHelpers.rad_to_deg(rad: number): number
    return rad * (180 / math.pi)
end

function MathHelpers.round(v: number): number
    if v >= 0 then
        return math.floor(v + 0.5)
    end
    return math.ceil(v - 0.5)
end

function MathHelpers.vec3_dist_sq(
    ax: number,
    ay: number,
    az: number,
    bx: number,
    by: number,
    bz: number
): number
    local dx = bx - ax
    local dy = by - ay
    local dz = bz - az
    return dx * dx + dy * dy + dz * dz
end

function MathHelpers.vec3_dist(
    ax: number,
    ay: number,
    az: number,
    bx: number,
    by: number,
    bz: number
): number
    return math.sqrt(MathHelpers.vec3_dist_sq(ax, ay, az, bx, by, bz))
end

function MathHelpers.vec3_lerp(
    ax: number,
    ay: number,
    az: number,
    bx: number,
    by: number,
    bz: number,
    t: number
): (number, number, number)
    return MathHelpers.lerp(ax, bx, t), MathHelpers.lerp(ay, by, t), MathHelpers.lerp(az, bz, t)
end

function MathHelpers.vec3_dot(
    ax: number,
    ay: number,
    az: number,
    bx: number,
    by: number,
    bz: number
): number
    return ax * bx + ay * by + az * bz
end

function MathHelpers.vec3_len(x: number, y: number, z: number): number
    return math.sqrt(x * x + y * y + z * z)
end

function MathHelpers.vec3_normalize(x: number, y: number, z: number): (number, number, number)
    local len = MathHelpers.vec3_len(x, y, z)
    if len <= 1e-12 then
        return 0, 0, 0
    end
    return x / len, y / len, z / len
end

return MathHelpers
