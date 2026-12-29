-- G39's other part (microphone-guest.py): the microphone's rule itself, with
-- made-up events. What the session manager has is made up here: clients, nodes,
-- links, the two services, and the time. Its Json and its libraries are the real
-- ones.
--
-- microphone-guest.py puts the rule before this, as `function rule (_ENV)`, and
-- SOCKET, and runs it in a session manager of its own. A line for each case:
-- its name, a tab, and "ok" or what was there instead.

local real, serial = _ENV, 0
local MIC, SPEAKER, APP, OUTSIDE = 11, 12, 21, 22  -- numbers that PipeWire gave

local function thing (number, properties)
  serial = serial + 1
  local o = { ["bound-id"] = number, id = serial, properties = setmetatable (properties, { __index = {
    get_boolean = function (p, k) return p [k] == "true" end } }) }
  function o:get_property (k) return self.properties [k] end
  function o:request_destroy () self.is_asked_to_go = true end
  function o:remove () self.is_asked_to_go = true end
  return o
end

local function fits (o, interest)
  if interest.type and interest.type ~= o.type then return false end
  for _, c in ipairs (interest) do
    local v = c.type == "gobject" and o [c [1]] or c.type ~= "gobject" and o.properties [c [1]] or nil
    local how, want = c [2], tostring (c [3])
    v = v ~= nil and tostring (v) or nil
    if how == "=" and v ~= want then return false end
    if how == "#" and not (v and v:match ("^" .. want:gsub ("%*", ".*") .. "$")) then return false end
  end
  return true
end

