-- Makes the calls that a recording asks for, and stores every answer and event, where the recorder can see them.
local red = require("red")
local count = 0
local last = { transaction_id = "none" }

local events = {
    "buffer:changed", "cursor:moved", "editor:panes_restore", "editor:ready", "editor:resize", "editor:state_restored",
    "file:external_change", "file:opened", "file:reloaded", "file:saved", "mode:changed", "search:cleared", "search:highlighted",
    "theme:changed", "timeout:callback", "viewport:changed", "window:buffer_changed", "window:closed", "window:focus_changed",
    "window:focused", "window:layout_changed", "window_bar:action:bar", "window_bar:action:other",
    "workspace_search:first_match", "filesystem:changed:1", "filesystem:changed:2",
}

local function store(name, values)
    count = count + 1
    red.storage.set(string.format("%04d %s", count, name), values)
end

local ids = 0
local numbered = {}

-- The IDs of timers and changes are random, so they get a number. The theme is long and always the same.
local function shorten(value)
    if value == nil then
        return red.json.null
    end
    if type(value) == "string" then
        return (value:gsub("%x+%-%x+%-%x+%-%x+%-%x+", function(id)
            if not numbered[id] then
                ids = ids + 1
                numbered[id] = "id " .. ids
            end
            return numbered[id]
        end))
    end
    if type(value) ~= "table" or next(value) == nil then
        return value
    end
    local short = #value > 0 and red.array() or {}
    -- The size of a folder depends on the file system.
    local hidden = { theme = true, modified = true, modified_ms = true, created_ms = true,
        length = value.directory == true, size = value.kind == "directory" }
    for key, each in pairs(value) do
        short[key] = hidden[key] and "…" or shorten(each)
    end
    return short
end

for _, name in ipairs(events) do
    red.on(name, function(_, event)
        store(name, shorten(event))
    end)
end

-- "$name" stands for a part of an earlier answer.
local function argument(value)
    if type(value) == "string" and value:sub(1, 1) == "$" then
        return last[value:sub(2)]
    end
    if type(value) == "table" then
        for key, each in pairs(value) do
            value[key] = argument(each)
        end
    end
    return value
end

red.command {
    name = "Call",
    args = { calls = "array" },
    run = function(_, args)
        for _, call in ipairs(args.calls) do
            local group, name = call[1]:match("^(%w+)%.([%w_]+)$")
            local value, err = red[group][name](table.unpack(argument(call), 2))
            last[name] = value
            if name == "set_timeout" then
                last.timer = value
            elseif type(value) == "table" then
                for key, each in pairs(value.document or value) do
                    last[key] = each
                end
            end
            store(call[1], { shorten(value), shorten(err) })
        end
    end,
}
