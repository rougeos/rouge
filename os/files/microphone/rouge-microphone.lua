-- The microphone stays shut until the person said yes to an app (T2299; the
-- design is in os/files/microphone/README.md).
--
-- For an app in a sandbox, and nobody else:
-- - a yes: it sees the microphones and records from them;
-- - a no, or an answer that cannot be read: it sees none and records nothing;
-- - no last word yet: it sees one microphone, which gives silence. The person
--   is asked while it records, and with the yes it goes on with the real one.
-- What the computer plays, and what another program plays or records, is not
-- given, whatever the answer (D452). Playing goes on in every case.
-- Integrity test G34.

cutils = require ("common-utils")
futils = require ("filter-utils")
lutils = require ("linking-utils")
log = Log.open_topic ("s-rouge-microphone")
service = Plugin.find ("rouge-local-call")
files = Plugin.find ("file-monitor-api")

STAND_IN = "rouge-microphone-stand-in"
RUN = os.getenv ("XDG_RUNTIME_DIR")
CHANGES = "/run/rouge/answers"
OWN_FILE = CHANGES .. "/" .. RUN:match ("([^/]+)/*$") .. ".json"
ANSWERS = "/run/rouge-answers/answers"
QUESTIONS = RUN .. "/rouge-permissions/questions"
-- Seconds that the answers have to come in.
READ_TIME = 2

function call (method, parameters, is_oneway)
  local message = { method = method, parameters = Json.Object (parameters) }
  if is_oneway then message.oneway = true end
  return Json.Object (message):get_data ()
end

-- Called again after 1 second, then 2, 4 and so on, at most a minute.
function later (wait, action)
  Core.timeout_add (wait, function () action () return false end)
  return math.min (wait * 2, 60000)
end

-- The app's id; "" for one in a sandbox that cannot be named; nil for a program
-- outside a sandbox, and for the portal's connections (rouge-portal-connections.lua).
function app_of (client)
  if client == nil then return "" end
  if cutils.get_client_access (client.properties) ~= "flatpak" then return nil end
  local id = client:get_property ("pipewire.access.portal.app_id") or ""
  return id:match ("^[%w_.-]+$") and id or ""
end

clients_om = ObjectManager { Interest { type = "client" } }
clients_om:activate ()

function client_of (node)
  local id = node:get_property ("client.id")
  return id and clients_om:lookup { Constraint { "bound-id", "=", id, type = "gobject" } }
end

-- What the person said ----------------------------------------------------

answers = nil  -- app: "yes" or "no". Nil: not known, which is a no for all

function said (app)
  if answers == nil or app == "" then return "no" end
  return answers [app] or "open"
end

function understand (text)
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

reading, again = nil, false
is_new = false  -- a change was told of since the last reading that counted
read_wait, is_later = 1000, false

function read ()
  again = reading ~= nil
  if not reading then
    reading = service:call ("call", ANSWERS, READ_TIME)
    service:call ("say", reading, call ("com.rougeos.Answers.Read", {}))
  end
end

function heard (text)
  service:call ("leave", reading)
  reading = nil
  if again then return read () end
  local ok, new = pcall (understand, text)
  if ok then
    answers, is_new, read_wait = new, false, 1000
  else
    -- No answer at all, and nothing says that one changed: what was read
    -- counts on. Everything else is a no.
    if text ~= "" or is_new then answers = nil end
    log:warning ("the person's answers cannot be read: " .. (text == "" and "no answer" or tostring (new)))
    if not is_later then
      is_later = true
      read_wait = later (read_wait, function () is_later = false read () end)
    end
  end
  apps_pm:update_permissions ()
  -- Twice: with PipeWire 1.6.11 the first is not enough; 1.6.12 needs one.
  apps_pm:update_permissions ()
  -- Not there yet at the start: then nothing is connected either.
  local events = Plugin.find ("standard-event-source")
  if events then events:call ("schedule-rescan", "linking") end
end

-- Who records -------------------------------------------------------------

-- rouge-permissions hears of each recording from a microphone, as long as it
-- lasts: it asks the person, and has the list for the sign on the screen.
recordings = {}  -- a node's id: { state, app or nil, name }
teller, tell_wait = nil, 1000

function say (id)
  local parameters = {}
  if id then
    local r = recordings [id]
    local use = { number = id, word = "microphone" }
    if r then
      use.state, use.app = r.state, r.app
      use.name = r.name:sub (1, 512)
    end
    parameters.use = Json.Object (use)
  end
  service:call ("say", teller, call ("com.rougeos.Permissions.Tell", parameters, true))
end

-- open, waiting or refused; nil: it ended, or is none of the microphone.
function tell (node, state, app)
  local id = node.id
  local was = recordings [id]
  if state == (was and was.state) then return end
  local client = state and client_of (node)
  recordings [id] = state and {
    state = state,
    app = app ~= "" and app or nil,
    name = client and client:get_property ("application.name") or "",
  }
  if teller then say (id) end
