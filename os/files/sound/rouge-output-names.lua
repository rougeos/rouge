-- The names of outputs and inputs, as a person knows them (T2477).
--
-- The session manager puts a name together from the card's chip and a word for
-- the profile. Its monitor for sound cards calls `give` when it is about to
-- make one (patches/0001), and here is the short name. Whatever fails, the
-- name stays as it was.
-- - A screen has its own name, and so has what is connected by USB.
-- - A socket of the computer is called by its kind. An output with several
--   sockets has a name that is true for all of them.
-- - Two that would read the same get a number.
-- The kind and the number are kept beside the name, for who shows it in
-- another language. A name without a kind is the thing's own.

local cutils = require ("common-utils")
local module = {}

local KIND, NUMBER = "rouge.sound.kind", "rouge.sound.number"
local TEXTS = {
  ["headphones"] = "Headphones",
  ["line-out"] = "Line Out",
  ["speakers"] = "Speakers",
  ["digital-output"] = "Digital Output",
  ["digital-input"] = "Digital Input",
  ["microphone"] = "Microphone",
  ["headset-microphone"] = "Headset Microphone",
  ["line-in"] = "Line In",
  ["screen"] = "Screen",
  ["built-in"] = "Built-in Audio",
}
-- By what the sound server calls a socket ("port.type").
local OUTPUTS = { headphones = "headphones", headset = "headphones", line = "line-out", speaker = "speakers", spdif = "digital-output", hdmi = "screen" }
local INPUTS = { mic = "microphone", headset = "headset-microphone", line = "line-in", spdif = "digital-input" }

local given = {} -- the name of each output and input that there is, by its identifier

local function text (value)
  value = type (value) == "string" and value:gsub ("[%c:]", " "):gsub ("^%s+", ""):gsub ("%s+$", "") or ""
  return value ~= "" and value or nil
end

local function facts (route)
  local all, info = {}, type (route.info) == "table" and route.info or {}
  for i = 2, #info, 2 do all [info [i]] = info [i + 1] end
  return all
end

-- The sockets that sound of this output can go to, or that this input can come from.
local function sockets (device, place)
  local all = {}
  for param in device:iterate_params ("EnumRoute") do
    local route = cutils.parseParam (param, "EnumRoute")
    for _, one in ipairs (route and type (route.devices) == "table" and route.devices or {}) do
      if one == place then table.insert (all, facts (route)) end
    end
  end
  return all
end

local function kind_of (all, is_input)
  local kinds = is_input and INPUTS or OUTPUTS
  -- A card that tells of no socket: the microphones in the lid are one.
  if #all == 0 then return is_input and "microphone" or "built-in" end
  local kind = kinds [all [1] ["port.type"]]
  for _, socket in ipairs (all) do
    if kinds [socket ["port.type"]] ~= kind then return "built-in" end
  end
  return kind or "built-in"
end

local function name_of (device, place, node)
  local card = device.properties
  local bus = card ["device.bus"]
  if bus ~= nil and bus ~= "pci" and bus ~= "platform" then return text (card ["device.description"]), nil end
  local all = sockets (device, place)
  local kind = kind_of (all, node ["api.alsa.pcm.stream"] == "capture")
  if kind ~= "screen" then return TEXTS [kind], kind end
  local own = text (all [1] ["device.product.name"]) or text (node ["alsa.name"])
  if own and not own:find ("HDMI") then return own, nil end
  return TEXTS.screen, kind
end

-- `there` has the identifiers of the outputs and inputs that there are.
function module.give (device, place, node, there)
  pcall (function ()
    local profile = node ["device.profile.name"]
    -- For who sets up each channel by hand: every one of them under its own name.
    if not profile or profile:find ("^pro%-") then return end
    local name, kind = name_of (device, place, node)
    if not name then return end
    local me, is_input, taken = node ["node.name"], node ["api.alsa.pcm.stream"] == "capture", {}
    for id, one in pairs (given) do
      if id == me or not there [id] then given [id] = nil
      elseif one.is_input == is_input and one.name == name then taken [one.number] = true end
    end
    local number = 1
    while taken [number] do number = number + 1 end
    given [me] = { name = name, number = number, is_input = is_input }
    node [KIND] = kind
    node [NUMBER] = number > 1 and tostring (number) or nil
    node ["node.description"] = number > 1 and name .. " " .. number or name
  end)
end

return module
