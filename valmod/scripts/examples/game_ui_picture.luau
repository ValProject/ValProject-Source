
local ICON = "game_ui_quadrants.png"  
local EXPECTED = "2x2"

local started = false

vise.on_tick(function(_dt)
    if started then
        return
    end
    started = true

    if type(vise.gameui) ~= "table" then
        vise.log("vise.gameui is not available in this host")
        return
    end
    if not vise.gameui.available() then
        vise.log("game ui: " .. tostring(vise.gameui.status()))
        return
    end

    local key, why = vise.gameui.picture_load(ICON, "vise_test_quadrants")
    if type(key) == "string" then
        vise.log("game ui: quadrants key " .. key .. " (expected " .. EXPECTED .. ")")
        local id, err = vise.gameui.notice("card", "VISE quadrants",
            "red green / blue white", key, 8)
        if type(id) ~= "number" then
            vise.log("game ui: card refused: " .. tostring(err))
        else
            vise.log("game ui: card posted, id " .. tostring(id))
            vise.wait(5000)
            local ok, release_err = vise.gameui.picture_release(key)
            if not ok and release_err ~= nil then
                vise.log("game ui: picture release deferred: " .. tostring(release_err))
            end
        end
        return
    end

    vise.log("game ui: picture not loaded: " .. tostring(why))
    local id, err = vise.gameui.notice("card", "VISE quadrants", "No picture in this host",
        nil, 8)
    if type(id) ~= "number" then
        vise.log("game ui: card refused: " .. tostring(err))
    end
end)
