# voxxa on Linux

There is no release for Linux yet. You can build voxxa from source: the
[README](../README.md) says how, and `npx tauri build` makes an AppImage and a
`.deb`. Nobody has measured voxxa on Linux or used it there in a service. This
page says what we know from the code and from the makers of the other apps.

There are two Linux-specific quirks worth knowing about up front.

## Wayland vs X11 — keystroke fallback

When voxxa's active presenter driver is **Keystroke (any app)** — the default,
and the only option for EasyWorship / MediaShout / SongShow Plus / WorshipTools
Presenter / VideoPsalm / Proclaim — voxxa needs to synthesize key presses for
whatever window the operator has focused.

- **X11**: works out of the box via XTest. No configuration needed.
- **Wayland**: does not work. voxxa sends its keys the X11 way, and a Wayland
  window never gets them. No message says so.

**Recommendation:** If your worship laptop runs Wayland (the default on
Fedora 34+ and Ubuntu 22.10+), switch to a driver that uses
an API instead: ProPresenter REST and FreeShow bypass the
input-injection problem entirely. Use voxxa's Settings → Presentation App
with the **Auto-detect** button to find one. Proclaim has no driver, so
voxxa can only press keys for it. OpenLP and OpenSong have one, but they are
not ready for a service yet. With OpenSong, the slides can be one behind
from the second song on.

If you must use the keystroke fallback, log into an X11 session at the display
manager.

## Pedals and keys

On Linux voxxa takes no pedal or key for Next, Back and STOP: the keys F13, F14 and F20
have other meanings there. Use the buttons in the window.

## OpenLP under Wayland

This is a separate problem from voxxa's keystroke story. From OpenLP's
release notes for 3.0 onward:

> OpenLP at present does not behave well under Wayland so the recommendation
> is to run under X11. If you can't run in X11 (or prefer to run it in
> XWayland), you should start it with `QT_QPA_PLATFORM` environment variable
> set to `xcb`, although the Main View from the Web Remote will not work.

For voxxa, this means:

- The voxxa → OpenLP REST connection (port 4316) works fine either way —
  it's HTTP, no display-server interaction.
- But OpenLP's *own* main view (the audience-facing slide window) is what
  has Wayland problems. If you're using OpenLP, run OpenLP itself on X11
  or under `QT_QPA_PLATFORM=xcb`. voxxa doesn't care.

## Audio capture backends

voxxa records through ALSA (with the `cpal` crate). On a system with PipeWire or
PulseAudio that goes through their ALSA plugin, which most distributions install
(on Debian: `pipewire-alsa`). voxxa then shows one input, `pipewire` or `pulse`: the
one that you choose in the sound settings of your system. Without that plugin it shows
every name that ALSA has.
Nobody has measured the delay on either.

## mDNS auto-discovery

The Auto-detect button browses `_pro7stagedsply._tcp.local.` via mDNS.
voxxa does this by itself and needs no Avahi.

Firewall: if you're running `ufw` or a stricter alternative, allow
inbound UDP 5353 so mDNS responses can come back:

```bash
sudo ufw allow 5353/udp
```

## Microphone permission

Unlike macOS, Linux does not gate microphone access with a system prompt.
voxxa just opens the device. If
nothing's coming through the level meter, check `pavucontrol` or
`pw-cli ls Node` to verify the device is unmuted and not redirected.

## Packaging

The release workflow can make an `.AppImage` and a `.deb`, but no release has
them yet. They listen on the processor. To use the graphics card, build with
`--features gpu-vulkan`: that needs `glslc` and the Vulkan headers
(`libvulkan-dev`), and `CMAKE_PROJECT_INCLUDE` set to the full path of
`src-tauri/cmake/gpu-vulkan.cmake`. The workflow signs both with GPG only if the project has set a key for that
([SIGNING.md](../SIGNING.md)). The `.deb` comes from no apt repository: install
it with `sudo apt install ./voxxa_*.deb`, which brings what it needs.
