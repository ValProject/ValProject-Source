
local ViseHelpers = {}

ViseHelpers.KNOWN_MODEL_HASHES = {
    banshee = "0x4892BE1F9E76DE37",
    cheetah2 = "0xA7F6AF9F0637077C",
    rhino = "0x833F7939ECB6A4E3",
    akane = "0x81C17FD1616D25F4",
    airgator = "0x10880FEC5B245C35",
    hydra = "0xE056CAF6ED883052",
    sandking_4dr = "0x5414B212485DF7C9",
    trailergooseneck = "0x524EE43F28963650",
    player_zero = "0xC2EF4E3028B7EF11",
    player_one = "0x0D55AC9A19F4487A",
    a_c_alligator_01 = "0xE16499EB1B7A6734",
    a_c_sharktiger = "0xD5F0871D393437EF",
    a_m_y_skater_01 = "0x4BEC7AD8E68C98D3",
}

function ViseHelpers.clamp(v: number, lo: number, hi: number): number
    if v ~= v or v < lo then
        return lo
    end
    if v > hi then
        return hi
    end
    return v
end

function ViseHelpers.safe_dt(dt: number, max_dt: number?): number
    local ceiling = max_dt or 0.1
    local raw = if dt > 0.0 then dt else (1.0 / 60.0)
    return ViseHelpers.clamp(raw, 0.001, ceiling)
end

function ViseHelpers.make_key_edge(): (number) -> boolean
    local prev_down: { [number]: boolean } = {}
    return function(vk: number): boolean
        if vk == nil or vk ~= vk then
            return false
        end
        local down = vise.input.is_key_down(vk)
        local was_down = prev_down[vk] == true
        prev_down[vk] = down
        return down and not was_down
    end
end


local function u64_add(ah: number, al: number, bh: number, bl: number): (number, number)
    local lo = al + bl
    local carry = if lo >= 4294967296 then 1 else 0
    return bit32.band(ah + bh + carry, 0xFFFFFFFF), bit32.band(lo, 0xFFFFFFFF)
end

local function u64_xor(ah: number, al: number, bh: number, bl: number): (number, number)
    return bit32.bxor(ah, bh), bit32.bxor(al, bl)
end

local function u64_rotl(h: number, l: number, r: number): (number, number)
    if r >= 32 then
        local s = r - 32
        if s == 0 then
            return l, h
        end
        return bit32.bor(bit32.lshift(l, s), bit32.rshift(h, 32 - s)),
            bit32.bor(bit32.lshift(h, s), bit32.rshift(l, 32 - s))
    end
    return bit32.bor(bit32.lshift(h, r), bit32.rshift(l, 32 - r)),
        bit32.bor(bit32.lshift(l, r), bit32.rshift(h, 32 - r))
end

local function u64_mul(ah: number, al: number, bh: number, bl: number): (number, number)
    local a0 = bit32.band(al, 0xFFFF)
    local a1 = bit32.rshift(al, 16)
    local a2 = bit32.band(ah, 0xFFFF)
    local a3 = bit32.rshift(ah, 16)

    local b0 = bit32.band(bl, 0xFFFF)
    local b1 = bit32.rshift(bl, 16)
    local b2 = bit32.band(bh, 0xFFFF)
    local b3 = bit32.rshift(bh, 16)

    local p0 = a0 * b0
    local r0 = p0 % 65536
    local c0 = math.floor(p0 / 65536)

    local p1 = a0 * b1 + a1 * b0 + c0
    local r1 = p1 % 65536
    local c1 = math.floor(p1 / 65536)

    local p2 = a0 * b2 + a1 * b1 + a2 * b0 + c1
    local r2 = p2 % 65536
    local c2 = math.floor(p2 / 65536)

    local p3 = a0 * b3 + a1 * b2 + a2 * b1 + a3 * b0 + c2
    local r3 = p3 % 65536

    return r3 * 65536 + r2, r1 * 65536 + r0
end

local function u64_fmix64(h: number, l: number): (number, number)
    h, l = u64_xor(h, l, 0, bit32.rshift(h, 1))
    h, l = u64_mul(h, l, 0xFF51AFD7, 0xED558CCD)
    h, l = u64_xor(h, l, 0, bit32.rshift(h, 1))
    h, l = u64_mul(h, l, 0xC4CEB9FE, 0x1A85EC53)
    h, l = u64_xor(h, l, 0, bit32.rshift(h, 1))
    return h, l
end

