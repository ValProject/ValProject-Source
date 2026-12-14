
local ListMenu = {}

ListMenu.MAX_ROWS = 12
ListMenu.MAX_WORDS = 255
ListMenu.LABEL_POOL = {
    "INTERACT_DEFUSE", "INTERACT_THREATEN", "INTERACT_INTIMIDATE", "INTERACT_LOOT",
    "INTERACT_ROB", "INTERACT_INSPECT", "INTERACT_SEARCH", "INTERACT_SELL",
    "INTERACT_GIVE", "INTERACT_HELP", "INTERACT_BUY", "INTERACT_DRINK",
}

export type RowSpec = {
    text: string | number,
    enabled: boolean?,
}
export type Row = string | number | RowSpec
export type Options = {
    highlight: number?,
    stay_open: boolean?,
    x: number?,
    y: number?,
    z: number?,
}

local PLAYER_CONTROL = 0
local UP = vise.joaat("INPUT_GAME_MENU_UP")
local DOWN = vise.joaat("INPUT_GAME_MENU_DOWN")
local ACCEPT = vise.joaat("INPUT_GAME_MENU_ACCEPT")
local CANCEL = vise.joaat("INPUT_GAME_MENU_CANCEL")
local NO_TEXT = "0x" .. string.rep("0", 16)  

local QUIET_AFTER_PRESS = 15
local QUIET_AFTER_OPEN = 5
local QUIET_AFTER_PICK = 10

local is_open = false
local row_count = 0
local highlight = 0  
local stays_open = false
local enabled: { boolean } = {}  
local sync_in = -1  
local lent: { number } = {}  
local cleaned_up = false

local function is_finite_number(v: unknown): boolean
    return type(v) == "number" and v == v and v ~= math.huge and v ~= -math.huge
end

local function is_u32(v: unknown): boolean
    if not is_finite_number(v) then
        return false
    end
    local n = v :: number
    return n >= 0 and n <= 0xFFFFFFFF and n == math.floor(n)
end

