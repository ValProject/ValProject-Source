
local WorldHelpers = {}

WorldHelpers.AUTO_BEAUFORT = -1
WorldHelpers.MIN_BEAUFORT = 0
WorldHelpers.MAX_BEAUFORT = 12

WorldHelpers.MIN_TIME_SCALE = 0.05
WorldHelpers.MAX_TIME_SCALE = 1.0
WorldHelpers.DEFAULT_TIME_SCALE = 1.0

export type WeatherPreset = {
    key: string,
    label: string,
    category: string,
}

WorldHelpers.WEATHER_PRESETS = {
    { key = "sun", label = "Sun", category = "clear" },
    { key = "sunny", label = "Sunny", category = "clear" },
    { key = "clear", label = "Clear", category = "clear" },
    { key = "extrasunny", label = "Extra Sunny", category = "clear" },
    { key = "clouds", label = "Clouds", category = "cloudy" },
    { key = "cloudy", label = "Cloudy", category = "cloudy" },
    { key = "overcast", label = "Overcast", category = "cloudy" },
    { key = "drizzle", label = "Drizzle", category = "wet" },
    { key = "rain", label = "Rain", category = "wet" },
    { key = "hail", label = "Hail", category = "storm" },
    { key = "thunder", label = "Thunder", category = "storm" },
    { key = "thunderstorm", label = "Thunderstorm", category = "storm" },
    { key = "hurricane", label = "Hurricane", category = "storm" },
    { key = "wind", label = "Wind", category = "wind" },
    { key = "fog", label = "Fog", category = "haze" },
    { key = "foggy", label = "Foggy", category = "haze" },
    { key = "misty", label = "Misty", category = "haze" },
    { key = "smog", label = "Smog", category = "haze" },
    { key = "snow", label = "Snow", category = "cold" },
} :: { WeatherPreset }

WorldHelpers.WEATHER_NAMES = {
    "sun",
    "sunny",
    "clear",
    "extrasunny",
    "clouds",
    "cloudy",
    "overcast",
    "drizzle",
    "rain",
    "hail",
    "thunder",
    "thunderstorm",
    "hurricane",
    "wind",
    "fog",
    "foggy",
    "misty",
    "smog",
    "snow",
} :: { string }

local WEATHER_BY_KEY: { [string]: WeatherPreset } = {}
for _, preset in ipairs(WorldHelpers.WEATHER_PRESETS) do
    WEATHER_BY_KEY[preset.key] = preset
end

local BEAUFORT_LABELS: { [number]: string } = {
    [-1] = "Auto",
    [0] = "0 Glassy Calm",
    [1] = "1 Light Air",
    [2] = "2 Light Breeze",
    [3] = "3 Gentle",
    [4] = "4 Moderate",
    [5] = "5 Fresh",
    [6] = "6 Strong",
    [7] = "7 Near Gale",
    [8] = "8 Gale",
    [9] = "9 Strong Gale",
    [10] = "10 Storm",
    [11] = "11 Violent",
    [12] = "12 Hurricane",
}

local function clamp(v: number, lo: number, hi: number): number
    if v ~= v then
        return lo
    end
    if v < lo then
        return lo
    end
    if v > hi then
        return hi
    end
    return v
end

local function clamp_int(v: number, lo: number, hi: number): number
    return math.floor(clamp(v, lo, hi) + 0.5)
end


function WorldHelpers.clamp_beaufort(scale: number): number
    if scale ~= scale or scale < 0 then
        return WorldHelpers.AUTO_BEAUFORT
    end
    return clamp_int(scale, WorldHelpers.MIN_BEAUFORT, WorldHelpers.MAX_BEAUFORT)
end

function WorldHelpers.clamp_time_scale(scale: number): number
    if scale ~= scale then
        return WorldHelpers.DEFAULT_TIME_SCALE
    end
    return clamp(scale, WorldHelpers.MIN_TIME_SCALE, WorldHelpers.MAX_TIME_SCALE)