function ViseHelpers.model_hash64(name: string): string
    local C1H, C1L = 0x87C37B91, 0x114253D5
    local C2H, C2L = 0x4CF5AD43, 0x2745937F

    local lower = string.lower(name)
    local len = #lower
    local nblocks = math.floor(len / 16)
    local h1h, h1l = 0, 0
    local h2h, h2l = 0, 0

    for i = 0, nblocks - 1 do
        local base = i * 16 + 1
        local b0, b1, b2, b3, b4, b5, b6, b7 = string.byte(lower, base, base + 7)
        local b8, b9, b10, b11, b12, b13, b14, b15 = string.byte(lower, base + 8, base + 15)

        local k1l = b0 + b1 * 256 + b2 * 65536 + b3 * 16777216
        local k1h = b4 + b5 * 256 + b6 * 65536 + b7 * 16777216
        local k2l = b8 + b9 * 256 + b10 * 65536 + b11 * 16777216
        local k2h = b12 + b13 * 256 + b14 * 65536 + b15 * 16777216

        k1h, k1l = u64_mul(k1h, k1l, C1H, C1L)
        k1h, k1l = u64_rotl(k1h, k1l, 31)
        k1h, k1l = u64_mul(k1h, k1l, C2H, C2L)
        h1h, h1l = u64_xor(h1h, h1l, k1h, k1l)
        h1h, h1l = u64_rotl(h1h, h1l, 27)
        h1h, h1l = u64_add(h1h, h1l, h2h, h2l)
        h1h, h1l = u64_mul(h1h, h1l, 0, 5)
        h1h, h1l = u64_add(h1h, h1l, 0, 0x52DCE729)

        k2h, k2l = u64_mul(k2h, k2l, C2H, C2L)
        k2h, k2l = u64_rotl(k2h, k2l, 33)
        k2h, k2l = u64_mul(k2h, k2l, C1H, C1L)
        h2h, h2l = u64_xor(h2h, h2l, k2h, k2l)
        h2h, h2l = u64_rotl(h2h, h2l, 31)
        h2h, h2l = u64_add(h2h, h2l, h1h, h1l)
        h2h, h2l = u64_mul(h2h, h2l, 0, 5)
        h2h, h2l = u64_add(h2h, h2l, 0, 0x38495AB5)
    end

    local tail_start = nblocks * 16 + 1
    local rem = len % 16
    local k1h, k1l = 0, 0
    local k2h, k2l = 0, 0

    for j = 0, rem - 1 do
        local byte_val = string.byte(lower, tail_start + j)
        if j < 4 then
            k1l = bit32.bxor(k1l, bit32.lshift(byte_val, j * 8))
        elseif j < 8 then
            k1h = bit32.bxor(k1h, bit32.lshift(byte_val, (j - 4) * 8))
        elseif j < 12 then
            k2l = bit32.bxor(k2l, bit32.lshift(byte_val, (j - 8) * 8))
        else
            k2h = bit32.bxor(k2h, bit32.lshift(byte_val, (j - 12) * 8))
        end
    end

    if rem > 8 then
        k2h, k2l = u64_mul(k2h, k2l, C2H, C2L)
        k2h, k2l = u64_rotl(k2h, k2l, 33)
        k2h, k2l = u64_mul(k2h, k2l, C1H, C1L)
        h2h, h2l = u64_xor(h2h, h2l, k2h, k2l)
    end
    if rem > 0 then
        k1h, k1l = u64_mul(k1h, k1l, C1H, C1L)
        k1h, k1l = u64_rotl(k1h, k1l, 31)
        k1h, k1l = u64_mul(k1h, k1l, C2H, C2L)
        h1h, h1l = u64_xor(h1h, h1l, k1h, k1l)
    end

    h1h, h1l = u64_xor(h1h, h1l, 0, len)
    h2h, h2l = u64_xor(h2h, h2l, 0, len)
    h1h, h1l = u64_add(h1h, h1l, h2h, h2l)
    h2h, h2l = u64_add(h2h, h2l, h1h, h1l)
    h1h, h1l = u64_fmix64(h1h, h1l)
    h2h, h2l = u64_fmix64(h2h, h2l)
    h1h, h1l = u64_add(h1h, h1l, h2h, h2l)

    return string.format("0x%08X%08X", h1h, h1l)
end


function ViseHelpers.entity_exists(handle: any): boolean
    if not vise.native.available() or not vise.native.handle_valid(handle) then
        return false
    end
    local ok, exists = pcall(vise.native.call, "ENTITY::DOES_ENTITY_EXIST", "h->b", handle)
    return ok and exists == true
end

function ViseHelpers.player_ped(): string?
    if not vise.native.available() then
        return nil
    end
    local ok, ped = pcall(vise.native.call, "PLAYER::PLAYER_PED_ID", "->h")
    if not ok or not vise.native.handle_valid(ped) then
        return nil
    end
    return ped
end

function ViseHelpers.current_vehicle(ped: string?): string?
    if not vise.native.available() then
        return nil
    end
    local target_ped = ped or ViseHelpers.player_ped()
    if not target_ped or not vise.native.handle_valid(target_ped) then
        return nil
    end
    local ok_v, veh = pcall(vise.native.call, "PED::GET_VEHICLE_PED_IS_USING", "h,b->h", target_ped, false)
    if not ok_v or not vise.native.handle_valid(veh) then
        return nil
    end
    local ok_ex, exists = pcall(vise.native.call, "ENTITY::DOES_ENTITY_EXIST", "h->b", veh)
    if not ok_ex or not exists then
        return nil
    end
    return veh
end

function ViseHelpers.entity_coords(entity: string, alive: boolean?): (boolean, number, number, number)
    if not vise.native.available() or not vise.native.handle_valid(entity) then
        return false, 0.0, 0.0, 0.0
    end
    local flag = if alive == nil then true else alive
    local ok, x, y, z = pcall(vise.native.call, "ENTITY::GET_ENTITY_COORDS", "h,b->v3", entity, flag)
    if not ok then
        return false, 0.0, 0.0, 0.0
    end
    return true, x, y, z
end

function ViseHelpers.entity_heading(entity: string): (boolean, number)
    if not vise.native.available() or not vise.native.handle_valid(entity) then
        return false, 0.0
    end
    local ok, heading = pcall(vise.native.call, "ENTITY::GET_ENTITY_HEADING", "h->f32", entity)
    if not ok then
        return false, 0.0
    end
    return true, heading
end

function ViseHelpers.teleport_entity(
    entity: string,
    x: number,
    y: number,
    z: number,
    heading: number?
): boolean
    if not vise.native.available() or not vise.native.handle_valid(entity) then
        return false
    end
    pcall(vise.native.call, "STREAMING::REQUEST_COLLISION_AT_COORD", "v3->", x, y, z)
    local ok = pcall(
        vise.native.call,
        "ENTITY::SET_ENTITY_COORDS_NO_OFFSET",
        "h,v3,b,b,b,f32->",
        entity,
        x,
        y,
        z,
        false,
        false,
        false,
        0.0
    )
    if ok and heading ~= nil then
        pcall(vise.native.call, "ENTITY::SET_ENTITY_HEADING", "h,f32->", entity, heading)
    end
    return ok
end

