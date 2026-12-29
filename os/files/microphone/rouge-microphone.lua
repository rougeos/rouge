-- The microphone stays shut until the person said yes to an app (T2299; the
-- design is in os/files/microphone/README.md).
--
-- For an app in a sandbox, and nobody else:
-- - a yes: it sees the microphones and records from them;
-- - a no, or an answer that cannot be read: it sees none and records nothing;
-- - no last word yet: it sees one microphone, which gives silence. The person
--   is asked while it records, and with the yes it goes on with the real one.
-- What the computer plays, and what another program plays or records, is not
-- given, whatever the answer (D452): in place of the first an app gets silence.
-- Playing goes on in every case.
--
-- It is held in three places: what an app sees, where its recording goes, and
-- every link that there is, whoever made it. Integrity test G39.

cutils = require ("common-utils")
futils = require ("filter-utils")
lutils = require ("linking-utils")
log = Log.open_topic ("s-rouge-microphone")
service = Plugin.find ("rouge-local-call")
files = Plugin.find ("file-monitor-api")

-- Two sources that give silence (60-rouge-stand-in.conf): the microphone that
-- an app is shown, and the one in place of what the computer plays.
STAND_IN, SILENCE = "rouge-microphone-stand-in", "rouge-microphone-silence"
RUN = os.getenv ("XDG_RUNTIME_DIR") or ""
CHANGES = "/run/rouge/answers"
OWN_FILE = CHANGES .. "/" .. (RUN:match ("([^/]+)/*$") or "none") .. ".json"
ANSWERS = "/run/rouge-answers/answers"
QUESTIONS = RUN .. "/rouge-permissions/questions"
-- Seconds that the answers have to come in.
READ_TIME = 2

function call (method, parameters, is_oneway)
  local message = { method = method, parameters = Json.Object (parameters) }
  if is_oneway then message.oneway = true end
  return Json.Object (message):get_data ()
end

function after (time, action)
  Core.timeout_add (time, function () action () return false end)
end

-- Called again after 1 second, then 2, 4 and so on, at most a minute.
function later (wait, action)
  after (wait, action)
  return math.min (wait * 2, 60000)
end

-- What there is ------------------------------------------------------------

clients, nodes = {}, {}  -- each by its number, as PipeWire has it ("bound-id")
links = {}  -- a link's number: { link, number, from and to: its nodes' numbers, is_open }
takes = {}  -- the links that lead into a filter, by their numbers

-- The app's id; "" for one in a sandbox that cannot be named; nil for a program
-- outside a sandbox, and for the portal's connections (rouge-portal-connections.lua).
function app_of (client)
  if cutils.get_client_access (client.properties) ~= "flatpak" then return nil end
  local id = client:get_property ("pipewire.access.portal.app_id") or ""
  return id:match ("^[%w_.-]+$") and id or ""
end

function client_of (node)
  return clients [tonumber (node:get_property ("client.id"))]
end

-- Whose a node is, as app_of has it. One without a client is the sound server's
-- own. While its client is not known it is nobody's, who gets nothing.
function owner_of (node)
  if node:get_property ("client.id") == nil then return nil end
  local client = client_of (node)
  if client then return app_of (client) end
  return ""
end

function is_silent (node)
  local name = node:get_property ("node.name")
  -- Ours have no client: the sound server makes them itself.
  return (name == STAND_IN or name == SILENCE) and node:get_property ("client.id") == nil
end

-- The nodes of a filter have it in common. Those of an app are no part of one.
function filter_of (node)
  return owner_of (node) == nil and node:get_property ("node.link-group") or nil
end

-- A filter is what it takes: a microphone if one of its inputs has one. Where
-- they have nothing yet, its class says it, as for a device.
function is_microphone (node, depth)
  local class = node:get_property ("media.class") or ""
  if is_silent (node) or class:match ("^Audio/Sink") then return false end
  local filter = filter_of (node)
  local has_input = false
  for _, l in pairs (filter and takes or {}) do
    local from, to = nodes [l.from], nodes [l.to]
    if from and to and l.to ~= node ["bound-id"] and filter_of (to) == filter then
      has_input = true
      if (depth or 0) < 8 and is_microphone (from, (depth or 0) + 1) then return true end
    end
  end
  return not has_input and (class == "Audio/Duplex" or class:match ("^Audio/Source") ~= nil)
