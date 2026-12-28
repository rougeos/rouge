-- Which output is taken by itself (T2477).
--
-- The session manager takes the output with the highest number, and a digital
-- output has a higher one than a screen. Nobody knows whether anything is
-- connected to it: such a socket cannot tell. So it comes after every other
-- real output here.
-- - Only a digital output. Built-in speakers cannot tell either, and they stay
--   before a screen.
-- - What a person chose is found before this, and stays.

cutils = require ("common-utils")
log = Log.open_topic ("s-default-nodes")

-- Below each number that the session manager gives an output, and above an
-- output that a program made up, which has none.
LAST = 100

-- What the sound server says of a socket, as "port.type".
function fact (route, name)
  local info = type (route.info) == "table" and route.info or {}
  for i = 2, #info, 2 do
    if info [i] == name then return info [i + 1] end
  end
  return nil
end

function is_unsure (node_props)
  local place, id = tonumber (node_props ["card.profile.device"]), node_props ["device.id"]
  local device = place and id and cutils.get_object_manager ("device"):lookup {
    Constraint { "bound-id", "=", id, type = "gobject" },
  }
  if not device then return false end
  for param in device:iterate_params ("Route") do
    local route = cutils.parseParam (param, "Route")
    if route and route.device == place then
      return route.available == "unknown" and fact (route, "port.type") == "spdif"
    end
  end
  return false
end

SimpleEventHook {
  name = "default-nodes/rouge-output-choice",
  after = { "default-nodes/find-selected-default-node",
            "default-nodes/find-stored-default-node" },
  before = "default-nodes/find-best-default-node",
  interests = {
    EventInterest {
      Constraint { "event.type", "=", "select-default-node" },
      Constraint { "default-node.type", "=", "audio.sink" },
    },
  },
  execute = function (event)
    local nodes = event:get_data ("available-nodes")
    nodes = nodes and nodes:parse ()
    if not nodes then return end
    local is_changed, all = false, {}
    for _, props in ipairs (nodes) do
      if is_unsure (props) then
        log:info ("a digital output comes last: " .. tostring (props ["node.name"]))
        props ["priority.session"] = tostring (LAST)
        is_changed = true
      end
      table.insert (all, Json.Object (props))
    end
    if is_changed then event:set_data ("available-nodes", Json.Array (all)) end
  end
}:register ()