function ViseHelpers.set_weather(weather_name: string?, transition_sec: number?): boolean
    if not vise.native.available() then
        return false
    end
    if weather_name == nil or weather_name == "" then
        local ok1 = pcall(vise.native.call, "MISC::CLEAR_OVERRIDE_WEATHER", "->")
        local ok2 = pcall(vise.native.call, "MISC::CLEAR_WEATHER_TYPE_PERSIST", "->")
        local ok3 = pcall(vise.native.call, "MISC::_SET_WEATHER_TYPE_FROZEN", "b->", false)
        return ok1 and ok2 and ok3
    end
    local hash = vise.joaat(weather_name)
    local blend = ViseHelpers.clamp(transition_sec or 2.0, 0.0, 60.0)
    local ok = pcall(
        vise.native.call,
        "MISC::SET_WEATHER_TYPE",
        "u32,b,b,b,f32,b,b->",
        hash,
        true,
        true,
        true,
        blend,
        false,
        false
    )
    return ok
end

function ViseHelpers.set_clock(
    hour: number,
    minute: number?,
    second: number?,
    skip_time_event: boolean?
): boolean
    if not vise.native.available() then
        return false
    end
    local h = math.floor(hour) % 24
    local m = math.floor(minute or 0) % 60
    local s = math.floor(second or 0) % 60
    local ok = pcall(
        vise.native.call,
        "CLOCK::SET_CLOCK_TIME",
        "i32,i32,i32,b->",
        h,
        m,
        s,
        skip_time_event == true
    )
    return ok
end

function ViseHelpers.get_clock(): (boolean, number, number)
    if not vise.native.available() then
        return false, 0, 0
    end
    local ok_h, hours = pcall(vise.native.call, "CLOCK::GET_CLOCK_HOURS", "->i32")
    local ok_m, minutes = pcall(vise.native.call, "CLOCK::GET_CLOCK_MINUTES", "->i32")
    if not ok_h or not ok_m then
        return false, 0, 0
    end
    return true, hours, minutes
end

function ViseHelpers.entity_velocity(entity: string, bone_idx: number?): (boolean, number, number, number)
    if not vise.native.available() or not vise.native.handle_valid(entity) then
        return false, 0.0, 0.0, 0.0
    end
    local bone = if bone_idx == nil then -1 else math.floor(bone_idx)
    local ok, vx, vy, vz = pcall(vise.native.call, "ENTITY::GET_ENTITY_VELOCITY", "h,i32->v3", entity, bone)
    if not ok then
        return false, 0.0, 0.0, 0.0
    end
    return true, vx, vy, vz
end

function ViseHelpers.set_entity_health(
    entity: string,
    health: number,
    respect_invincible: boolean?,
    p4: boolean?
): boolean
    if not vise.native.available() or not vise.native.handle_valid(entity) then
        return false
    end
    local hp = math.max(0, math.floor(health))
    local ok = pcall(
        vise.native.call,
        "ENTITY::SET_ENTITY_HEALTH",
        "h,i32,u64,u64,b,b->",
        entity,
        hp,
        "0x0000000000000000",
        "0x0000000000000000",
        respect_invincible == true,
        p4 == true
    )
    return ok
end

function ViseHelpers.set_wanted_level(ped: string, level: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local clamped = math.floor(ViseHelpers.clamp(level, 0, 6))
    local ok = pcall(vise.native.call, "PLAYER::SET_PLAYER_WANTED_LEVEL", "h,i32->", ped, clamped)
    return ok
end

function ViseHelpers.get_wanted_level(ped: string): (boolean, number)
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false, 0
    end
    local ok, level = pcall(vise.native.call, "PLAYER::GET_PLAYER_WANTED_LEVEL", "h->i32", ped)
    if not ok then
        return false, 0
    end
    return true, level
end

function ViseHelpers.clear_wanted_level(ped: string): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local ok = pcall(vise.native.call, "PLAYER::CLEAR_PLAYER_WANTED_LEVEL", "h->", ped)
    return ok
end

function ViseHelpers.set_ped_armour_zone(
    ped: string,
    zone: number,
    value: number,
    apply_as_damage: boolean?
): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local z = math.floor(zone)
    if z < 0 or z > 5 then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "PED::_FORCE_SET_PED_ARMOUR_ON_BODY_PART",
        "h,f32,i32,b->",
        ped,
        math.max(0.0, value),
        z,
        apply_as_damage == true
    )
    return ok
end

function ViseHelpers.set_ped_armour_all_zones(ped: string, per_zone_value: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local all_ok = true
    for zone = 0, 5 do
        if not ViseHelpers.set_ped_armour_zone(ped, zone, per_zone_value, false) then
            all_ok = false
        end
    end
    return all_ok
end

function ViseHelpers.get_ped_total_armour(ped: string): (boolean, number)
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false, 0.0
    end
    local ok, total = pcall(vise.native.call, "PED::_GET_PED_TOTAL_ARMOUR", "h->f32", ped)
    if not ok then
        return false, 0.0
    end
    return true, total
end

function ViseHelpers.clear_ped_tasks_immediately(
    ped: string,
    clear_secondary: boolean?,
    reset_motion_state: boolean?
): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "TASK::CLEAR_PED_TASKS_IMMEDIATELY",
        "h,b,b->",
        ped,
        clear_secondary == true,
        reset_motion_state == true
    )
    return ok
end

function ViseHelpers.set_time_scale(scale: number): boolean
    if not vise.native.available() then
        return false
    end
    local safe_scale = ViseHelpers.clamp(scale, 0.01, 1.0)
    local ok = pcall(vise.native.call, "MISC::SET_TIME_SCALE", "f32->", safe_scale)
    return ok
end


ViseHelpers.CAMERA_HASHES = {
    DEFAULT_ANIMATED_CAMERA = 0x397ED48C,
    DRUNK_SHAKE = 0x38208C89,
    HAND_SHAKE = 0xEC6AA82D,
}

ViseHelpers.HUD_COLORS = {
    COLOR_WHITE = 0x41DD2EAF,
    COLOR_YELLOW = 0x96085F9C,
    COLOR_RED = 0x333FC632,
}