-- A session manager with nothing in it but the rule, a microphone and speakers.
local function world (answers)
  local w = { now = 0, timers = {}, calls = {}, told = {}, items = {}, objects = {}, hooks = {}, answers = answers or {}, revision = 1, talks = true, file = true }
  local on, flags, pms = {}, {}, {}
  local function say (what, ...) for _, f in ipairs (on [what] or {}) do f (nil, ...) end end
  local function heard_by (what) return function (_, signal, f) local k = what .. signal on [k] = on [k] or {} table.insert (on [k], f) end end

  local service = { connect = heard_by "service ", call = function (_, method, a, b)
    if method == "call" then
      table.insert (w.calls, a)
      local n = #w.calls
      -- One that has an end, and is not answered.
      if b > 0 then
        table.insert (w.timers, { w.now + b * 1000, function () if w.calls [n] ~= "over" then w.calls [n] = "over" say ("service heard", n, "") end end })
      end
      return n
    elseif method == "say" and w.calls [a] and w.calls [a]:match ("permissions") then
      local use = Json.Raw (b):parse ().parameters.use
      table.insert (w.told, use and (use.state or "ended") .. " " .. (use.app or use.name) or "all")
    end
  end }
  local files = { connect = heard_by "files ", call = function () return true end }
  local source = { call = function (_, method, what)
    if method == "schedule-rescan" then w.is_due = true end
    return method == "get-object-manager" and { lookup = function (_, i) for _, o in ipairs (w.items) do if fits (o, i) then return o end end end } or nil
  end }

  local function pm ()
    local p = { rules = {}, clients = {}, sees = {} }
    function p:set_default_permissions () end
    function p:activate () end
    function p:add_interest_match (f, interest) table.insert (self.rules, { f, interest }) end
    function p:add_interest_match_simple () end
    function p:update_permissions ()
      self.sees = {}
      for _, client in pairs (self.clients) do
        for _, node in pairs (w.objects) do
          for _, r in ipairs (self.rules) do
            if node.type == "node" and fits (node, r [2]) and r [1] (self, client, node) ~= Perm.NONE then
              self.sees [client ["bound-id"] .. " " .. node ["bound-id"]] = true
            end
          end
        end
      end
    end
    table.insert (pms, p)
    return p
  end

  local lutils = setmetatable ({}, { __index = real.require ("linking-utils") })
  function lutils:get_flags (id) flags [id] = flags [id] or {} return flags [id] end
  function lutils:unwrap_select_target_event (e) return source, source:call ("get-object-manager"), e.si, e.si.properties, self:get_flags (e.si.id), e.data.target end
  function lutils.lookupLink () return nil end
  function lutils.findDefaultLinkable () return w.usual end
  local futils = { is_filter_smart = function () return false end, get_filter_from_target = function () return nil end }

  local env = setmetatable ({
    require = function (name) return ({ ["linking-utils"] = lutils, ["filter-utils"] = futils }) [name] or real.require (name) end,
    Plugin = { find = function (name) return ({ ["rouge-local-call"] = service, ["file-monitor-api"] = files, ["standard-event-source"] = source }) [name] end },
    GLib = { access = function (path) return path:match ("%.json$") == nil or w.file end },
    Core = { timeout_add = function (ms, f) table.insert (w.timers, { w.now + ms, f }) end, sync = function (f) table.insert (w.timers, { w.now, f }) end },
    Constraint = function (c) return c end, EventInterest = function (i) return i end,
    Interest = function (i) function i:matches (o) return fits (o, self) end return i end,
    ObjectManager = function () return { connect = heard_by "graph ", activate = function () end } end,
    PermissionManager = pm,
    SimpleEventHook = function (h) return { register = function () w.hooks [h.name] = h.execute end } end,
  }, { __index = real })
  rule (env)
  w.own_file = env.OWN_FILE

  -- What happens, one thing at a time.
  function w.client (number, app) return w.come ("client", thing (number, { ["pipewire.access"] = app and "flatpak" or "default",
    ["pipewire.access.portal.app_id"] = app, ["application.name"] = not app and "outside" or nil })) end
  function w.node (number, class, client, more)
    local p = { ["media.class"] = class, ["client.id"] = client and tostring (client), ["node.name"] = "node-" .. number }
    for k, v in pairs (more or {}) do p [k] = v end
    return w.come ("node", thing (number, p))
  end
  function w.link (number, from, to) return w.come ("link", thing (number, { ["link.output.node"] = tostring (from), ["link.input.node"] = tostring (to) })) end
  function w.come (type, o)
    o.type = type
    w.objects [o ["bound-id"]] = o
    say ("graph object-added", o)
    return o
  end
  function w.go (o)
    if w.objects [o ["bound-id"]] == o then w.objects [o ["bound-id"]] = nil end
    say ("graph object-removed", o)
  end
  function w.pass (ms)
    local stop = w.now + ms
    repeat
      local first = nil
      for i, t in ipairs (w.timers) do if t [1] <= stop and (not first or t [1] < w.timers [first] [1]) then first = i end end
      if first then
        local t = table.remove (w.timers, first)
        w.now = math.max (w.now, t [1])
        t [2] ()
      end
    until not first
    w.now = stop
  end
  function w.hear (number, text) w.calls [number] = "over" say ("service heard", number, text) end
  -- The answers' service: replies to what it is asked, if somebody asks.
  function w.reply (text)
    local apps = {}
    for app, state in pairs (w.answers) do
      table.insert (apps, Json.Object { id = app, words = Json.Array { Json.Object { word = "microphone", state = state, may_ask = state == "unanswered" } } })
    end
    text = text or Json.Object { parameters = Json.Object { revision = w.revision, apps = Json.Array (apps) } }:get_data ()
    for n, path in pairs (w.calls) do
      if path:match ("rouge%-answers") then w.hear (n, text) return true end
    end
  end
  function w.change (app, state)
    if app then w.answers [app] = state end
    w.revision = w.revision + 1
    say ("files changed", w.own_file, nil, "changed")
    -- One that was under way is stale then, and is asked again.
    if w.talks then while w.reply () do end end
  end
  function w.connect (client, is_again)
    local data = {}
    w.hooks ["client/rouge-microphone"] { get_subject = function () return client end, get_data = function (_, k) return data [k] end, set_data = function (_, k, v) data [k] = v end }
    if data ["permission-manager"] then data ["permission-manager"].clients [client ["bound-id"]] = client data ["permission-manager"]:update_permissions () end
    return function (node) return data ["permission-manager"].sees [client ["bound-id"] .. " " .. node ["bound-id"]] == true end
  end
  -- The session manager's own item for a node, and where a recording goes.
  function w.item (node, more)
    local p = { ["node.id"] = tostring (node ["bound-id"]), ["node.name"] = node.properties ["node.name"], ["media.type"] = "Audio", ["item.node.type"] = "stream", ["item.node.direction"] = "input" }
    for k, v in pairs (more or {}) do p [k] = v end
    local si = thing (0, p)
    si.type, si.get_associated_proxy = "SiLinkable", function () return node end
    table.insert (w.items, si)
    return si
  end
  function w.choose (si, target, is_named)
    local e = { si = si, data = { target = target } }
    function e:set_data (k, v) self.data [k] = v end
    function e:stop_processing () self.is_stopped = true end
    lutils:get_flags (si.id).has_defined_target = is_named or false
    w.hooks ["linking/rouge-microphone"] (e)
    return e.is_stopped and "later" or e.data.target and e.data.target.properties ["node.name"] or "nothing"
  end
  function w.said (from) return table.concat (w.told, ", ", from or 1) end

  w.reply ()
  w.pass (0)
  say ("graph installed")
  w.stand_in, w.silence = w.node (1, "Audio/Source/Virtual", nil, { ["node.name"] = "rouge-microphone-stand-in" }), w.node (2, "Audio/Source/Virtual", nil, { ["node.name"] = "rouge-microphone-silence" })
  w.mic, w.speaker = w.node (MIC, "Audio/Source"), w.node (SPEAKER, "Audio/Sink")
  for _, n in ipairs { w.stand_in, w.silence, w.mic, w.speaker } do w.item (n, { ["item.node.type"] = "device" }) end
  w.items_of = { mic = w.items [3], speaker = w.items [4], stand_in = w.items [1] }
  w.usual = w.items_of.mic
  w.told = {}
  return w