end

-- What the person said ----------------------------------------------------

answers = nil  -- app: "yes" or "no". Nil: not known, which is a no for all

function said (app)
  if answers == nil or app == "" then return "no" end
  return answers [app] or "open"
end

function understand (text)
  -- A reply has six levels. What has more is none.
  local depth = 0
  for bracket in text:gmatch ("[][{}]") do
    depth = depth + (bracket:match ("[[{]") and 1 or -1)
    assert (depth <= 8, "too many levels")
  end
  local reply = Json.Raw (text):parse ()
  assert (reply.error == nil, reply.error)
  assert (math.type (reply.parameters.revision) == "integer", "no revision")
  local new = {}
  for _, app in ipairs (reply.parameters.apps) do
    for _, word in ipairs (app.words) do
      if word.word == "microphone" then
        if word.state == "yes" then
          new [app.id] = "yes"
        elseif word.may_ask ~= true then
          new [app.id] = "no"
        end
      end
    end
  end
  return new
end

reading, begun = nil, 0  -- the call, and what was wanted when it began
wanted = 0   -- how often there was a reason to read
changed = 0  -- the last of them that was a change
covered = 0  -- what the last reading that counted has seen
read_wait, is_later = 1000, false

-- Everything that depends on the answers, once more: the links first, so that a
-- no ends the sound at once, and then what each program sees. No recording is
-- given a source before its app sees it.
is_behind = false
function apply (new)
  answers, is_behind = new, true
  judge_all ()
  Core.sync (function ()
    is_behind = false
    show_again ()
    rescan ()
  end)
end

function read ()
  if not reading then
    begun = wanted
    reading = service:call ("call", ANSWERS, READ_TIME)
    service:call ("say", reading, call ("com.rougeos.Answers.Read", {}))
  end
end

function heard (text)
  service:call ("leave", reading)
  reading = nil
  -- From before the last change, maybe.
  if begun < wanted then return read () end
  local ok, new = pcall (understand, text)
  if ok then
    covered, read_wait = begun, 1000
    return apply (new)
  end
  log:warning ("the person's answers cannot be read: " .. (text == "" and "no answer" or tostring (new)))
  if begun == alone_read and covered >= changed then return end
  -- No answer at all, and nothing says that one changed: what was read counts
  -- on. Everything else is a no.
  if text ~= "" or covered < changed then apply (nil) end
  if not is_later then
    is_later = true
    read_wait = later (read_wait, function () is_later = false want () end)
  end
end

function want (is_change)
  -- Without its changes no answer counts.
  if not is_watched then return end
  wanted = wanted + 1
  if is_change then
    changed = wanted
    local mine = wanted
    -- From this change on, whatever comes after it.
    after (READ_TIME * 1000, function () if covered < mine and answers then apply (nil) end end)
  end
  read ()
end

-- Watched first, then read: no change is missed between the two.
is_watched, watch_wait = false, 1000
function watch ()
  is_watched = GLib.access (CHANGES, "x") and files:call ("add-watch", CHANGES, "m")
  if is_watched then return want () end
  log:warning ("changes of the person's answers cannot be seen")
  watch_wait = later (watch_wait, watch)
end

-- A word of a change that never came would leave an app silent until the next
-- sign-in. So a new recording of an app without a yes has the answers read once
-- more: at most once a second, however many come. What is read counts as after
-- any change. One that fails changes nothing: no app can have the others shut
-- out by it.
looked_again = {}  -- a node's number
alone_read = 0  -- `wanted`, when a read was for this alone
is_resting, is_asked_again = false, false
function look_again ()
  if is_resting then
    is_asked_again = true
    return
  end
  -- A read that is under way may be from before: once more after the rest. It
  -- is not told that it is stale, or a slow service would never be heard out.
  is_resting, is_asked_again = true, reading ~= nil
  if not reading then
    alone_read = wanted + 1
    want ()
  end
  after (1000, function ()
    is_resting = false
    if is_asked_again then look_again () end
  end)
