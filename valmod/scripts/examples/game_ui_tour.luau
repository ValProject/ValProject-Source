
local GameUI = require("game_ui")

local LABEL = "INTERACT_OPEN"
local active = false
local prompt: GameUI.PromptHandle? = nil
local blip_id: number? = nil

local function log(message: string)
    vise.log("game_ui_tour: " .. message)
end

local function player_position(): (number?, number?, number?)
    local ok, ped = pcall(vise.native.call, "PLAYER::PLAYER_PED_ID", "->h")
    if not ok or type(ped) ~= "string" then
        return nil, nil, nil
    end
    local ok_pos, x, y, z = pcall(vise.native.call, "ENTITY::GET_ENTITY_COORDS", "h,b->v3", ped, true)
    if not ok_pos or type(x) ~= "number" or type(y) ~= "number" or type(z) ~= "number" then
        return nil, nil, nil
    end
    return x, y, z
end

local function stop()
    active = false
    if prompt ~= nil then
        prompt:remove()
        prompt = nil
    end
    if blip_id ~= nil then
        GameUI.remove_blip(blip_id)
        blip_id = nil
    end
    GameUI.clear_label(LABEL)
    GameUI.close_all()
    log("demo off")
end

local function start()
    local x, y, z = player_position()
    if x == nil then
        log("no player position; is the game in play?")
        return
    end
    active = true

    local asked, ask_err = GameUI.ask({
        title = "GAME UI TOUR",
        body = "Pick a demo action. The greyed row cannot be picked.",
        seconds = 8,
        options = {
            "Say hello",
            { text = "Greyed choice", enabled = false },
            "Nothing",
        },
        on_select = function(index: number, label: string | number)
            GameUI.hint("GAME UI TOUR", string.format("Picked row %d: %s", index, tostring(label)))
        end,
        on_cancel = function()
            GameUI.hint("GAME UI TOUR", "Menu closed with B.")
        end,
    })
    if not asked then
        log("ask: " .. tostring(ask_err))
    end

    local made_prompt, prompt_err = GameUI.prompt_at(x, y, z + 1.2, "DEMO PROMPT", function(_handle)
        GameUI.hint("GAME UI TOUR", "The interaction prompt was pressed.")
    end)
    if made_prompt == nil then
        log("prompt: " .. tostring(prompt_err))
    else
        prompt = made_prompt
    end

    local id, blip_err = GameUI.blip({ coords = { x = x, y = y, z = z } })
    if id == nil then
        log("blip: " .. tostring(blip_err))
    else
        blip_id = id
    end

    local labeled, label_err = GameUI.set_label(LABEL, "DEMO OPEN")
    if not labeled then
        log("label: " .. tostring(label_err))
    end
    log("demo on; F7 removes it")
end

if not vise.native.available() then
    log("natives unavailable (offline host); the facade loads and update is a no-op")
end

vise.on_tick(function(_dt: number)
    GameUI.update()  
    if not vise.native.available() then
        return
    end
    if vise.input.just_pressed("F7") then
        if active then
            stop()
        else
            start()
        end
    end
end)