end

local IN = "Stream/Input/Audio"
local cases = {}
local function case (name, f) table.insert (cases, { name, f }) end
local function is (what, got, want) if got ~= want then error (("%s: %s, not %s"):format (what, tostring (got), tostring (want)), 0) end end

for _, order in ipairs { "the filter's node after its link", "what it takes after its link" } do
  case ("a filter that takes what is played gives an app none of it: " .. order, function ()
    local w = world { ["a.b.C"] = "yes" }
    w.client (APP, "a.b.C")
    w.node (31, IN, APP)
    w.node (33, "Audio/Source/Virtual", nil, { ["node.link-group"] = "g" })
    local takes = function () w.node (32, IN, nil, { ["node.link-group"] = "g" }) end
    if order:match ("^what") then w.go (w.speaker) takes () end
    w.link (41, SPEAKER, 32)
    local l = w.link (42, 33, 31)
    if order:match ("^what") then w.node (SPEAKER, "Audio/Sink") else takes () end
    is ("the link to the app is taken down", l.is_asked_to_go, true)
  end)
end

case ("a filter whose microphone goes before its link gives an app nothing that is played", function ()
  local w = world { ["a.b.C"] = "yes" }
  w.client (APP, "a.b.C")
  w.node (31, IN, APP)
  local takes_mic = w.node (32, IN, nil, { ["node.link-group"] = "g" })
  w.node (34, IN, nil, { ["node.link-group"] = "g" })
  w.node (33, "Audio/Source/Virtual", nil, { ["node.link-group"] = "g" })
  w.link (41, MIC, 32)
  w.link (43, SPEAKER, 34)
  local l = w.link (42, 33, 31)
  is ("the link while it has a microphone is taken down", l.is_asked_to_go, nil)
  w.go (takes_mic)
  is ("and after that", l.is_asked_to_go, true)
end)