function ViseHelpers.create_camera(cam_hash: number?, active: boolean?): number?
    if not vise.native.available() then
        return nil
    end
    local hash = cam_hash or ViseHelpers.CAMERA_HASHES.DEFAULT_ANIMATED_CAMERA
    local activate = if active == nil then true else active
    local ok, cam = pcall(vise.native.call, "CAMERA::CREATE_CAMERA", "u32,b->i32", hash, activate)
    if not ok or cam == 0 then
        return nil
    end
    return cam
end

function ViseHelpers.set_cam_coord(
    cam: number,
    x: number,
    y: number,
    z: number,
    dirty_flag: boolean?
): boolean
    if not vise.native.available() or cam == 0 then
        return false
    end
    local flag = if dirty_flag == nil then true else dirty_flag
    local ok = pcall(vise.native.call, "CAMERA::SET_CAM_COORD", "i32,v3,b->", cam, x, y, z, flag)
    return ok
end

function ViseHelpers.set_cam_rot(
    cam: number,
    rx_rad: number,
    ry_rad: number,
    rz_rad: number,
    rot_order: number?,
    dirty_flag: boolean?
): boolean
    if not vise.native.available() or cam == 0 then
        return false
    end
    local order = if rot_order == nil then 2 else math.floor(rot_order)
    if order < 0 or order > 5 then
        return false
    end
    local flag = if dirty_flag == nil then true else dirty_flag
    local ok = pcall(
        vise.native.call,
        "CAMERA::SET_CAM_ROT",
        "i32,v3,i32,b->",
        cam,
        rx_rad,
        ry_rad,
        rz_rad,
        order,
        flag
    )
    return ok
end

function ViseHelpers.set_cam_fov(cam: number, fov_deg: number): boolean
    if not vise.native.available() or cam == 0 then
        return false
    end
    local clamped = ViseHelpers.clamp(fov_deg, 1.0, 130.0)
    local ok = pcall(vise.native.call, "CAMERA::SET_CAM_FOV", "i32,f32->", cam, clamped)
    return ok
end

function ViseHelpers.render_script_cams(
    render: boolean,
    ease: boolean?,
    ease_time_ms: number?,
    force_relative_if_paused: boolean?,
    use_blend_out_struct: boolean?,
    rendering_options: number?
): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "CAMERA::RENDER_SCRIPT_CAMS",
        "b,b,i32,b,b,i32->",
        render,
        ease == true,
        math.floor(ease_time_ms or 0),
        if force_relative_if_paused == nil then true else force_relative_if_paused,
        use_blend_out_struct == true,
        math.floor(rendering_options or 0)
    )
    return ok
end

function ViseHelpers.destroy_cam(cam: number, destroy_all_threads: boolean?): boolean
    if not vise.native.available() or cam == 0 then
        return false
    end
    local ok = pcall(vise.native.call, "CAMERA::DESTROY_CAM", "i32,b->", cam, destroy_all_threads == true)
    return ok
end

function ViseHelpers.is_waypoint_active(): boolean
    if not vise.native.available() then
        return false
    end
    local ok, active = pcall(vise.native.call, "MAP::IS_WAYPOINT_ACTIVE", "->b")
    return ok and active == true
end

function ViseHelpers.get_waypoint_coords(): (boolean, number, number, number)
    if not ViseHelpers.is_waypoint_active() then
        return false, 0.0, 0.0, 0.0
    end
    local ok, wx, wy, wz = pcall(vise.native.call, "MAP::_GET_WAYPOINT_COORDS", "->v3")
    if not ok then
        return false, 0.0, 0.0, 0.0
    end
    return true, wx, wy, wz
end

function ViseHelpers.set_new_waypoint_at_coord(
    x: number,
    y: number,
    z: number,
    flags: number?
): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "HUD::_SET_NEW_WAYPOINT_AT_COORD",
        "f32,f32,f32,i32->",
        x,
        y,
        z,
        math.floor(flags or 0)
    )
    return ok
end

function ViseHelpers.set_show_minimap_override(show: boolean): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "MAP::_SET_SHOW_MINIMAP_OVERRIDE", "b->", show)
    return ok
end

function ViseHelpers.load_scene_start_sphere(
    x: number,
    y: number,
    z: number,
    radius: number?,
    flags: number?
): boolean
    if not vise.native.available() then
        return false
    end
    local r = radius or 60.0
    if r <= 0.0 then
        return false
    end
    local ok, started = pcall(
        vise.native.call,
        "STREAMING::LOAD_SCENE_START_SPHERE",
        "v3,f32,i32->b",
        x,
        y,
        z,
        r,
        math.floor(flags or 0)
    )
    return ok and started == true
end

function ViseHelpers.is_load_scene_active(): boolean
    if not vise.native.available() then
        return false
    end
    local ok, active = pcall(vise.native.call, "STREAMING::IS_LOAD_SCENE_ACTIVE", "->b")
    return ok and active == true
end

function ViseHelpers.is_load_scene_loaded(): boolean
    if not vise.native.available() then
        return false
    end
    local ok, loaded = pcall(vise.native.call, "STREAMING::IS_LOAD_SCENE_LOADED", "->b")
    return ok and loaded == true
end

function ViseHelpers.load_scene_stop(): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "STREAMING::LOAD_SCENE_STOP", "->")
    return ok
end

function ViseHelpers.is_player_switch_in_progress(): boolean
    if not vise.native.available() then
        return false
    end
    local ok, active = pcall(vise.native.call, "STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS", "->b")
    return ok and active == true
end


ViseHelpers.VEHICLE_LIGHTS = {
    OFF = 1,
    ON = 2,
}

