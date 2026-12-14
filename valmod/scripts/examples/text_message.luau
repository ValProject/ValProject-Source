
local MESSAGE = 0xF26D2F0F  
local WORDS = "Meet me at the pier."

local labelled = false

local function log(message: string)
    vise.log("text_message: " .. message)
end

if not vise.native.available() then
    log("natives are not available here (offline host); nothing to do")
    return
end

local function add_message()
    local called, shown = pcall(vise.native.call, "VISE::_SET_TEXT_LABEL", "u32,str->b", MESSAGE, WORDS)
    if called and shown then
        labelled = true
    else
        log("the message keeps the game's words")
    end

    local ok, added = pcall(vise.native.call, "VISE::_ADD_TEXT_MESSAGE", "u32->b", MESSAGE)
    if not ok then
        log("this VISE can't add text messages: " .. tostring(added))
    elseif added then
        log("added; open the thread to see it")
    else
        log("not added: refused")
    end
end

log("loaded; Numpad. = add the message")

vise.on_tick(function(_dt: number)
    if vise.input.just_pressed("DECIMAL") then
        add_message()
    end
end)

vise.on_unload(function(_reason: string)
    if labelled then
        pcall(vise.native.call, "VISE::_CLEAR_TEXT_LABEL", "u32->b", MESSAGE)
    end
end)