end

function WorldHelpers.get_weather_preset(name: string): WeatherPreset?
    if type(name) ~= "string" then
        return nil
    end
    return WEATHER_BY_KEY[string.lower(name)]
end

function WorldHelpers.weather_label(name: string): string
    local preset = WorldHelpers.get_weather_preset(name)
    if preset ~= nil then
        return preset.label
    end
    if type(name) == "string" and #name > 0 then
        return name
    end
    return "Unknown"
end

function WorldHelpers.beaufort_label(scale: number): string
    local safe = WorldHelpers.clamp_beaufort(scale)
    return BEAUFORT_LABELS[safe] or "Auto"
end

function WorldHelpers.format_clock(
    hours: number,
    minutes: number,
    seconds: number?,
    use_12h: boolean?
): string
    local h = clamp_int(hours or 0, 0, 23)
    local m = clamp_int(minutes or 0, 0, 59)
    if use_12h == true then
        local suffix = if h >= 12 then "PM" else "AM"
        local h12 = h % 12
        if h12 == 0 then
            h12 = 12
        end
        if seconds ~= nil then
            local s = clamp_int(seconds, 0, 59)
            return string.format("%02d:%02d:%02d %s", h12, m, s, suffix)
        end
        return string.format("%02d:%02d %s", h12, m, suffix)
    end
    if seconds ~= nil then
        local s = clamp_int(seconds, 0, 59)
        return string.format("%02d:%02d:%02d", h, m, s)
    end
    return string.format("%02d:%02d", h, m)
end

function WorldHelpers.format_time_scale(scale: number): string
    return string.format("%.2fx", WorldHelpers.clamp_time_scale(scale))
end


function WorldHelpers.get_clock(): (boolean, number, number, number)
    if not vise.native.available() then
        return false, 12, 0, 0
    end
    local ok_h, h = pcall(vise.native.call, "CLOCK::GET_CLOCK_HOURS", "->i32")
    local ok_m, m = pcall(vise.native.call, "CLOCK::GET_CLOCK_MINUTES", "->i32")
    local ok_s, s = pcall(vise.native.call, "CLOCK::GET_CLOCK_SECONDS", "->i32")
    if not ok_h or type(h) ~= "number" then
        return false, 12, 0, 0
    end
    local safe_h = clamp_int(h, 0, 23)
    local safe_m = if ok_m and type(m) == "number" then clamp_int(m, 0, 59) else 0
    local safe_s = if ok_s and type(s) == "number" then clamp_int(s, 0, 59) else 0
    return true, safe_h, safe_m, safe_s
end

function WorldHelpers.set_clock(
    hours: number,
    minutes: number?,
    seconds: number?,
    immediate: boolean?
): boolean
    if not vise.native.available() then
        return false
    end
    local safe_h = clamp_int(hours, 0, 23)
    local safe_m = clamp_int(minutes or 0, 0, 59)
    local safe_s = clamp_int(seconds or 0, 0, 59)
    local snap = if immediate == nil then true else (immediate == true)
    local ok = pcall(
        vise.native.call,
        "CLOCK::SET_CLOCK_TIME",
        "i32,i32,i32,b->",
        safe_h,
        safe_m,
        safe_s,
        snap
    )
    return ok
end

function WorldHelpers.pause_clock(paused: boolean): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "CLOCK::PAUSE_CLOCK", "b->", paused == true)
    return ok
end

function WorldHelpers.is_clock_paused(): (boolean, boolean)
    if not vise.native.available() then
        return false, false
    end
    local ok, paused = pcall(vise.native.call, "CLOCK::_IS_CLOCK_PAUSED", "->b")
    if not ok then
        return false, false
    end
    return true, paused == true
end


local function resolve_weather_hash(weather_or_hash: any): number?
    if type(weather_or_hash) == "number" then
        return weather_or_hash
    end
    if type(weather_or_hash) == "string" and #weather_or_hash > 0 then
        return vise.joaat(string.lower(weather_or_hash))
    end
    return nil