function ViseHelpers.set_vehicle_engine_health(veh: string, norm_health: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local clamped = ViseHelpers.clamp(norm_health, 0.0, 1.0)
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_ENGINE_HEALTH", "h,f32->", veh, clamped)
    return ok
end

function ViseHelpers.get_vehicle_engine_health(veh: string): (boolean, number)
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false, 0.0
    end
    local ok, health = pcall(vise.native.call, "VEHICLE::GET_VEHICLE_ENGINE_HEALTH", "h->f32", veh)
    if not ok then
        return false, 0.0
    end
    return true, health
end

function ViseHelpers.set_vehicle_body_health(veh: string, norm_health: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local clamped = ViseHelpers.clamp(norm_health, 0.0, 1.0)
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_BODY_HEALTH", "h,f32->", veh, clamped)
    return ok
end

function ViseHelpers.set_vehicle_petrol_tank_health(veh: string, norm_health: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local clamped = ViseHelpers.clamp(norm_health, 0.0, 1.0)
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_PETROL_TANK_HEALTH", "h,f32->", veh, clamped)
    return ok
end

function ViseHelpers.set_vehicle_dirt_level(veh: string, dirt_level: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local clamped = ViseHelpers.clamp(dirt_level, 0.0, 1.0)
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_DIRT_LEVEL", "h,f32->", veh, clamped)
    return ok
end

function ViseHelpers.repair_vehicle(veh: string): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_FIXED", "h->", veh)
    ViseHelpers.set_vehicle_dirt_level(veh, 0.0)
    ViseHelpers.set_vehicle_engine_health(veh, 1.0)
    ViseHelpers.set_vehicle_body_health(veh, 1.0)
    ViseHelpers.set_vehicle_petrol_tank_health(veh, 1.0)
    pcall(vise.native.call, "VEHICLE::SET_VEHICLE_ENGINE_ON", "h,b,b,b->", veh, true, true, false)
    return ok
end

function ViseHelpers.set_vehicle_lights(veh: string, mode: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local m = math.floor(mode)
    if m ~= ViseHelpers.VEHICLE_LIGHTS.OFF and m ~= ViseHelpers.VEHICLE_LIGHTS.ON then
        return false
    end
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_LIGHTS", "h,i32->", veh, m)
    return ok
end

function ViseHelpers.set_vehicle_all_lights_on(veh: string, on: boolean): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local ok = pcall(vise.native.call, "VEHICLE::_SET_VEHICLE_ALL_LIGHTS_ON", "h,b->", veh, on)
    return ok
end

function ViseHelpers.set_vehicle_forward_speed(veh: string, speed_mps: number, flag: boolean?): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "VEHICLE::SET_VEHICLE_FORWARD_SPEED",
        "h,f32,b->",
        veh,
        speed_mps,
        flag == true
    )
    return ok
end

function ViseHelpers.set_vehicle_on_ground_properly(
    veh: string,
    p1: boolean?,
    p2: number?,
    p3: boolean?
): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local ok, snapped = pcall(
        vise.native.call,
        "VEHICLE::SET_VEHICLE_ON_GROUND_PROPERLY",
        "h,b,i32,b->b",
        veh,
        if p1 == nil then true else p1,
        math.floor(p2 or 0),
        p3 == true
    )
    return ok and snapped == true
end

function ViseHelpers.override_nitrous_capacity(veh: string, capacity: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) or capacity < 0.0 then
        return false
    end
    local ok = pcall(vise.native.call, "VEHICLE::_OVERRIDE_NITROUS_CAPACITY", "h,f32->", veh, capacity)
    return ok
end

function ViseHelpers.set_nitrous_level(veh: string, normalized_level: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local clamped = ViseHelpers.clamp(normalized_level, 0.0, 1.0)
    local ok = pcall(vise.native.call, "VEHICLE::_SET_NITROUS_LEVEL", "h,f32->", veh, clamped)
    return ok
end

function ViseHelpers.has_nitrous(veh: string): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local ok, has_nos = pcall(vise.native.call, "VEHICLE::_HAS_NITROUS", "h->b", veh)
    return ok and has_nos == true
end

function ViseHelpers.is_nitrous_active(veh: string): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local ok, active = pcall(vise.native.call, "VEHICLE::IS_NITROUS_ACTIVE", "h->b", veh)
    return ok and active == true
end

function ViseHelpers.set_petrol_level_fraction(veh: string, fraction: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local clamped = ViseHelpers.clamp(fraction, 0.0, 1.0)
    local ok = pcall(vise.native.call, "VEHICLE::_SET_PETROL_LEVEL_FRACTION", "h,f32->", veh, clamped)
    return ok
end

function ViseHelpers.set_min_petrol_level_fraction(veh: string, min_fraction: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local clamped = ViseHelpers.clamp(min_fraction, 0.0, 1.0)
    local ok = pcall(vise.native.call, "VEHICLE::_SET_MIN_PETROL_LEVEL_FRACTION", "h,f32->", veh, clamped)
    return ok
end

function ViseHelpers.set_vehicle_doors_locked(veh: string, lock_status: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) then
        return false
    end
    local status = math.floor(lock_status)
    if status < 0 or status > 20 then
        return false
    end
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_DOORS_LOCKED", "h,i32->", veh, status)
    return ok
end

function ViseHelpers.set_vehicle_doors_locked_for_ped(veh: string, ped: string, locked: boolean): boolean
    if not vise.native.available() or not vise.native.handle_valid(veh) or not vise.native.handle_valid(ped) then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "VEHICLE::_SET_VEHICLE_DOORS_LOCKED_FOR_PED",
        "h,h,b->",
        veh,
        ped,
        locked
    )
    return ok
end


ViseHelpers.CURRENCY_HASHES = {
    CURRENCY_CASH = 0x7C407083,
    PATHSET_PLAYER_CURRENCY = 0x96F2DE61,        
    PATHSET_PLAYER_CURRENCY_BANK = 0x545AA73A,   
    PATHSET_PLAYER_CURRENCY_STASH = 0xA1768710,  
}

ViseHelpers.WEAPON_CARRY_LIMITS = {
    DEFAULT_LONGARMS = 2,   
    DEFAULT_SHORTARMS = 2,  
    DEFAULT_CLASS1 = 1,     
    MIN_LONGARMS = 1,
    MAX_LONGARMS = 50,      
}

function ViseHelpers.set_infinite_ammo_all(ped: string, enabled: boolean): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local ok = pcall(vise.native.call, "WEAPON::_SET_PED_INFINITE_AMMO_ALL", "h,b->", ped, enabled)
    return ok
end

function ViseHelpers.set_infinite_ammo_clip(ped: string, enabled: boolean): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local ok = pcall(vise.native.call, "WEAPON::_SET_PED_INFINITE_AMMO_CLIP", "h,b->", ped, enabled)
    return ok
end

function ViseHelpers.get_inventory_id_from_ped(ped: string): number?
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return nil
    end
    local ok, inv_id = pcall(vise.native.call, "INVENTORY::_INVENTORY_GET_INVENTORY_ID_FROM_PED", "h->i32", ped)
    if not ok or inv_id == nil or inv_id == 0 or inv_id == -1 then
        return nil
    end
    return inv_id
end

function ViseHelpers.set_longarm_carry_limit(inv_id: number, limit: number): boolean
    if not vise.native.available() or inv_id == 0 or inv_id == -1 then
        return false
    end
    local clamped = math.floor(ViseHelpers.clamp(limit, 1, 50))
    local ok, applied = pcall(
        vise.native.call,
        "INVENTORY::_SET_LONGARM_CARRY_LIMIT",
        "i32,u32->b",
        inv_id,
        clamped
    )
    return ok and applied == true
end

function ViseHelpers.reset_longarm_carry_limit(inv_id: number): boolean
    if not vise.native.available() or inv_id == 0 or inv_id == -1 then
        return false
    end
    local ok, reset_ok = pcall(vise.native.call, "INVENTORY::_RESET_LONGARM_CARRY_LIMIT", "i32->b", inv_id)
    return ok and reset_ok == true
end

function ViseHelpers.set_outgoing_damage_multiplier(ped: string, multiplier: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local mult = math.max(0.0, multiplier)
    local all_ok = true
    for dmg_type = 0, 18 do
        local ok = pcall(
            vise.native.call,
            "PED::_SET_DAMAGE_MODIFIER_FOR_DAMAGE_TYPE",
            "h,i32,f32->",
            ped,
            dmg_type,
            mult
        )
        if not ok then
            all_ok = false
        end
    end
    return all_ok
end

function ViseHelpers.set_explosive_ammo_cheat(enabled: boolean, player_idx: number?): boolean
    if not vise.native.available() then
        return false
    end
    local idx = math.floor(ViseHelpers.clamp(player_idx or 0, 0, 255))
    local ok = pcall(vise.native.call, "PLAYER::_SET_EXPLOSIVE_AMMO_CHEAT", "u32,b->", idx, enabled)
    return ok
end

function ViseHelpers.set_fire_ammo_cheat(enabled: boolean, player_idx: number?): boolean
    if not vise.native.available() then
        return false
    end
    local idx = math.floor(ViseHelpers.clamp(player_idx or 0, 0, 255))
    local ok = pcall(vise.native.call, "PLAYER::_SET_FORCE_PLAYER_CHEAT_FLAG", "u32,b->", idx, enabled)
    return ok
end

function ViseHelpers.get_item_quantity_in_pathset(
    inv_id: number,
    item_hash: number,
    pathset_hash: number
): (boolean, number)
    if not vise.native.available() or inv_id == 0 or inv_id == -1 or item_hash == 0 or pathset_hash == 0 then
        return false, 0
    end
    local ok, qty = pcall(
        vise.native.call,
        "INVENTORY::_INVENTORY_GET_ITEM_QUANTITY_IN_PATHSET",
        "i32,u32,u32->i64",
        inv_id,
        item_hash,
        pathset_hash
    )
    if not ok then
        return false, 0
    end
    return true, qty
end

function ViseHelpers.get_currency_balance(inv_id: number, pathset_hash: number?): (boolean, number)
    local bucket = pathset_hash or ViseHelpers.CURRENCY_HASHES.PATHSET_PLAYER_CURRENCY
    return ViseHelpers.get_item_quantity_in_pathset(inv_id, ViseHelpers.CURRENCY_HASHES.CURRENCY_CASH, bucket)
end


ViseHelpers.WEATHER_HASHES = {
    THUNDER = 0xB677829F,
    HAIL = 0x75A9E268,
    RAIN = 0x54A69840,
    SNOW = 0xEFB6EFF6,
    FOG = 0xD61BDE01,
    SUN = 0x47AE791A,
    WIND = 0x35369828,
}

ViseHelpers.WATER_BOUNDS = {
    BEAUFORT_AUTO = -1,
    BEAUFORT_MIN = 0,
    BEAUFORT_MAX = 12,
    DEFAULT_CALMED_WAVE_SCALER = 1.0,
    DEFAULT_HEIGHT_OFFSET = 0.0,
}

function ViseHelpers.is_night_time(): boolean
    if not vise.native.available() then
        return false
    end
    local ok, night = pcall(vise.native.call, "CLOCK::_IS_NIGHT_TIME", "->b")
    return ok and night == true
end

function ViseHelpers.get_ms_per_game_minute(): (boolean, number)
    if not vise.native.available() then
        return false, 5000
    end
    local ok, ms = pcall(vise.native.call, "CLOCK::GET_MILLISECONDS_PER_GAME_MINUTE", "->i32")
    if not ok then
        return false, 5000
    end
    return true, ms
end

function ViseHelpers.set_curr_weather_state(
    prev_hash: number,
    next_hash: number,
    blend: number?,
    freeze: boolean?
): boolean
    if not vise.native.available() then
        return false
    end
    local t = ViseHelpers.clamp(blend or 0.0, 0.0, 1.0)
    local frozen = if freeze == nil then true else freeze
    local ok = pcall(
        vise.native.call,
        "MISC::SET_CURR_WEATHER_STATE",
        "u32,u32,f32,b->",
        prev_hash,
        next_hash,
        t,
        frozen
    )
    return ok
end

function ViseHelpers.set_wind_speed(speed_mps: number): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "MISC::SET_WIND_SPEED", "f32->", speed_mps)
    return ok
end

function ViseHelpers.set_puddle_level_override(level: number): boolean
    if not vise.native.available() then
        return false
    end
    if level < 0.0 then
        local ok = pcall(vise.native.call, "MISC::_CLEAR_PUDDLE_LEVEL_OVERRIDE", "->")
        return ok
    end
    local ok = pcall(vise.native.call, "MISC::_SET_PUDDLE_LEVEL_OVERRIDE", "f32->", level)
    return ok
end

function ViseHelpers.remove_wetness(): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "MISC::_REMOVE_WETNESS", "->")
    return ok
end

function ViseHelpers.override_ocean_beaufort_scale(scale: number, immediate: boolean?): boolean
    if not vise.native.available() then
        return false
    end
    local clamped = math.floor(ViseHelpers.clamp(scale, -1, 12))
    local ok = pcall(
        vise.native.call,
        "WATER::_OVERRIDE_OCEAN_BEAUFORT_SCALE",
        "i32,b->",
        clamped,
        immediate == true
    )
    return ok
end

function ViseHelpers.set_global_water_height_offset(offset_meters: number): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "WATER::_SET_GLOBAL_WATER_HEIGHT_OFFSET", "f32->", offset_meters)
    return ok
end

function ViseHelpers.set_calmed_wave_height_scaler(scaler: number): boolean
    if not vise.native.available() or scaler <= 0.0 then
        return false
    end
    local ok = pcall(vise.native.call, "WATER::SET_CALMED_WAVE_HEIGHT_SCALER", "f32->", scaler)
    return ok
end

function ViseHelpers.reset_water_grid_centre(): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "WATER::_RESET_WATER_GRID_CENTRE", "->")
    return ok
end

function ViseHelpers.clear_water_effect_areas(): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "WATER::_CLEAR_WATER_EFFECT_AREAS", "->")
    return ok
end


ViseHelpers.PedConfigFlag = {
    DisableExitThroughWindscreen = 6,       
    KeepRelationshipGroupAfterCleanUp = 31,  
    PreventAutoShuffleToDriversSeat = 51,   
    DisableExplosionReactions = 59,         
    NoCriticalHits = 209,                   
    DrownsInWater = 211,                    
    NeverLeavesGroup = 222,                 
    InfiniteStamina = 540,                  
    DisablePlayerLockon = 724,              
}

function ViseHelpers.set_ped_config_flag(ped: string, flag_id: number, value: boolean): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local flag = math.floor(flag_id)
    if flag < 0 or flag > 1115 then
        return false
    end
    local ok = pcall(vise.native.call, "PED::SET_PED_CONFIG_FLAG", "h,i32,b->", ped, flag, value)
    return ok
end

function ViseHelpers.get_ped_config_flag(ped: string, flag_id: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local flag = math.floor(flag_id)
    if flag < 0 or flag > 1115 then
        return false
    end
    local ok, state = pcall(vise.native.call, "PED::GET_PED_CONFIG_FLAG", "h,i32->b", ped, flag)
    return ok and state == true
end

function ViseHelpers.set_seatbelt(ped: string, enabled: boolean): boolean
    return ViseHelpers.set_ped_config_flag(ped, ViseHelpers.PedConfigFlag.DisableExitThroughWindscreen, enabled)
end

function ViseHelpers.set_infinite_stamina(ped: string, enabled: boolean): boolean
    return ViseHelpers.set_ped_config_flag(ped, ViseHelpers.PedConfigFlag.InfiniteStamina, enabled)
end

function ViseHelpers.set_no_critical_hits(ped: string, enabled: boolean): boolean
    return ViseHelpers.set_ped_config_flag(ped, ViseHelpers.PedConfigFlag.NoCriticalHits, enabled)
end

function ViseHelpers.set_never_drown(ped: string, enabled: boolean): boolean
    return ViseHelpers.set_ped_config_flag(ped, ViseHelpers.PedConfigFlag.DrownsInWater, not enabled)
end

function ViseHelpers.set_no_ragdoll(ped: string, enabled: boolean): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false
    end
    local can_ragdoll = not enabled
    local ok1 = pcall(vise.native.call, "PED::SET_PED_CAN_RAGDOLL", "h,b->", ped, can_ragdoll)
    local ok2 = pcall(
        vise.native.call,
        "PED::SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT",
        "h,b->",
        ped,
        can_ragdoll
    )
    return ok1 and ok2
end


ViseHelpers.AcquaintanceType = {
    None = 0,
    Respect = 1,
    Like = 2,
    Ignore = 3,
    Dislike = 4,
    Hate = 5,
}

ViseHelpers.RELATIONSHIP_GROUPS = {
    REL_NO_RELATIONSHIP = 0x252FF97D,
    PLAYER = 0x6F0783F5,
    COP = 0xA49E591C,
    MILITARY = 0xAD7B8C13,
    LAW = 0x11CA4541,
    COMPANION = 0x880E50D5,
}

function ViseHelpers.set_vehicle_density_cap(cap: number): boolean
    if not vise.native.available() or cap < 0.0 then
        return false
    end
    local ok = pcall(vise.native.call, "VEHICLE::_SET_VEHICLE_DENSITY_MULTIPLIER_CAP", "f32->", cap)
    return ok
end

function ViseHelpers.set_vehicle_density_this_frame(mult: number): boolean
    if not vise.native.available() or mult < 0.0 then
        return false
    end
    local ok = pcall(vise.native.call, "VEHICLE::SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME", "f32->", mult)
    return ok
end

function ViseHelpers.set_random_vehicle_density_this_frame(mult: number): boolean
    if not vise.native.available() or mult < 0.0 then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "VEHICLE::SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME",
        "f32->",
        mult
    )
    return ok
end

function ViseHelpers.set_parked_vehicle_density_this_frame(mult: number): boolean
    if not vise.native.available() or mult < 0.0 then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "VEHICLE::SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME",
        "f32->",
        mult
    )
    return ok
end

function ViseHelpers.set_ped_density_this_frame(mult: number): boolean
    if not vise.native.available() or mult < 0.0 then
        return false
    end
    local ok = pcall(vise.native.call, "PED::SET_PED_DENSITY_MULTIPLIER_THIS_FRAME", "f32->", mult)
    return ok
end

function ViseHelpers.set_scenario_ped_density_this_frame(mult: number): boolean
    if not vise.native.available() then
        return false
    end
    local clamped = ViseHelpers.clamp(mult, 0.0, 1.0)
    local ok = pcall(
        vise.native.call,
        "PED::SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME",
        "f32->",
        clamped
    )
    return ok
end

function ViseHelpers.apply_ghost_town_this_frame(): boolean
    if not vise.native.available() then
        return false
    end
    local ok1 = ViseHelpers.set_vehicle_density_this_frame(0.0)
    local ok2 = pcall(
        vise.native.call,
        "VEHICLE::_SET_VEHICLE_DENSITY_MULTIPLIER_ON_ROADS_THIS_FRAME",
        "f32->",
        0.0
    )
    local ok3 = ViseHelpers.set_ped_density_this_frame(0.0)
    local ok4 = ViseHelpers.set_scenario_ped_density_this_frame(0.0)
    local ok5 = pcall(
        vise.native.call,
        "PED::_SET_WANDERING_PED_DENSITY_MULTIPLIER_THIS_FRAME",
        "f32->",
        0.0
    )
    return ok1 and ok2 and ok3 and ok4 and ok5
end

function ViseHelpers.apply_chaos_traffic_this_frame(mult: number?): boolean
    if not vise.native.available() then
        return false
    end
    local m = mult or 3.0
    if m < 0.0 then
        return false
    end
    local ok1 = ViseHelpers.set_vehicle_density_cap(m)
    local ok2 = ViseHelpers.set_vehicle_density_this_frame(m)
    local ok3 = pcall(
        vise.native.call,
        "VEHICLE::_SET_VEHICLE_DENSITY_MULTIPLIER_ON_ROADS_THIS_FRAME",
        "f32->",
        m
    )
    local ok4 = ViseHelpers.set_ped_density_this_frame(m)
    return ok1 and ok2 and ok3 and ok4
end

function ViseHelpers.clear_area(
    x: number,
    y: number,
    z: number,
    radius: number,
    clear_flags_hex: string?
): boolean
    if not vise.native.available() or radius <= 0.0 then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "MISC::CLEAR_AREA",
        "v3,f32,u64->",
        x,
        y,
        z,
        radius,
        clear_flags_hex or "0x0000000000000000"
    )
    return ok
