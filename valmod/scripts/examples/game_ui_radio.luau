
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

    local picture, picture_err = vise.gameui.picture_load("game_ui_quadrants.png",
        "vise_radio_tile")
    if type(picture) ~= "string" then
        vise.log("radio: no tile picture: " .. tostring(picture_err))
    end

    local id, err = vise.gameui.radio.station_add("VISE RADIO", picture)
    if type(id) ~= "number" then
        vise.log("radio: station refused: " .. tostring(err))
        return
    end
    vise.log("radio: station added, id " .. tostring(id))

    if type(picture) == "string" then
        local ok, tile_err = vise.gameui.radio.tile_set(id, picture)
        if not ok then
            vise.log("radio: tile refused: " .. tostring(tile_err))
        end
    end

    vise.wait(5000)
    local removed, remove_err = vise.gameui.radio.station_remove(id)
    if removed then
        vise.log("radio: station removed")
    else
        vise.log("radio: remove deferred: " .. tostring(remove_err))
    end
end)