local function words_error(words: string): string?
    if #words == 0 then
        return "words are empty"
    end
    if #words > ListMenu.MAX_WORDS then
        return string.format("words are %d bytes; at most %d", #words, ListMenu.MAX_WORDS)
    end
    if string.find(words, "%c") then
        return "words have a control character"
    end
    return nil
end

local function words_buffer(words: string): buffer
    local b = buffer.create(#words + 1)  
    buffer.writestring(b, 0, words)
    return b
end

local function give_labels_back()
    for _, label in lent do
        pcall(vise.native.call, "VISE::_CLEAR_TEXT_LABEL", "u32->b", label)
    end
    table.clear(lent)
end

local function clean_up_once()
    if cleaned_up or not vise.native.available() then
        return
    end
    cleaned_up = true
    for _, name in ListMenu.LABEL_POOL do
        if type(name) == "string" then
            if not pcall(vise.native.call, "VISE::_CLEAR_TEXT_LABEL", "u32->b", vise.joaat(name)) then
                return  
            end
        end
    end
end

local function set_highlight(row: number)
    pcall(vise.native.call, "HUD::_SET_ENTITY_LIST_MENU_HIGHLIGHT", "i32->", row)
end

local function just_pressed(action: number): boolean
    local ok, pressed = pcall(vise.native.call, "PAD::IS_CONTROL_JUST_PRESSED", "i32,u32->b", PLAYER_CONTROL,
        action)
    return ok and pressed == true
end

local function abandon(why: string): (boolean, string?)
    pcall(vise.native.call, "TASK::_TASK_CLEAR_LIST_MENU_ITEMS", "->")
    give_labels_back()
    return false, why
end

function ListMenu.close()
    if is_open then
        pcall(vise.native.call, "HUD::_CLOSE_LIST_MENU", "->")
        is_open = false
        sync_in = -1
    end
    give_labels_back()
end

function ListMenu.open(rows: { Row }, options: Options?): (boolean, string?)
    clean_up_once()
    if type(rows) ~= "table" then
        return false, "rows is not a table"
    end
    if options ~= nil and type(options) ~= "table" then
        return false, "options is not a table"
    end
    local opts: Options = options or {}
    local count = #rows
    if count == 0 then
        return false, "no rows"
    end
    if count > ListMenu.MAX_ROWS then
        return false, string.format("%d rows; at most %d", count, ListMenu.MAX_ROWS)
    end
    local first = if opts.highlight == nil then 1 else opts.highlight
    if type(first) ~= "number" or first < 1 or first > count or first ~= math.floor(first) then
        return false, "highlight is not one of the rows"
    end
    if opts.stay_open ~= nil and type(opts.stay_open) ~= "boolean" then
        return false, "stay_open is not true or false"
    end
    local ox: unknown = if opts.x == nil then 0 else opts.x
    local oy: unknown = if opts.y == nil then 0 else opts.y
    local oz: unknown = if opts.z == nil then 0 else opts.z
    if not is_finite_number(ox) or not is_finite_number(oy) or not is_finite_number(oz) then
        return false, "position is not three finite numbers"
    end
    local x, y, z = ox :: number, oy :: number, oz :: number
    local used_labels: { [number]: boolean } = {}
    local texts: { string | number } = {}
    local states: { boolean } = {}
    for i = 1, count do
        local row: unknown = rows[i]
        local text: unknown = row
        local state: unknown = true
        if type(row) == "table" then
            text = (row :: { text: unknown, enabled: unknown }).text
            if (row :: { text: unknown, enabled: unknown }).enabled ~= nil then
                state = (row :: { text: unknown, enabled: unknown }).enabled
            end
        end
        if type(state) ~= "boolean" then
            return false, string.format("row %d: enabled is not true or false", i)
        end
        if type(text) == "number" then
            if not is_u32(text) then
                return false, string.format("row %d: label is not a valid u32 hash", i)
            end
            used_labels[text] = true
            texts[i] = text
        elseif type(text) == "string" then
            local bad = words_error(text)
            if bad then
                return false, string.format("row %d: %s", i, bad)
            end
            texts[i] = text
        else
            return false, string.format("row %d is neither words nor a label", i)
        end
        states[i] = state
    end
    if not vise.native.available() then
        return false, "natives are not available here"
    end

    ListMenu.close()

    local labels: { number } = {}
    local pool_index = 1
    for i = 1, count do
        local text = texts[i]
        if type(text) == "number" then
            labels[i] = text
        else
            local words = text
            local label: number? = nil
            while label == nil and pool_index <= #ListMenu.LABEL_POOL do
                local pool_name: unknown = ListMenu.LABEL_POOL[pool_index]
                pool_index += 1
                if type(pool_name) == "string" then
                    local candidate = vise.joaat(pool_name)
                    if not used_labels[candidate] then
                        local ok, shown = pcall(vise.native.call, "VISE::_SET_TEXT_LABEL", "u32,buf->b", candidate,
                            words_buffer(words))
                        if not ok then
                            return abandon("this VISE can't set text labels: " .. tostring(shown))
                        end
                        if shown == true then
                            used_labels[candidate] = true
                            table.insert(lent, candidate)
                            label = candidate
                        end
                    end
                end
            end
            if label == nil then
                return abandon(string.format("no label left in ListMenu.LABEL_POOL for row %d", i))
            end
            labels[i] = label
        end
    end

    local cleared, clear_err = pcall(vise.native.call, "TASK::_TASK_CLEAR_LIST_MENU_ITEMS", "->")
    if not cleared then
        return abandon(tostring(clear_err))
    end
    for i = 1, count do
        local label = labels[i]
        local ok, text = pcall(vise.native.call, "HUD::_CREATE_LOCALIZED_TEXT", "i32,u32,u64->u64", 0, label, 0)
        if not ok then
            return abandon(string.format("row %d: %s", i, tostring(text)))
        end
        if type(text) ~= "string" or text == NO_TEXT then
            return abandon(string.format("row %d: the game made no text", i))
        end
        local inserted, insert_err = pcall(vise.native.call, "HUD::_INSERT_LIST_MENU_ITEM", "u64,b,b,b,i32->", text,
            true, states[i], true, -1)
        if not inserted then
            return abandon(string.format("row %d: %s", i, tostring(insert_err)))
        end
    end
    set_highlight(first - 1)
    local opened, open_err = pcall(vise.native.call, "HUD::_OPEN_LIST_MENU_AT_COORDS", "v3,f32,i32->", x, y, z, 0, 0)
    if not opened then
        return abandon(tostring(open_err))
    end
    is_open = true
    row_count = count
    highlight = first - 1
    stays_open = opts.stay_open == true
    enabled = states
    sync_in = QUIET_AFTER_OPEN
    return true, nil
end

function ListMenu.update(): (string?, number?)
    clean_up_once()
    if not is_open or row_count <= 0 then
        return nil, nil
    end
    if just_pressed(UP) then
        highlight = (highlight - 1) % row_count  
        sync_in = QUIET_AFTER_PRESS
    elseif just_pressed(DOWN) then
        highlight = (highlight + 1) % row_count
        sync_in = QUIET_AFTER_PRESS
    end
    local event: string? = nil
    local row = highlight + 1
    if just_pressed(ACCEPT) then
        if enabled[row] == false then
            event = "blocked"  
            sync_in = QUIET_AFTER_PICK  
        elseif stays_open then
            event = "picked"
            sync_in = QUIET_AFTER_PICK
        else
            event = "picked"
            ListMenu.close()
        end
    elseif just_pressed(CANCEL) then
        event = "back"
        ListMenu.close()
    end
    if is_open and sync_in > 0 then
        sync_in -= 1
        if sync_in == 0 then
            sync_in = -1
            set_highlight(highlight)
        end
    end
    if event == nil then
        return nil, nil
    end
    return event, row
end

function ListMenu.set_enabled(row: number, on: boolean): (boolean, string?)
    if not is_open then
        return false, "the list is not open"
    end
    if type(row) ~= "number" or row < 1 or row > row_count or row ~= math.floor(row) then
        return false, string.format("row %s is not one of the rows", tostring(row))
    end
    if type(on) ~= "boolean" then
        return false, "enabled is not true or false"
    end
    local ok, err = pcall(vise.native.call, "HUD::_UPDATE_LIST_MENU_ITEM_STATE", "b,i32->", on, row - 1)
    if not ok then
        return false, tostring(err)
    end
    enabled[row] = on
    return true, nil
end

function ListMenu.is_enabled(row: number): boolean
    return enabled[row] == true
end

function ListMenu.is_open(): boolean
    return is_open
end

function ListMenu.highlighted(): number
    return highlight + 1
end

return ListMenu