end

function ViseHelpers.get_ped_group_index(ped: string): string?
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return nil
    end
    local ok, group = pcall(vise.native.call, "PED::GET_PED_GROUP_INDEX", "h->h", ped)
    if not ok or not vise.native.handle_valid(group) then
        return nil
    end
    return group
end

function ViseHelpers.set_ped_as_group_leader(
    ped: string,
    group: string,
    force_replace: boolean?
): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) or not vise.native.handle_valid(group) then
        return false
    end
    local force = if force_replace == nil then true else force_replace
    local ok = pcall(vise.native.call, "PED::SET_PED_AS_GROUP_LEADER", "h,h,b->", ped, group, force)
    return ok
end

function ViseHelpers.set_ped_as_group_member(ped: string, group: string): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) or not vise.native.handle_valid(group) then
        return false
    end
    local ok = pcall(vise.native.call, "PED::SET_PED_AS_GROUP_MEMBER", "h,h->", ped, group)
    return ok
end

function ViseHelpers.set_ped_never_leaves_group(ped: string, enabled: boolean): boolean
    return ViseHelpers.set_ped_config_flag(ped, ViseHelpers.PedConfigFlag.NeverLeavesGroup, enabled)
end

function ViseHelpers.set_relationship_between_groups(
    rel_type: number,
    group1_hash: number,
    group2_hash: number
): boolean
    if not vise.native.available() then
        return false
    end
    local rel = math.floor(rel_type)
    if rel < 0 or rel > 5 or group1_hash == 0 or group2_hash == 0 then
        return false
    end
    if group1_hash == ViseHelpers.RELATIONSHIP_GROUPS.REL_NO_RELATIONSHIP
        or group2_hash == ViseHelpers.RELATIONSHIP_GROUPS.REL_NO_RELATIONSHIP then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "PED::SET_RELATIONSHIP_BETWEEN_GROUPS",
        "i32,u32,u32->",
        rel,
        group1_hash,
        group2_hash
    )
    return ok
end

function ViseHelpers.set_ped_relationship_group_hash(ped: string, group_hash: number): boolean
    if not vise.native.available() or not vise.native.handle_valid(ped) or group_hash == 0 then
        return false
    end
    local ok = pcall(vise.native.call, "PED::SET_PED_RELATIONSHIP_GROUP_HASH", "h,u32->", ped, group_hash)
    return ok
end

function ViseHelpers.get_ped_relationship_group_hash(ped: string): (boolean, number)
    if not vise.native.available() or not vise.native.handle_valid(ped) then
        return false, 0
    end
    local ok, group_hash = pcall(vise.native.call, "PED::GET_PED_RELATIONSHIP_GROUP_HASH", "h->u32", ped)
    if not ok then
        return false, 0
    end
    return true, group_hash
end

if vise and vise.log then
    if not vise.native.available() then
        vise.log("vise_helpers: loaded in offline mode (model_hash64('banshee')=" .. ViseHelpers.model_hash64("banshee") .. ")")
    else
        vise.log("vise_helpers: SDK helper library ready")
    end
end

return ViseHelpers