end

-- Who records -------------------------------------------------------------

-- rouge-permissions hears of each program that records from a microphone, for
-- as long as it does: it asks the person, and has the list for the sign on the
-- screen. All recordings of a program are told as one: open if one of them is.
-- One that a no refused is told once, and the service keeps it a while.
asked = {}       -- a node's number: "waiting" or "refused"
recordings = {}  -- a node's number: { state: "open" or "waiting", program }
programs = {}    -- a program's key: { key, number, state, app, name, and how many recordings each state has }
last = 0
teller, tell_wait = nil, 1000

function say (program)
  if not teller then return end
  local parameters = {}
  if program then
    parameters.use = Json.Object {
      number = program.number, word = "microphone",
      state = program.state, app = program.app, name = program.name,
    }
  end
  service:call ("say", teller, call ("com.rougeos.Permissions.Tell", parameters, true))
end

-- The one that is told already, or a new one.
function program_of (node)
  local app, client = owner_of (node), client_of (node)
  local key = app or "client " .. client ["bound-id"]
  if programs [key] then return programs [key] end
  last = last + 1
  local program = { key = key, number = last, open = 0, waiting = 0, app = app ~= "" and app or nil }
  -- What it calls itself, as short as the longest list needs it.
  if not program.app then
    program.name = (client and client:get_property ("application.name") or ""):gsub ("%c", " "):sub (1, 256)
  end
  return program
end

-- Looks at a node again, and tells what became of its program.
function look (id)
  local node, r = nodes [id], recordings [id]
  local state = node and asked [id] == "waiting" and "waiting" or nil
  for _, l in pairs (node and links or {}) do
    if l.to == id and l.is_open then state = "open" end
  end
  if state == (r and r.state) then return end
  local program = r and r.program or program_of (node)
  if r then program [r.state] = program [r.state] - 1 end
  if state then program [state] = program [state] + 1 end
  recordings [id] = state and { state = state, program = program }

  local strongest = program.open > 0 and "open" or program.waiting > 0 and "waiting" or nil
  programs [program.key] = strongest and program
  if strongest ~= program.state then
    program.state = strongest
    say (program)
  end
end

-- What a recording of an app came to: "waiting", "refused", or nil.
function ask (id, state)
  if not nodes [id] or asked [id] == state then return end
  asked [id] = state
  if state == "refused" then
    -- Under a number of its own: other recordings of the program go on.
    local program = program_of (nodes [id])
    last = last + 1
    say { number = last, state = state, app = program.app, name = program.name }
  end
  look (id)
end

function begin_telling ()
  teller = service:call ("call", QUESTIONS, 0)
  for _, program in pairs (programs) do say (program) end
  -- That is all.
  say (nil)
  -- One that holds is as good as the first.
  local mine = teller
  after (5000, function () if teller == mine then tell_wait = 1000 end end)
end

-- Every link ---------------------------------------------------------------

function events ()
  -- Not there yet at the start: then nothing is connected either.
  return Plugin.find ("standard-event-source")
end

function rescan ()
  local source = not is_behind and events ()
  if source then source:call ("schedule-rescan", "linking") end
end

-- Takes down a link that the session manager made, so that it chooses again,
-- also for a recording that asks to stay where it is.
function unlink (si, si_link)
  local flags = lutils:get_flags (si.id)
  flags.peer_id = nil
  if cutils.parseBool (si.properties ["node.dont-reconnect"]) then flags.was_handled = nil end
  si_link:remove ()
end

function take_down (l)
  local source = events ()
  local items = source and source:call ("get-object-manager", "session-item")
  local function item (id)
    return items and items:lookup { type = "SiLinkable", Constraint { "node.id", "=", tostring (id) } }
  end
  local si, other = item (l.to), item (l.from)
  local si_link = si and other and lutils.lookupLink (si.id, other.id)
  if si_link then unlink (si, si_link) else l.link:request_destroy () end
  rescan ()
