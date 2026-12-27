-- What a connection may see that the portal's front end made for an app (T2057).
--
-- What the front end set for such a connection stands, and nothing widens it
-- later.
-- - A picture's sees the picture that it was given.
-- - A camera's: the front end leaves the cameras to the session manager. It
--   sees them while the person allows them to this app, with the two things it
--   needs to read one.
-- The front end's own connections are left as they are.
-- Integrity test G32.

log = Log.open_topic ("s-client")
store = Plugin.find ("portal-permissionstore")

function cameras_allowed (app)
  local entry = store and store:call ("lookup", "devices", "camera")
  for id, words in pairs (entry or {}) do
    if id == app then
      for _, word in pairs (words) do
        if word == "yes" then return true end
      end
    end
  end
  return false
end

camera_manager = PermissionManager ()
camera_manager:set_default_permissions ("-")
camera_manager:set_core_permissions ("rwx")
-- To make the stream that it reads with.
camera_manager:add_interest_match_simple (Perm.R, Interest {
  type = "factory",
  Constraint { "factory.type.name", "=", "PipeWire:Interface:ClientNode" },
})
camera_manager:add_interest_match (
  function (_, client, _)
    local app = client:get_property ("pipewire.access.portal.app_id")
    return cameras_allowed (app) and Perm.RX or Perm.NONE
  end,
  Interest {
    type = "node",
    Constraint { "media.role", "=", "Camera" },
    Constraint { "media.class", "=", "Video/Source" },
  })

if store then
  store:connect ("changed", function (_, table, id)
    if table == "devices" and id == "camera" then
      camera_manager:update_permissions ()
      -- Twice: with PipeWire 1.6.11 the first is not enough; 1.6.12 needs one.
      camera_manager:update_permissions ()
    end
  end)
end

SimpleEventHook {
  name = "client/rouge-portal-connections",
  after = { "client/find-config-access", "client/find-default-access" },
  before = "client/apply-access",
  interests = {
    EventInterest { Constraint { "event.type", "=", "select-access" } },
  },
  execute = function (event)
    local client = event:get_subject ()
    if client:get_property ("pipewire.access") ~= "portal"
        or client:get_property ("pipewire.access.portal.app_id") == nil then
      return
    end
    local roles = client:get_property ("pipewire.access.portal.media_roles") or ""
    event:set_data ("default-permissions", nil)
    if roles == "Camera" then
      event:set_data ("permission-manager", camera_manager)
    else
      event:set_data ("permission-manager", nil)
    end
    log:info (client, "portal connection for '" .. roles .. "' kept to its own")
  end
}:register ()

-- Now rather than when the first client connects, as the others.
camera_manager:activate (Features.ALL, function (_, e)
  if e then
    log:warning ("the camera's permission manager does not start: " .. tostring (e))
  end
end)