case ("an app's own recording is no part of a filter", function ()
  local w = world { ["a.b.C"] = "yes" }
  w.client (APP, "a.b.C")
  w.node (32, IN, nil, { ["node.link-group"] = "g" })
  w.node (33, "Audio/Source/Virtual", nil, { ["node.link-group"] = "g" })
  w.link (41, SPEAKER, 32)
  w.link (42, MIC, w.node (31, IN, APP, { ["node.link-group"] = "g" }) ["bound-id"])
  is ("told of its recording", w.said (), "open a.b.C")
  is ("a link from the filter to the app is taken down", w.link (43, 33, w.node (34, IN, APP) ["bound-id"]).is_asked_to_go, true)
end)

case ("after a no nothing stays on the silent microphone", function ()
  local w = world { ["a.b.C"] = "unanswered" }
  w.client (APP, "a.b.C")
  local node = w.node (31, IN, APP)
  is ("without an answer it goes to", w.choose (w.item (node), w.items_of.mic), "rouge-microphone-stand-in")
  local l = w.link (41, 1, 31)
  is ("the link is taken down without an answer", l.is_asked_to_go, nil)
  w.change ("a.b.C", "no")
  is ("and with a no", l.is_asked_to_go, true)
end)

case ("with a no the sound ends first, and then each program's list is made again", function ()
  local w = world { ["a.b.C"] = "yes" }
  local sees = w.connect (w.client (APP, "a.b.C"))
  w.node (31, IN, APP)
  local l = w.link (41, MIC, 31)
  w.is_due = false
  w.change ("a.b.C", "no")
  is ("the link is taken down", l.is_asked_to_go, true)
  is ("it still sees the microphone", sees (w.mic), true)
  is ("where recordings go is chosen again", w.is_due, false)
  w.pass (0)
  is ("and then it sees the microphone", sees (w.mic), false)
  is ("and then it is chosen again", w.is_due, true)
end)

case ("a recording that begins between a yes and its app's list waits for the list", function ()
  local w = world { ["a.b.C"] = "unanswered" }
  w.connect (w.client (APP, "a.b.C"))
  w.client (OUTSIDE)
  w.is_due = false
  w.change ("a.b.C", "yes")
  local si, other = w.item (w.node (31, IN, APP)), w.item (w.node (32, IN, OUTSIDE))
  is ("before the list it goes to", w.choose (si, w.items_of.mic), "later")
  is ("a program outside a sandbox goes to", w.choose (other, w.items_of.mic), "node-" .. MIC)
  w.pass (0)
  is ("where recordings go is chosen again", w.is_due, true)
  is ("after the list it goes to", w.choose (si, w.items_of.mic), "node-" .. MIC)
end)

case ("a program outside a sandbox whose client comes last keeps its recording, and is told", function ()
  local w = world {}
  w.node (31, IN, OUTSIDE)
  local l = w.link (41, MIC, 31)
  is ("its link is taken down", l.is_asked_to_go, nil)
  w.client (OUTSIDE)
  is ("and then", l.is_asked_to_go, nil)
  is ("told", w.said (), "open outside")
end)

case ("an app without a yes whose client comes last keeps none", function ()
  local w = world { ["a.b.C"] = "no" }
  w.node (31, IN, APP)
  local l = w.link (41, MIC, 31)
  w.client (APP, "a.b.C")
  is ("its link is taken down", l.is_asked_to_go, true)
end)