end

-- `state`: of an app that has it no more.
function set_open (l, is_open, state)
  if l.is_open == is_open then return end
  l.is_open = is_open
  if is_open or state then ask (l.to, state) end
  look (l.to)
end

function is_known (node)
  return node ~= nil and (node:get_property ("client.id") == nil or client_of (node) ~= nil)
end

-- An app has links from what is silent, and with a yes from a microphone.
function judge (l)
  local from, to = nodes [l.from], nodes [l.to]
  if to and filter_of (to) then takes [l.number] = l end
  -- Again when both are known, and whose they are.
  if not is_known (from) or not is_known (to) then return set_open (l, false) end
  local app = owner_of (to)
  local is_from_microphone = is_microphone (from)
  if app == nil then
    local client = client_of (to)
    set_open (l, is_from_microphone and client ~= nil and not client:get_property ("wireplumber.daemon"))
  elseif is_silent (from) and (said (app) ~= "no" or from:get_property ("node.name") ~= STAND_IN) then
    set_open (l, false)
  elseif is_from_microphone and said (app) == "yes" then
    set_open (l, true)
  else
    set_open (l, false, is_from_microphone and (said (app) == "open" and "waiting" or "refused") or nil)
    take_down (l)
  end
end

function judge_all ()
  for _, l in pairs (links) do judge (l) end
  rescan ()
end

-- A node came or went, or its client is known now.
function judge_links_of (id)
  local is_filter = false
  for _, l in pairs (links) do
    if l.from == id or l.to == id then
      judge (l)
      is_filter = is_filter or takes [l.number] ~= nil
    end
  end
  -- What a filter takes says what it is.
  if is_filter then judge_all () end
  look (id)
end

is_client, is_node = Interest { type = "client" }, Interest { type = "node" }
graph = ObjectManager { is_client, is_node, Interest { type = "link" } }
numbers = {}  -- by the session manager's own: one that is gone has no other
graph:connect ("object-added", function (_, o)
  local id = o ["bound-id"]
  numbers [o.id] = id
  -- PipeWire gives a number out again: nothing of the one before counts.
  asked [id], wants_played [id], had_stand_in [id], looked_again [id] = nil, nil, nil, nil
  if is_client:matches (o) then
    clients [id] = o
    for number, node in pairs (nodes) do
      if tonumber (node:get_property ("client.id")) == id then
        judge_links_of (number)
        rescan ()
      end
    end
  elseif is_node:matches (o) then
    nodes [id] = o
    judge_links_of (id)
  else
    local p = o.properties
    links [id] = { link = o, number = id, from = tonumber (p ["link.output.node"]), to = tonumber (p ["link.input.node"]), is_open = false }
    judge (links [id])
    if takes [id] then judge_all () end
  end
end)
graph:connect ("object-removed", function (_, o)
  local id = numbers [o.id]
  numbers [o.id] = nil
  if is_client:matches (o) then
    clients [id] = nil
  elseif is_node:matches (o) then
    nodes [id] = nil
    judge_links_of (id)
  elseif links [id] then
    local l, was_taken = links [id], takes [id] ~= nil
    links [id], takes [id] = nil, nil
    look (l.to)
    if was_taken then judge_all () end
  end
end)
-- Before that it does not know of all that there is.
graph:connect ("installed", begin_telling)

-- What each program sees --------------------------------------------------

apps_pm = PermissionManager ()
apps_pm:set_default_permissions (Perm.RX)
-- A client's number: it asked for what the computer plays; it was shown the
-- stand-in.
wants_played, had_stand_in = {}, {}

function show_again ()
  apps_pm:update_permissions ()
  -- Twice: with PipeWire 1.6.11 the first is not enough; 1.6.12 needs one.
  apps_pm:update_permissions ()
end