end

function begin_telling ()
  teller = service:call ("call", QUESTIONS, 0)
  for id in pairs (recordings) do say (id) end
  -- That is all.
  say (nil)
end

streams_om = ObjectManager {
  Interest { type = "node", Constraint { "media.class", "=", "Stream/Input/Audio" } }
}
streams_om:connect ("object-removed", function (_, node) tell (node, nil) end)
streams_om:activate ()

-- A program outside a sandbox may be connected by hand, so for those the
-- connection itself counts.
nodes_om = ObjectManager { Interest { type = "node" } }
nodes_om:activate ()
links = {}  -- a link's id: the node that records
links_om = ObjectManager { Interest { type = "link" } }
links_om:connect ("object-added", function (_, link)
  local function node (key)
    return nodes_om:lookup { Constraint { "bound-id", "=", link.properties [key], type = "gobject" } }
  end
  local from, to = node ("link.output.node"), node ("link.input.node")
  local client = to and client_of (to)
  if client and app_of (client) == nil and not client:get_property ("wireplumber.daemon") and is_microphone (from) then
    links [link.id] = to
    tell (to, "open")
  end
end)
links_om:connect ("object-removed", function (_, link)
  local node = links [link.id]
  links [link.id] = nil
  for _, other in pairs (links) do
    if other == node then return end
  end
  if node then tell (node, nil) end
end)
links_om:activate ()

-- What each program sees --------------------------------------------------

apps_pm = PermissionManager ()
apps_pm:set_default_permissions (Perm.RX)
apps_pm:add_interest_match (function (_, client, node)
  local answer = said (app_of (client) or "")
  local is_shown = answer == "yes"
  if node:get_property ("node.name") == STAND_IN then is_shown = answer ~= "no" end
  return is_shown and Perm.RX or Perm.NONE
end, Interest { type = "node", Constraint { "media.class", "#", "Audio/Source*" } })
apps_pm:add_interest_match (function (_, client, _)
  return said (app_of (client) or "") == "yes" and Perm.RX or Perm.NONE
end, Interest { type = "node", Constraint { "media.class", "=", "Audio/Duplex" } })
-- Of the streams, its own.
apps_pm:add_interest_match (function (_, client, node)
  local app = app_of (client)
  return app ~= "" and app_of (client_of (node)) == app and Perm.RX or Perm.NONE
end, Interest { type = "node", Constraint { "media.class", "#", "Stream/*" } })

-- Every other program sees all but the stand-in.
others_pm = PermissionManager ()
others_pm:set_default_permissions (Perm.ALL)
others_pm:add_interest_match_simple (Perm.NONE, Interest {
  type = "node", Constraint { "node.name", "=", STAND_IN }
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

function is_stand_in (target)
  return target ~= nil and target.properties ["node.name"] == STAND_IN
end

function is_microphone (target)
  if target == nil or is_stand_in (target) then return false end
  local class = target.properties ["media.class"] or ""
  return class == "Audio/Duplex" or class:match ("^Audio/Source") ~= nil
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
    local app = app_of (client_of (node))
    if app == nil then
      if is_stand_in (target) then event:set_data ("target", nil) end
      return
    end

    if is_stand_in (target) then
      -- It means the usual one, with the filter that belongs to it.
      target = lutils.findDefaultLinkable (si)
      target = target and futils.get_filter_from_target (cutils.getTargetDirection (props), "Audio", target) or target
    end
    local answer = said (app)
    -- Not what the computer plays, which may be the usual one where there is
    -- no microphone.
    local is_wanted = is_microphone (target) and not cutils.parseBool (props ["stream.capture.sink"])
    if answer == "yes" and is_wanted then
      event:set_data ("target", target)
      tell (node, "open", app)
      return
    end
    -- Silence for one that waits, and for one that wants what the computer
    -- plays: with nothing, an app would end its recording.
    flags.can_passthrough = false
    event:set_data ("target", answer ~= "no" and om:lookup {
      type = "SiLinkable", Constraint { "node.name", "=", STAND_IN }
    } or nil)
    tell (node, is_wanted and (answer == "open" and "waiting" or "refused") or nil, app)
  end
}:register ()

-- The stand-in is never the usual microphone.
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
    local nodes = event:get_data ("available-nodes")
    local kept = {}
    for _, node in ipairs (nodes and nodes:parse () or {}) do
      if node ["node.name"] ~= STAND_IN then table.insert (kept, Json.Object (node)) end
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
-- Watched first, then read: no change is missed between the two.
files:connect ("changed", function (_, file, other)
  if file == OWN_FILE or other == OWN_FILE then
    is_new = is_new or GLib.access (OWN_FILE, "f")
    read ()
  end
end)
if not files:call ("add-watch", CHANGES, "m") then
  log:warning ("changes of the person's answers are not seen")
end
read ()
begin_telling ()