case ("a number that PipeWire gives out again has nothing of the one before", function ()
  local w = world { ["a.b.C"] = "unanswered", ["x.y.Z"] = "yes" }
  local first = w.client (APP, "a.b.C")
  local sees = w.connect (first)
  is ("an app without an answer sees the silent microphone", sees (w.stand_in), true)
  -- Of a node that is gone already, or never came.
  local gone = thing (31, { ["client.id"] = tostring (APP), ["node.name"] = "node-31" })
  w.choose (w.item (gone), w.items_of.mic)
  w.go (first)
  sees = w.connect (w.client (APP, "x.y.Z"))
  is ("a new connection with a yes sees it", sees (w.stand_in), false)
  w.node (31, "Stream/Output/Audio", APP)
  is ("told of an app that only plays", w.said (), "")
end)

case ("nor of a connection that was gone before the rule knew it", function ()
  local w = world { ["a.b.C"] = "unanswered", ["x.y.Z"] = "yes" }
  w.connect (thing (APP, { ["pipewire.access"] = "flatpak", ["pipewire.access.portal.app_id"] = "a.b.C" }))
  local sees = w.connect (w.client (APP, "x.y.Z"))
  is ("a new connection with a yes sees the silent microphone", sees (w.stand_in), false)
end)

case ("a connection sees its own streams, whatever is known of it", function ()
  local w = world {}
  local client = thing (APP, { ["pipewire.access"] = "flatpak", ["pipewire.access.portal.app_id"] = "a.b.C" })
  local own, other = w.node (31, IN, APP), w.node (32, IN, OUTSIDE)
  local sees = w.connect (client)
  is ("its own", sees (own), true)
  is ("another's", sees (other), false)
end)

for how, is_there in pairs { ["is another"] = true, goes = false } do
  case ("the answers' file " .. how .. ", and nobody says why: shut within two seconds", function ()
    local w = world { ["a.b.C"] = "yes" }
    w.client (APP, "a.b.C")
    w.node (31, IN, APP)
    local l = w.link (41, MIC, 31)
    w.talks, w.file = false, is_there
    w.change ()
    w.pass (1900)
    is ("taken down before", l.is_asked_to_go, nil)
    w.pass (200)
    is ("and then", l.is_asked_to_go, true)
  end)
end

case ("one that waits is not told so any more once it has a yes, also where it gets no microphone", function ()
  local w = world { ["a.b.C"] = "unanswered" }
  w.client (APP, "a.b.C")
  local si = w.item (w.node (31, IN, APP))
  w.choose (si, w.items_of.mic)
  is ("told", w.said (), "waiting a.b.C")
  w.change ("a.b.C", "yes")
  w.pass (0)
  w.choose (si, w.items_of.mic)
  is ("then", w.said (2), "ended a.b.C")
end)

case ("each recording that a no refuses is told once, and never again", function ()
  local w = world { ["a.b.C"] = "no" }
  w.client (APP, "a.b.C")
  local first, second = w.item (w.node (31, IN, APP)), w.item (w.node (32, IN, APP))
  for _ = 1, 3 do w.choose (first, w.items_of.mic) end
  is ("told of the first", w.said (), "refused a.b.C")
  w.choose (second, w.items_of.mic)
  is ("and of the second", w.said (2), "refused a.b.C")
  -- rouge-permissions begins anew.
  for n, path in pairs (w.calls) do
    if path:match ("permissions") then w.hear (n, "") end
  end
  w.told = {}
  w.pass (70000)
  is ("told to a service that begins anew", w.said (), "all")
end)

case ("where a recording goes that asks for what is played, or for a microphone that the computer has not", function ()
  local w = world { ["a.b.C"] = "unanswered" }
  w.connect (w.client (APP, "a.b.C"))
  local plays = w.item (w.node (31, IN, APP), { ["stream.capture.sink"] = "true" })
  is ("what is played, no answer", w.choose (plays, w.items_of.speaker, true), "rouge-microphone-silence")
  is ("told", w.said (), "")
  -- No microphone: the usual source is then what the speakers play.
  w.usual = w.items_of.speaker
  local si = w.item (w.node (32, IN, APP))
  is ("the usual one, no answer", w.choose (si, w.items_of.speaker), "rouge-microphone-stand-in")
  is ("told", w.said (), "waiting a.b.C")
  w.change ("a.b.C", "yes")
  w.pass (0)
  is ("the usual one, a yes", w.choose (si, w.items_of.speaker), "rouge-microphone-silence")
end)