end

function WorldHelpers.set_weather(
    weather: string | number,
    frozen: boolean?,
    next_weather: (string | number)?,
    blend: number?
): boolean
    if not vise.native.available() then
        return false
    end
    local prev_hash = resolve_weather_hash(weather)
    if prev_hash == nil then
        return false
    end
    local next_hash = if next_weather ~= nil then resolve_weather_hash(next_weather) else prev_hash
    if next_hash == nil then
        next_hash = prev_hash
    end
    local safe_blend = clamp(blend or 0.0, 0.0, 1.0)
    local freeze_flag = if frozen == nil then true else (frozen == true)
    local ok = pcall(
        vise.native.call,
        "MISC::SET_CURR_WEATHER_STATE",
        "u32,u32,f32,b->",
        prev_hash,
        next_hash,
        safe_blend,
        freeze_flag
    )
    return ok
end

function WorldHelpers.transition_weather(
    weather: string | number,
    transition_sec: number?,
    persist: boolean?
): boolean
    if not vise.native.available() then
        return false
    end
    local weather_hash = resolve_weather_hash(weather)
    if weather_hash == nil then
        return false
    end
    local sec = clamp(transition_sec or 4.0, 0.0, 60.0)
    local immediate = sec <= 0.0
    local keep = persist == true
    local ok = pcall(
        vise.native.call,
        "MISC::SET_WEATHER_TYPE",
        "u32,b,b,b,f32,b,b->",
        weather_hash,
        immediate,
        keep,
        not immediate,
        sec,
        false,
        false
    )
    return ok
end

function WorldHelpers.reset_weather(): boolean
    if not vise.native.available() then
        return false
    end
    local ok1 = pcall(vise.native.call, "MISC::CLEAR_OVERRIDE_WEATHER", "->")
    local ok2 = pcall(vise.native.call, "MISC::CLEAR_WEATHER_TYPE_PERSIST", "->")
    local ok3 = pcall(vise.native.call, "MISC::_SET_WEATHER_TYPE_FROZEN", "b->", false)
    return ok1 or ok2 or ok3
end

function WorldHelpers.trigger_lightning(): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(vise.native.call, "MISC::FORCE_LIGHTNING_FLASH", "->")
    return ok
end


function WorldHelpers.set_ocean_beaufort(scale: number, enabled: boolean?): boolean
    if not vise.native.available() then
        return false
    end
    if enabled == false or scale ~= scale or scale < 0 then
        return WorldHelpers.reset_ocean_beaufort()
    end
    local safe_scale = clamp_int(scale, WorldHelpers.MIN_BEAUFORT, WorldHelpers.MAX_BEAUFORT)
    local ok = pcall(
        vise.native.call,
        "WATER::_OVERRIDE_OCEAN_BEAUFORT_SCALE",
        "i32,b->",
        safe_scale,
        true
    )
    return ok
end

function WorldHelpers.reset_ocean_beaufort(): boolean
    if not vise.native.available() then
        return false
    end
    local ok = pcall(
        vise.native.call,
        "WATER::_OVERRIDE_OCEAN_BEAUFORT_SCALE",
        "i32,b->",
        WorldHelpers.AUTO_BEAUFORT,
        false
    )
    return ok
end


function WorldHelpers.set_time_scale(scale: number): (boolean, number)
    local clamped = WorldHelpers.clamp_time_scale(scale)
    if not vise.native.available() then
        return false, clamped
    end
    local ok = pcall(vise.native.call, "MISC::SET_TIME_SCALE", "f32->", clamped)
    return ok, clamped
end

function WorldHelpers.reset_time_scale(): boolean
    local ok = WorldHelpers.set_time_scale(WorldHelpers.DEFAULT_TIME_SCALE)
    return ok
end

return WorldHelpers
