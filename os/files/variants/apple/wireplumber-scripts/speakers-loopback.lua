-- SPDX-License-Identifier: GPL-3.0-only
-- /usr/share/rouge/variants/apple/wireplumber/speakers-loopback.lua
--
-- Isolated optional WirePlumber component that dynamically attaches the Apple
-- Silicon speaker-protection loopback sink (`rouge_apple_speakers`,
-- "Built-in Speakers") on the playback side (`hw:<idx>,0`) of the ALSA card
-- whose ID is `RougeSpkLoop` (T2766, T600).
--
-- Why this exists:
--   PipeWire's spa/plugins/alsa/alsa-udev.c skips an entire ALSA card when
--   any of its pcmC*D* nodes returns EACCES. On Apple Silicon Macs,
--   72-audio-rouge-apple.rules strips uaccess from RougeSpkLoop's capture
--   and unused loopback halves (D1c/D0c/D1p) and from raw hardware speakers
--   (macaudio D1p/D2c), leaving only RougeSpkLoop controlC* and pcmC*D0p
--   accessible to the active seat user once seat0 grants uaccess.
--   A static PipeWire adapter in pipewire.conf.d fails at startup if PipeWire
--   starts before seat0 uaccess arrives and does not release/re-attach cleanly
--   across multi-user seat switches (where snd-aloop has pcm_substreams=1).
--
-- Lifecycle:
--   - Completely isolated from macaudio-acp.lua (3.5 mm headphone jack):
--     loaded as its own optional `wants` component in 50-rouge-apple.conf.
--   - Hooks WirePlumber's `support.logind` plugin: detaches immediately when
--     the seat leaves "active" (releasing pcmC<idx>D0p for the incoming user
--     or sign-in screen) and re-attaches cleanly when the seat returns to
--     "active".
--   - Hooks `api.file-monitor` on /dev/snd for controlC* / pcmC*D0p creation
--     and uaccess ACL attribute changes, plus a bounded retry timer fallback
--     that keeps slow passes running indefinitely while RougeSpkLoop exists
--     or access was refused until attached, and stops cleanly on non-J313
--     Macs where RougeSpkLoop is never loaded.
--   - Sets `state.default-volume = "0.512"` (80% on PipeWire's cubic slider,
--     -5.8 dB) on `rouge_apple_speakers` only so fresh sessions start clearly
--     audible under the Stage 1 -30.00 dBFS speaker-protection ceiling without
--     overwriting user-saved volume or affecting headphones/HDMI/Bluetooth;
--     stateless voice/greeter profiles apply the same default unmuted on bind.

local log = Log.open_topic("s-rouge-apple-speakers")

