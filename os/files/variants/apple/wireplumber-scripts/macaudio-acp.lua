-- SPDX-License-Identifier: GPL-3.0-only
-- /usr/share/rouge/variants/apple/wireplumber/macaudio-acp.lua
--
-- Optional WirePlumber component that attaches a UCM-backed ACP device for
-- Apple Silicon snd-soc-macaudio cards (3.5 mm headphone jack & headset mic,
-- Primary D0p/D0c) while keeping raw speaker (D1p) and IV-sense (D2c) PCM
-- nodes closed to seat users (T600, C5 Option 1).
--
-- Why this exists:
--   PipeWire's spa/plugins/alsa/alsa-udev.c skips an entire ALSA card when
--   any of its pcmC*D* nodes returns EACCES. Attaching api.alsa.acp.device
--   directly with a jack-only UCM2 profile restores native jack sensing and
--   headphone/headset auto-routing without relaxing PCM permissions or
--   patching PipeWire.
--
-- Sandbox note (WirePlumber 0.5):
--   WirePlumber's Lua sandbox removes io, os, and raw libudev enumeration.
--   After monitor.alsa installs its cards, we probe only unmanaged ALSA card
--   indices 0..15 with api.alsa.use-ucm = false (avoiding noisy UCM errors
--   on absent or non-macaudio cards), then attach a single UCM-backed
--   api.alsa.acp.device with a stable card-ID device name whenever
--   alsa.driver_name == "snd_soc_macaudio".

local log = Log.open_topic("s-rouge-apple-macaudio")

local MAX_CARD_INDEX = 15
local RESCAN_INTERVAL_MS = 3000
local MAX_RESCAN_PASSES = 20

local kept_devices = {}
local kept_nodes = {}
local pending_probes = {}
local rescan_timer = nil
local rescan_passes = 0

local existing_om = ObjectManager {
  Interest {
    type = "device",
    Constraint { "device.api", "=", "alsa" },
  },
}

local function is_our_device_name(name)
  return type(name) == "string" and name:find("^alsa_card%.rouge_apple_") ~= nil
end

local function sanitize_id(s)
  if type(s) ~= "string" or s == "" then
    return "macaudio"
  end
  return s:gsub("[^%w_%-]", "_")
end

local function card_managed_externally(idx)
  for dev in existing_om:iterate() do
    if tostring(dev.properties["api.alsa.card"]) == tostring(idx)
       and not is_our_device_name(dev.properties["device.name"]) then
      return true
    end
  end
  return false
end

local function detach_card(idx)
  if kept_devices[idx] then
    kept_devices[idx]:deactivate(Features.ALL)
    kept_devices[idx] = nil
  end
  local prefix = "^" .. tostring(idx) .. ":"
  for k, _ in pairs(kept_nodes) do
    if k:find(prefix) then
      kept_nodes[k] = nil
    end
  end
end