-- The stand-in for as long as the answer is open, the others with a yes. A
-- device that also plays (Audio/Duplex) is seen by all.
apps_pm:add_interest_match (function (_, client, node)
  local id, name, answer = client ["bound-id"], node:get_property ("node.name"), said (app_of (client) or "")
  local is_seen = answer == "yes"
  if name == STAND_IN then
    -- A client that had it keeps it with the yes: Firefox ends its recording
    -- when the source of it goes from the list.
    if answer ~= "yes" then had_stand_in [id] = answer == "open" end
    is_seen = had_stand_in [id]
  elseif name == SILENCE then
    is_seen = wants_played [id]
  end
  return is_seen and Perm.RX or Perm.NONE
end, Interest { type = "node", Constraint { "media.class", "#", "Audio/Source*" } })
-- Of the streams, its own.
apps_pm:add_interest_match (function (_, client, node)
  return tonumber (node:get_property ("client.id")) == client ["bound-id"] and Perm.RX or Perm.NONE
end, Interest { type = "node", Constraint { "media.class", "#", "Stream/*" } })

-- Every other program sees all but what is silent.
others_pm = PermissionManager ()
others_pm:set_default_permissions (Perm.ALL)
others_pm:add_interest_match_simple (Perm.NONE, Interest {
  type = "node", Constraint { "node.name", "c", STAND_IN, SILENCE }
})

SimpleEventHook {
  name = "client/rouge-microphone",
  after = "client/find-config-access",
  before = { "client/find-flatpak-access", "client/find-snap-access", "client/find-default-access" },
  interests = {
    EventInterest { Constraint { "event.type", "=", "select-access" } },
  },
  execute = function (event)
    local client = event:get_subject ()
    if app_of (client) then
      event:set_data ("default-permissions", nil)
      event:set_data ("permission-manager", apps_pm)
    elseif event:get_data ("default-permissions") == nil and event:get_data ("permission-manager") == nil
        and client:get_property ("wireplumber.daemon") == nil then
      local access = cutils.get_client_access (client.properties)
      if access == nil or access == "default" or access == "unrestricted" then
        event:set_data ("permission-manager", others_pm)
      end
    end
  end
}:register ()

-- Where a recording goes --------------------------------------------------

-- As WirePlumber's own find-best-target, which may have come to a silent one.
function best_other (om, si, props)
  local direction = cutils.getTargetDirection (props)
  local best, highest = nil, nil
  for other in om:iterate {
    type = "SiLinkable",
    Constraint { "item.node.type", "=", "device" },
    Constraint { "item.node.direction", "=", direction },
    Constraint { "media.type", "=", "Audio" },
  } do
    local p = other.properties
    local priority = tonumber (p ["priority.session"]) or 0
    local group = p ["node.link-group"]
    if (best == nil or priority > highest) and not is_silent (other:get_associated_proxy ("node")) and not (group and futils.is_filter_smart (direction, group))
        and lutils.canLink (props, other) and lutils.haveAvailableRoutes (p)
        and lutils.checkPassthroughCompatibility (si, other) then
      best, highest = other, priority
    end
  end
  return best
end

