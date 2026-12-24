#!/usr/bin/env lua
-- A comment
--[[ A block
comment ]]
local M = { version = "1.0", ["key"] = 0x1F, 3.5e2, nested = { a = true } }

local function add(a, b, ...)
  local rest = { ... }
  if a == nil or not b then
    return nil, 'missing'
  elseif #rest > 0 then
    a = a + rest[1]
  else
    a = a .. "\n"
  end
  return a + b
end

function M.run(self, list)
  for index, value in ipairs(list) do
    print(index, value, self.version)
  end
  for i = 1, 10, 2 do
    while i ~= 3 do break end
  end
  repeat
    goto done
  until false
  ::done::
end

function M:method(callback)
  return callback(function(x) return x * 2 end)
end

local text = [==[
long ]] text
]==]

setmetatable(M, { __index = function(t, key) return rawget(t, key) end })
return M