local function attach_macaudio(idx, card_id, card_name)
  if kept_devices[idx] or card_managed_externally(idx) then
    return
  end

  local safe_id = sanitize_id(card_id)
  local dev = SpaDevice("api.alsa.acp.device", {
    ["api.alsa.path"] = "hw:" .. tostring(idx),
    ["api.alsa.card"] = idx,
    ["api.alsa.use-ucm"] = true,
    ["device.name"] = "alsa_card.rouge_apple_" .. safe_id,
    ["device.description"] = card_name,
    ["device.nick"] = card_name,
    ["device.api"] = "alsa",
    ["device.form-factor"] = "internal",
    ["device.bus"] = "platform",
    ["media.class"] = "Audio/Device",
  })
  if not dev then
    return
  end

  dev:connect("create-object", function(parent, id, _obj_type, factory, nprops)
    local p = nprops:parse()
    local is_cap = (p["api.alsa.pcm.stream"] == "capture")
    p["node.name"] = string.format(
      "%s.rouge_apple_%s.%s",
      is_cap and "alsa_input" or "alsa_output",
      safe_id,
      tostring(id)
    )
    p["node.description"] = p["node.description"] or (is_cap and "Headset Microphone" or "Headphones")
    p["media.class"] = is_cap and "Audio/Source" or "Audio/Sink"
    p["factory.name"] = factory
    p["device.id"] = parent["bound-id"]
    p["card.profile.device"] = id

    local node = Node("adapter", p)
    if node then
      node:activate(Feature.Proxy.BOUND, function(_n, err)
        if err then
          log:debug("node bind ended: " .. tostring(err))
        end
      end)
      parent:store_managed_object(id, node)
      kept_nodes[idx .. ":" .. tostring(id)] = node
    end
  end)

  dev:connect("object-removed", function(parent, id)
    parent:store_managed_object(id, nil)
    kept_nodes[idx .. ":" .. tostring(id)] = nil
  end)

  dev:activate(Features.ALL, function(_d, err)
    if err or card_managed_externally(idx) then
      detach_card(idx)
    else
      log:info("Attached macaudio ACP card hw:" .. tostring(idx) .. " (" .. safe_id .. ")")
    end
  end)

  kept_devices[idx] = dev
end

local function scan_cards()
  for idx = 0, MAX_CARD_INDEX do
    if not kept_devices[idx] and not pending_probes[idx] and not card_managed_externally(idx) then
      local probe = SpaDevice("api.alsa.acp.device", {
        ["api.alsa.path"] = "hw:" .. tostring(idx),
        ["api.alsa.use-ucm"] = false,
      })
      if probe then
        pending_probes[idx] = probe
        probe:activate(Features.ALL, function(d, err)
          local drv = (not err) and d.properties["alsa.driver_name"] or nil
          local card_id = (not err) and (d.properties["alsa.id"] or ("card" .. tostring(idx))) or nil
          local card_name = (not err) and (d.properties["alsa.card_name"] or "Built-in Audio") or nil
          d:deactivate(Features.ALL)
          pending_probes[idx] = nil
          if drv == "snd_soc_macaudio" and not card_managed_externally(idx) then
            attach_macaudio(idx, card_id, card_name)
          end
        end)
      end
    end
  end
end

-- Yield cleanly if monitor.alsa ever adopts the card to guarantee no duplicates.
existing_om:connect("object-added", function(_, dev)
  if not is_our_device_name(dev.properties["device.name"]) then
    local idx = tonumber(dev.properties["api.alsa.card"])
    if idx ~= nil and kept_devices[idx] then
      log:info("Yielding hw:" .. tostring(idx) .. " to monitor.alsa")
      detach_card(idx)
    end
  end
end)

existing_om:connect("installed", function()
  scan_cards()
  -- Re-scan periodically while no macaudio card is attached (handles late probe),
  -- stopping after MAX_RESCAN_PASSES so machines without macaudio do not poll forever.
  rescan_timer = Core.timeout_add(RESCAN_INTERVAL_MS, function()
    if next(kept_devices) ~= nil then
      rescan_timer = nil
      return false
    end
    rescan_passes = rescan_passes + 1
    if rescan_passes > MAX_RESCAN_PASSES then
      log:info("No snd_soc_macaudio card found after " .. tostring(MAX_RESCAN_PASSES) .. " rescans; stopping rescan timer")
      rescan_timer = nil
      return false
    end
    scan_cards()
    return true
  end)
end)

-- Anchor module closures in a registered hook so Lua GC never collects live
-- devices, nodes, or the ObjectManager after the top-level chunk returns.
SimpleEventHook {
  name = "rouge-apple-macaudio-keepalive",
  interests = {
    EventInterest {
      Constraint { "event.type", "=", "rouge-apple-macaudio-noop" },
    },
  },
  execute = function()
    return existing_om, kept_devices, kept_nodes, pending_probes, rescan_timer
  end,
}:register()

existing_om:activate()