-- After every rule that chooses, before the link is made.
SimpleEventHook {
  name = "linking/rouge-microphone",
  after = {
    "linking/find-defined-target", "linking/find-audio-group-target", "linking/find-filter-target",
    "linking/find-media-role-target", "linking/find-media-role-sink-target", "linking/find-default-target",
    "linking/find-best-target", "linking/get-filter-from-target",
  },
  before = "linking/prepare-link",
  interests = {
    EventInterest { Constraint { "event.type", "=", "select-target" } },
  },
  execute = function (event)
    local _, om, si, props, flags, target = lutils:unwrap_select_target_event (event)
    if props ["item.node.direction"] ~= "input" or props ["media.type"] ~= "Audio"
        or props ["item.node.type"] ~= "stream" then
      return
    end
    local node = si:get_associated_proxy ("node")
    local app = owner_of (node)
    if not is_known (node) or app and is_behind then
      -- It is looked at again once that is known, and its app sees what it may.
      event:stop_processing ()
      return
    end
    local is_wrong = target ~= nil and is_silent (target:get_associated_proxy ("node"))
    if app == nil then
      if is_wrong then
        flags.can_passthrough = false
        event:set_data ("target", best_other (om, si, props))
      end
      return
    end

    -- What the computer plays: asked for, or the source that stands for it.
    local is_played = cutils.parseBool (props ["stream.capture.sink"])
        or is_wrong and target:get_associated_proxy ("node"):get_property ("node.name") == SILENCE
    if is_wrong and not is_played then
      -- It means the usual one, with the filter that belongs to it.
      target = lutils.findDefaultLinkable (si)
      target = target and futils.get_filter_from_target (cutils.getTargetDirection (props), "Audio", target) or target
    end
    local answer = said (app)
    local id = node ["bound-id"]
    if answer ~= "yes" and app ~= "" and not is_played and not looked_again [id] then
      looked_again [id] = true
      look_again ()
    end
    -- What the computer plays may also be the usual one, where there is no
    -- microphone. One that names nothing asks for a microphone all the same.
    local is_real = target ~= nil and not is_played and is_microphone (target:get_associated_proxy ("node"))
    local is_waiting = answer == "open" and not is_played and (is_real or is_wrong or not flags.has_defined_target)
    ask (node ["bound-id"], is_waiting and "waiting" or is_real and answer == "no" and "refused" or nil)
    if not (is_real and answer == "yes") then
      flags.can_passthrough = false
      local name = nil
      if is_waiting then
        -- Silence: with nothing, it would end its recording.
        name = STAND_IN
      elseif not is_real and (is_played or target) then
        -- And in place of what the computer plays: an app that plays and records
        -- in one can lose both. It has to see the source to be given it.
        name = SILENCE
        local id = client_of (node) ["bound-id"]
        if not wants_played [id] then
          wants_played [id] = true
          show_again ()
        end
      end
      target = name and om:lookup { type = "SiLinkable", Constraint { "node.name", "=", name } } or nil
    end
    event:set_data ("target", target)

    -- One that asks to stay where it is leaves the silence all the same, and
    -- with nowhere to go it ends.
    local is_elsewhere = flags.peer_id and not (target and target.id == flags.peer_id)
    local peer = is_elsewhere and om:lookup {
      type = "SiLinkable", Constraint { "id", "=", flags.peer_id, type = "gobject" }
    }
    if peer and is_silent (peer:get_associated_proxy ("node")) then
      local si_link = lutils.lookupLink (si.id, peer.id)
      if si_link then unlink (si, si_link) end
    end
  end
}:register ()

-- What is silent is never the usual microphone.
SimpleEventHook {
  name = "default-nodes/rouge-microphone",
  before = {
    "default-nodes/find-selected-default-node", "default-nodes/find-best-default-node",
    "default-nodes/find-stored-default-node",
  },
  interests = {
    EventInterest { Constraint { "event.type", "=", "select-default-node" } },
  },
  execute = function (event)
    local available = event:get_data ("available-nodes")
    local kept = {}
    for _, node in ipairs (available and available:parse () or {}) do
      if node ["node.name"] ~= STAND_IN and node ["node.name"] ~= SILENCE then table.insert (kept, Json.Object (node)) end
    end
    event:set_data ("available-nodes", Json.Array (kept))
  end
}:register ()

-- Now rather than when the first client connects, as WirePlumber's own do.
for name, pm in pairs { apps = apps_pm, others = others_pm } do
  pm:activate (Features.ALL, function (_, e)
    if e then log:warning ("the " .. name .. "' permission manager does not start: " .. tostring (e)) end
  end)
end

service:connect ("heard", function (_, number, text)
  if number == reading then
    heard (text)
  elseif number == teller and text == "" then
    teller = nil
    tell_wait = later (tell_wait, begin_telling)
  end
end)
files:connect ("changed", function (_, file, other)
  if file == OWN_FILE or other == OWN_FILE then want (true) end
end)
graph:activate ()
watch ()
