
local Prompt = require("prompt_helpers")

local AHEAD = 1.5  
local CAR_OFFSET_Z = 1.0  

if not vise.native.available() then
    vise.log("interaction_prompt: natives are not available here (offline host); nothing to do")
    return
end

type Placed = { id: number, name: string, presses: number }
local spot: Placed? = nil
local car_prompt: Placed? = nil
local car: string? = nil  
local car_check = 0

local function log(message: string)
    vise.log("interaction_prompt: " .. message)
end

local function words(name: string, presses: number): string
    if presses == 0 then
        return "SAY HELLO TO THE " .. name
    end
    return string.format("HELLO AGAIN, %s (%d)", name, presses)
end

local function made(name: string, id: number?, err: string?): Placed?
    if id == nil then
        log("no prompt " .. name .. ": " .. tostring(err))
        return nil
    end
    if err then
        log(err)
    end
    return { id = id, name = name, presses = 0 }
end

local function player_ped(): string?
    local ok, ped = pcall(vise.native.call, "PLAYER::PLAYER_PED_ID", "->h")
    return if ok and type(ped) == "string" then ped else nil
end

local function watch_car(dt: number)
    car_check += dt
    if car_check < 0.5 then
        return
    end
    car_check = 0
    local ped = player_ped()
    if ped == nil then
        return
    end
    local ok, veh = pcall(vise.native.call, "PED::GET_VEHICLE_PED_IS_USING", "h,b->h", ped, false)
    if ok and type(veh) == "string" and veh ~= string.rep("\0", 16) then
        car = veh
    end
end

local function place_spot()
    local ped = player_ped()
    if ped == nil then
        return
    end
    local ok, x, y, z = pcall(vise.native.call, "ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS", "h,v3->v3",
        ped, 0, AHEAD, 0)
    if not ok or type(x) ~= "number" or type(y) ~= "number" or type(z) ~= "number" then
        return
    end
    if spot then
        Prompt.remove(spot.id)
    end
    local id, err = Prompt.at(x, y, z, words("SPOT", 0))
    spot = made("SPOT", id, err)
end

local function place_on_car()
    local c = car
    local ok_e, exists = false, false
    if c ~= nil then
        ok_e, exists = pcall(vise.native.call, "ENTITY::DOES_ENTITY_EXIST", "h->b", c)
    end
    if c == nil or not ok_e or exists ~= true then
        log("no car yet: sit in one for a moment, then press Numpad8")
        return
    end
    if car_prompt then
        Prompt.remove(car_prompt.id)
    end
    local id, err = Prompt.on(c, words("CAR", 0), 0, 0, CAR_OFFSET_Z)
    car_prompt = made("CAR", id, err)
end

local function watch(p: Placed?): Placed?
    if p == nil then
        return nil
    end
    if not Prompt.exists(p.id) then
        log(p.name .. " prompt is gone; place it again")
        Prompt.remove(p.id)
        return nil
    end
    if Prompt.pressed(p.id) then
        p.presses += 1
        log(string.format("%s pressed (%d)", p.name, p.presses))
        Prompt.set_text(p.id, words(p.name, p.presses))
    end
    return p
end

log("loaded; Numpad7 = prompt in front of you, Numpad8 = prompt on your car, Numpad9 = remove both")

vise.on_tick(function(dt: number)
    watch_car(dt)
    if vise.input.just_pressed("NUMPAD7") then
        place_spot()
    elseif vise.input.just_pressed("NUMPAD8") then
        place_on_car()
    elseif vise.input.just_pressed("NUMPAD9") then
        local removed, why = Prompt.remove_all()
        if not removed then
            log("a prompt could not be removed yet: " .. tostring(why))
        end
        spot, car_prompt = nil, nil
    end
    spot = watch(spot)
    car_prompt = watch(car_prompt)
end)