case ("a yes that no word came of counts at the app's next recording, read at most once a second", function ()
  local w = world { ["a.b.C"] = "unanswered" }
  w.client (APP, "a.b.C")
  local first, second = w.item (w.node (31, IN, APP)), w.item (w.node (32, IN, APP))
  local before = #w.calls
  local function reads () return #w.calls - before end
  w.answers ["a.b.C"] = "yes"  -- and nothing says so
  is ("before the read it goes to", w.choose (first, w.items_of.mic), "rouge-microphone-stand-in")
  is ("reads", reads (), 1)
  w.reply ()
  w.pass (0)
  is ("after it, to", w.choose (first, w.items_of.mic), "node-" .. MIC)
  is ("an app with its yes costs no read", reads (), 1)
  w.answers ["a.b.C"] = "no"
  w.change ()
  w.pass (0)
  before = #w.calls
  w.choose (second, w.items_of.mic)
  is ("within the same second", reads (), 0)
  w.pass (1000)
  is ("after it", reads (), 1)
end)

case ("a read for a recording alone that fails changes nothing for the others", function ()
  local w = world { ["a.b.C"] = "yes" }
  w.client (APP, "a.b.C")
  w.client (OUTSIDE, "a.b.D")
  w.node (31, IN, APP)
  local l = w.link (41, MIC, 31)
  w.choose (w.item (w.node (32, IN, OUTSIDE)), w.items_of.mic)
  is ("there was a read", w.reply ('{"error":"com.rougeos.Answers.Failed","parameters":{}}'), true)
  w.pass (70000)
  is ("the link of the app with a yes is taken down", l.is_asked_to_go, nil)
end)

case ("what is no reply is a no", function ()
  local w = world { ["a.b.C"] = "yes" }
  w.client (APP, "a.b.C")
  w.node (31, IN, APP)
  local l = w.link (41, MIC, 31)
  w.talks = false
  w.change ()
  for i, text in ipairs { "", "x", "[]", "{}", '{"parameters":[]}', '{"parameters":{"revision":1,"apps":[1]}}' } do
    l.is_asked_to_go = nil
    while not w.reply (text) do w.pass (100) end
    is ("text " .. i .. " is a no", l.is_asked_to_go, true)
  end
end)

for levels, is_no in pairs { [8] = false, [9] = true } do
  case (is_no and "a reply with too many levels is not taken" or "one with as many as may be is", function ()
    local w = world { ["a.b.C"] = "yes" }
    w.client (APP, "a.b.C")
    w.node (31, IN, APP)
    local l = w.link (41, MIC, 31)
    w.talks = false
    w.change ()
    w.reply (('{"more":%s%s,"parameters":{"revision":2,"apps":[{"id":"a.b.C","words":[{"word":"microphone","state":"yes","may_ask":false}]}]}}'):format (
      ("["):rep (levels - 1), ("]"):rep (levels - 1)))
    is ("the link is taken down", l.is_asked_to_go or false, is_no)
  end)
end

for _, c in ipairs (cases) do
  local ok, e = pcall (c [2])
  print (c [1] .. "\t" .. (ok and "ok" or tostring (e)))
end

-- And the plugin: of what a service says, the empty messages are left out. A
-- second call says that all is done.
local service, heard = Plugin.find ("rouge-local-call"), {}
service:connect ("heard", function (_, number, text)
  if number > 1 then return end
  table.insert (heard, text)
  if text ~= "" then return end
  print ("a service's empty messages are left out\t" .. (table.concat (heard, ",") == "one,two," and "ok" or table.concat (heard, ",")))
  print ("cases\t" .. #cases + 1)
  service:call ("call", SOCKET, 10)
end)
service:call ("call", SOCKET, 10)
