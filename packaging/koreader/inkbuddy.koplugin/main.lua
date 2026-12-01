local Device = require("device")
local InfoMessage = require("ui/widget/infomessage")
local UIManager = require("ui/uimanager")
local WidgetContainer = require("ui/widget/container/widgetcontainer")
local _ = require("gettext")

local InkBuddy = WidgetContainer:extend{
    name = "inkbuddy",
    is_doc_only = false,
}

local DEFAULT_BIN = "/mnt/onboard/.adds/alpine/inkbuddy"
local DATA_DIR = "/mnt/onboard/.adds/alpine"

local function file_exists(path)
    local f = io.open(path, "rb")
    if f then
        f:close()
        return true
    end
    return false
end

function InkBuddy:init()
    self.ui.menu:registerToMainMenu(self)
end

function InkBuddy:addToMainMenu(menu_items)
    menu_items.inkbuddy = {
        text = _("InkBuddy 墨捏牛"),
        sorting_hint = "tools",
        callback = function()
            self:launch()
        end,
    }
end

function InkBuddy:findBinary()
    if self.path then
        local local_bin = self.path .. "/bin/inkbuddy"
        if file_exists(local_bin) then
            return local_bin
        end
    end
    if file_exists(DEFAULT_BIN) then
        return DEFAULT_BIN
    end
    return nil
end

function InkBuddy:launch()
    local bin_path = self:findBinary()
    if not bin_path then
        UIManager:show(InfoMessage:new{
            text = _("未找到 inkbuddy 本体程序。\n请将 inkbuddy 放入：\n/mnt/onboard/.adds/alpine/inkbuddy\n或插件目录下的 bin/inkbuddy"),
        })
        return
    end

    -- Wait 50ms so KOReader closes the menu before InkBuddy takes over /dev/fb0
    UIManager:scheduleIn(0.05, function()
        local screen = Device.screen
        local orig_rota = nil
        pcall(function()
            if screen and screen.getRotationMode and screen.setRotationMode then
                orig_rota = screen:getRotationMode()
                if orig_rota ~= 0 then
                    screen:setRotationMode(0)
                end
            end
        end)

        local escaped_bin = bin_path:gsub("'", "'\\''")
        local cmd = string.format(
            "mkdir -p '%s' && cp -pf '%s' /tmp/inkbuddy && chmod 755 /tmp/inkbuddy && /tmp/inkbuddy; rm -f /tmp/inkbuddy",
            DATA_DIR,
            escaped_bin
        )
        os.execute(cmd)

        pcall(function()
            if orig_rota and orig_rota ~= 0 and screen and screen.setRotationMode then
                screen:setRotationMode(orig_rota)
            end
        end)

        UIManager:setDirty("all", "full")
        UIManager:forceRePaint()
    end)
end

return InkBuddy