local CARD_ID = "RougeSpkLoop"
local PROC_ASOUND = "/proc/asound"
local PROC_CARD_PATH = PROC_ASOUND .. "/" .. CARD_ID
local SND_DIR = "/dev/snd"
local MAX_CARD_INDEX = 31
-- Initial volume for rouge_apple_speakers only (linear SPA channelVolumes
-- scale = slider^3: 0.512 == 80% on the cubic slider == -5.8 dB). Used by
-- WirePlumber's state-stream.lua via `state.default-volume` ONLY when no
-- user-saved volume exists yet (never overwrites a person's chosen level),
-- and by stateless greeter/voice profiles. Keeps normal apps and games
-- clearly audible under the Stage 1 -30.00 dBFS speaker-protection ceiling
-- while leaving 20% upward travel and leaving headphones/HDMI/BT untouched.
local DEFAULT_SPEAKERS_VOLUME = 0.512

-- Fast backoff catches transient uaccess races or EBUSY during fast seat
-- switches; slow fallback keeps watching while the card exists or access was
-- refused without polling rapidly.
local FAST_RETRY_MS = { 500, 1000, 2000, 3000, 5000 }
local SLOW_RETRY_MS = 15000
local ABSENT_MAX_PASSES = 10
local DEBOUNCE_MS = 100

local logind_plugin = nil
local fm_plugin = nil
local seat_state = "active"

local speakers_node = nil
local speakers_node_bound = false
local speakers_card_idx = nil

local pending_probes = {}
local scan_in_flight = false
local scan_requested_again = false

local retry_timer = nil
local debounce_timer = nil
local retry_attempt = 0
local absent_passes = 0
local last_access_refused = false

local existing_om = ObjectManager {
  Interest {
    type = "device",
    Constraint { "device.api", "=", "alsa" },
  },
}

local function cancel_timer(t)
  if t then
    t:destroy()
  end
  return nil
end

local function seat_is_active()
  if not logind_plugin then
    return true
  end
  return seat_state == "active"
end

-- Returns true if RougeSpkLoop is registered in /proc/asound, false if
-- /proc/asound is readable and the card is absent, or nil if /proc/asound
-- cannot be inspected.
local function loopback_card_exists()
  if GLib.access(PROC_ASOUND, "f") then
    return GLib.access(PROC_CARD_PATH, "f")
  end
  return nil
end

local function card_managed_externally(idx)
  for dev in existing_om:iterate() do
    if tostring(dev.properties["api.alsa.card"]) == tostring(idx) then
      return true
    end
  end
  return false
end

local function ensure_snd_watch()
  if fm_plugin then
    -- Idempotent in file-monitor-api; re-asserts the watch in case another
    -- script (e.g. monitors/alsa-midi.lua) removed /dev/snd after its node
    -- became accessible.
    fm_plugin:call("add-watch", SND_DIR, "m")
  end
end

local function reset_retry_state()
  retry_timer = cancel_timer(retry_timer)
  retry_attempt = 0
  absent_passes = 0
  last_access_refused = false
end

local function detach_speakers(reason)
  local node = speakers_node
  local was_bound = speakers_node_bound
  local old_idx = speakers_card_idx

  speakers_node = nil
  speakers_node_bound = false
  speakers_card_idx = nil

  if node then
    log:info("Detaching rouge_apple_speakers (hw:" .. tostring(old_idx) .. ",0): " .. tostring(reason))
    if was_bound then
      node:request_destroy()
    end
    node:deactivate(Features.ALL)
  end
end

local function apply_stateless_default_volume(node)
  if Core.test_feature("hooks.stream.state") then
    return
  end
  local vol = DEFAULT_SPEAKERS_VOLUME
  local ok, configured = pcall(function()
    return Settings.get_float("device.routes.default-sink-volume")
  end)
  if ok and type(configured) == "number" and configured > vol and configured <= 1.0 then
    vol = configured
  end
  local param = Pod.Object {
    "Spa:Pod:Object:Param:Props", "Props",
    mute = false,
    channelVolumes = Pod.Array { "Spa:Float", vol, vol },
  }
  node:set_param("Props", param)
  log:info("Applied stateless default volume " .. tostring(vol) .. " to rouge_apple_speakers")
end

local reconcile

local function schedule_retry(card_present_or_refused)
  if not seat_is_active() or speakers_node ~= nil then
    retry_timer = cancel_timer(retry_timer)
    return
  end
  if retry_timer ~= nil then
    return
  end

  if card_present_or_refused then
    last_access_refused = true
    absent_passes = 0
  elseif not last_access_refused then
    absent_passes = absent_passes + 1
    if absent_passes > ABSENT_MAX_PASSES then
      log:info("RougeSpkLoop not present after " .. tostring(ABSENT_MAX_PASSES)
        .. " checks; pausing timer until udev/seat activity")
      return
    end
  end

  retry_attempt = retry_attempt + 1
  local delay_ms = FAST_RETRY_MS[retry_attempt] or SLOW_RETRY_MS
  if not card_present_or_refused and not last_access_refused then
    delay_ms = math.max(delay_ms, 3000)
  end

  retry_timer = Core.timeout_add(delay_ms, function()
    retry_timer = nil
    if seat_is_active() and speakers_node == nil then
      ensure_snd_watch()
      reconcile()
    end
    return false
  end)
end

local function attach_speakers(idx)
  if speakers_node ~= nil or not seat_is_active() or card_managed_externally(idx) then
    return
  end

  local pcm_path = SND_DIR .. "/pcmC" .. tostring(idx) .. "D0p"
  if not GLib.access(pcm_path, "rw") then
    log:debug("RougeSpkLoop card " .. tostring(idx) .. " waiting for uaccess on " .. pcm_path)
    schedule_retry(true)
    return
  end

  local node = Node("adapter", {
    ["factory.name"] = "api.alsa.pcm.sink",
    ["node.name"] = "rouge_apple_speakers",
    ["node.description"] = "Built-in Speakers",
    ["node.nick"] = "Built-in Speakers",
    ["media.class"] = "Audio/Sink",
    ["device.icon-name"] = "audio-speakers",
    ["api.alsa.path"] = "hw:" .. tostring(idx) .. ",0",
    ["audio.format"] = "S32LE",
    ["audio.rate"] = 48000,
    ["audio.channels"] = 2,
    ["audio.position"] = "[ FL FR ]",
    ["latency.internal.rate"] = 1536,
    ["priority.session"] = 1009,
    ["priority.driver"] = 1009,
    ["state.default-volume"] = tostring(DEFAULT_SPEAKERS_VOLUME),
  })
  if not node then
    log:warning("Failed to create adapter node for RougeSpkLoop hw:" .. tostring(idx) .. ",0")
    schedule_retry(true)
    return
  end

  speakers_node = node
  speakers_node_bound = false
  speakers_card_idx = idx

  node:connect("state-changed", function(n, old_state, new_state)
    if n ~= speakers_node then
      return
    end
    if new_state == "error" and old_state ~= "error" then
      log:warning("rouge_apple_speakers entered error state; detaching for recovery")
      detach_speakers("node error")
      if seat_is_active() then
        retry_attempt = 0
        schedule_retry(true)
      end
    end
  end)

  node:connect("pw-proxy-destroyed", function(n)
    if n ~= speakers_node then
      return
    end
    log:info("rouge_apple_speakers proxy destroyed; clearing state")
    speakers_node = nil
    speakers_node_bound = false
    speakers_card_idx = nil
    if seat_is_active() then
      retry_attempt = 0
      schedule_retry(loopback_card_exists() ~= false)
    end
  end)

  node:activate(Feature.Proxy.BOUND, function(n, err)
    if n ~= speakers_node then
      if not err then
        n:request_destroy()
      end
      n:deactivate(Features.ALL)
      return
    end
    if err or not seat_is_active() or card_managed_externally(idx) then
      if err then
        log:info("rouge_apple_speakers bind failed on hw:" .. tostring(idx) .. ",0: " .. tostring(err))
      end
      detach_speakers(err and "bind failed" or "superseded")
      if seat_is_active() and not card_managed_externally(idx) then
        schedule_retry(true)
      end
      return
    end

    speakers_node_bound = true
    reset_retry_state()
    apply_stateless_default_volume(n)
    log:info("Attached rouge_apple_speakers on hw:" .. tostring(idx) .. ",0 (RougeSpkLoop)")
  end)
end

local function scan_for_loopback()
  if not seat_is_active() or speakers_node ~= nil then
    return
  end
  if scan_in_flight then
    scan_requested_again = true
    return
  end

  local exists = loopback_card_exists()
  if exists == false then
    schedule_retry(false)
    return
  end

  local candidates = {}
  for idx = 0, MAX_CARD_INDEX do
    if not card_managed_externally(idx)
       and GLib.access(SND_DIR .. "/controlC" .. tostring(idx), "rw") then
      table.insert(candidates, idx)
    end
  end

  if #candidates == 0 then
    -- If /proc/asound/RougeSpkLoop exists (or /proc/asound is hidden), keep
    -- waiting for seat0 uaccess to land on controlC*.
    schedule_retry(exists == true)
    return
  end

  scan_in_flight = true
  scan_requested_again = false
  local found_idx = nil

  local function finish_scan()
    scan_in_flight = false
    if scan_requested_again then
      scan_requested_again = false
      reconcile()
      return
    end
    if not seat_is_active() or speakers_node ~= nil then
      return
    end
    if found_idx ~= nil then
      if not card_managed_externally(found_idx) then
        attach_speakers(found_idx)
      end
    else
      -- Other cards had uaccess, but RougeSpkLoop was not among them yet.
      schedule_retry(loopback_card_exists() == true)
    end
  end

  for _, idx in ipairs(candidates) do
    local probe = SpaDevice("api.alsa.pcm.device", {
      ["api.alsa.path"] = "hw:" .. tostring(idx),
    })
    if probe then
      pending_probes[idx] = probe
      probe:activate(Feature.SpaDevice.ENABLED, function(d, err)
        local cid = (not err) and d.properties and d.properties["api.alsa.card.id"] or nil
        d:deactivate(Feature.SpaDevice.ENABLED)
        pending_probes[idx] = nil
        if cid == CARD_ID and found_idx == nil then
          found_idx = idx
        end
        if next(pending_probes) == nil then
          finish_scan()
        end
      end)
    end
  end

  if next(pending_probes) == nil then
    finish_scan()
  end
end

reconcile = function()
  if not seat_is_active() then
    retry_timer = cancel_timer(retry_timer)
    detach_speakers("seat state " .. tostring(seat_state))
    return
  end

  if speakers_node ~= nil then
    if speakers_card_idx ~= nil then
      local pcm_path = SND_DIR .. "/pcmC" .. tostring(speakers_card_idx) .. "D0p"
      if loopback_card_exists() == false or not GLib.access(pcm_path, "rw") then
        detach_speakers("loopback device unavailable or access revoked")
        if seat_is_active() then
          retry_attempt = 0
          schedule_retry(loopback_card_exists() ~= false)
        end
      end
    end
    return
  end

  scan_for_loopback()
end

local function schedule_debounced_reconcile()
  if debounce_timer ~= nil then
    return
  end
  debounce_timer = Core.timeout_add(DEBOUNCE_MS, function()
    debounce_timer = nil
    reconcile()
    return false
  end)
end

local function on_seat_state_changed(new_state)
  seat_state = tostring(new_state or "")
  log:info("Seat state changed: " .. seat_state)
  if seat_state == "active" then
    reset_retry_state()
    ensure_snd_watch()
    reconcile()
  else
    retry_timer = cancel_timer(retry_timer)
    debounce_timer = cancel_timer(debounce_timer)
    detach_speakers("seat state " .. seat_state)
  end
end

-- Yield cleanly if monitor.alsa ever adopts the loopback card externally.
existing_om:connect("object-added", function(_, dev)
  local idx = tonumber(dev.properties["api.alsa.card"])
  if idx ~= nil and speakers_card_idx == idx and speakers_node ~= nil then
    log:info("Yielding hw:" .. tostring(idx) .. " to monitor.alsa")
    detach_speakers("adopted by monitor.alsa")
  end
end)

existing_om:connect("installed", function()
  logind_plugin = Plugin.find("logind")
  if logind_plugin then
    logind_plugin:connect("state-changed", function(_p, s)
      on_seat_state_changed(s)
    end)
    seat_state = tostring(logind_plugin:call("get-state") or "")
    log:info("Monitoring seat state via support.logind (initial: " .. seat_state .. ")")
  else
    log:info("support.logind unavailable; monitoring /dev/snd access directly")
  end

  fm_plugin = Plugin.find("file-monitor-api")
  if fm_plugin then
    fm_plugin:connect("changed", function(_o, file, _old, evtype)
      if evtype == "pre-unmount" then
        return
      end
      if type(file) ~= "string" then
        return
      end
      if not (file:find("^/dev/snd/controlC%d+$") or file:find("^/dev/snd/pcmC%d+D0p$")) then
        return
      end
      if evtype == "created" or evtype == "deleted" or evtype == "attribute-changed" then
        if seat_is_active() then
          absent_passes = 0
          schedule_debounced_reconcile()
        end
      end
    end)
    ensure_snd_watch()
  end

  reconcile()
end)

-- Anchor module closures in a registered hook so Lua GC never collects live
-- objects, timers, or plugins after the top-level chunk returns.
SimpleEventHook {
  name = "rouge-apple-speakers-keepalive",
  interests = {
    EventInterest {
      Constraint { "event.type", "=", "rouge-apple-speakers-noop" },
    },
  },
  execute = function()
    return existing_om, logind_plugin, fm_plugin, speakers_node, pending_probes, retry_timer, debounce_timer
  end,
}:register()

existing_om:activate()
