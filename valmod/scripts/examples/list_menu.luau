
local ListMenu = require("list_menu_helpers")

local TEXTS: { string | number } = { "Say hello", "Wave goodbye", vise.joaat("INTERACT_OPEN") }
local NAMES = { "Say hello", "Wave goodbye", "the game's INTERACT_OPEN" }
local enabled = { true, false, true }  

local function log(message: string)
    vise.log("list_menu: " .. message)
end

if not vise.native.available() then
    log("natives are not available here (offline host); nothing to do")
    return
end

local picks = 0

local function open(stay_open: boolean)
    local rows: { ListMenu.Row } = {}
    for i, text in TEXTS do
        rows[i] = { text = text, enabled = enabled[i] }
    end
    local ok, why = ListMenu.open(rows, { highlight = ListMenu.highlighted(), stay_open = stay_open })
    if not ok then
        log("no list: " .. tostring(why))
    elseif stay_open then
        log("list open; it stays open after a pick, B closes it")
    else
        log("list open; A picks a row, B closes it")
    end
end

local function toggle_highlighted()
    local row = ListMenu.highlighted()
    local ok, why = ListMenu.set_enabled(row, not enabled[row])
    if not ok then
        log("can't change row " .. row .. ": " .. tostring(why))
        return
    end
    enabled[row] = not enabled[row]
    log(string.format("row %d (%s) is %s now", row, NAMES[row], if enabled[row] then "enabled" else "greyed"))
end

log("loaded; Numpad+ = a list that closes on a pick, Numpad- = one that stays open, Numpad* = grey a row")

vise.on_tick(function(_dt: number)
    local event, row = ListMenu.update()
    if event == "picked" and row ~= nil then
        picks += 1
        log(string.format("picked row %d (%s); %d pick(s) so far", row, NAMES[row], picks))
    elseif event == "blocked" and row ~= nil then
        log(string.format("row %d (%s) is greyed: no pick", row, NAMES[row]))
    elseif event == "back" then
        log("closed with B")
    end
    if vise.input.just_pressed("ADD") then
        open(false)
    elseif vise.input.just_pressed("SUBTRACT") then
        open(true)
    elseif vise.input.just_pressed("MULTIPLY") and ListMenu.is_open() then
        toggle_highlighted()
    end
end)
