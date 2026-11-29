# Work in progress

Status as of 2026-11-29 (0.1.1: 0.1.0 plus the busy-receiver Close button). Update this file as things change: date each entry.

**It works (RJ, 2026-11-29):** in daily use on RJ's laptop (Kubuntu 26.04, KDE Plasma 6, USB-C receiver) since 2026-11-13, installed and starting at login. Everything in "Next tests" below has been used for real.

## Status

| Area | State | Notes |
|---|---|---|
| Protocol, device worker | 🟢 on a real Lark M2 (Linux) | start-up reads, heartbeat, version, serial; with Mic 2 on (2026-11-13 12:50): online, 100 %, firmware 2.1.0.36, serial read |
| Writes that change something (NC toggle, level, volume, phone speaker, restart) | 🟢 work on the real receiver (RJ, 2026-11-29) | first tested on the simulator only (2026-11-13) |
| KDE tray (ksni) | 🟢 Plasma 6 (Wayland): icon, tooltip, menu (RJ, 2026-11-29) | LED meaning per RJ (2026-11-13): green NC on, blue NC off, flashing blue = no mic on that slot |
| Window (egui) | 🟢 on the real desktop, both themes (RJ, 2026-11-29) | |
| Single instance, CLI over IPC | 🟢 | `status`, `nc`, `volume`, `show`, `quit`, second launch opens the window |
| Busy receiver: name the holder, Close button | 🟢 tested on a real Lark M2 (Linux, 2026-11-16) | finds the process with `/dev/bus/usb/BBB/DDD` open in `/proc/*/fd` (same user only; a sudo bridge stays unnamed), SIGTERMs it, waits up to 3 s, reconnects. Closed the hollyland-web-ui bridge and connected in the same second |
| Firmware check | 🟢 live call works, Lark M2 gets `[null, null]` (nothing offered) | request format and signing confirmed by RJ's probe (other products get offers, a wrong signature is refused); the "update available" path is unit-tested with that live reply |
| Level meter | 🟢 (RJ, 2026-11-29) | reads the mic through `pw-record` |
| Notifications | 🟢 (RJ, 2026-11-29) | |
| Start on login | 🟢 since 2026-11-13 | `~/.config/autostart/hollymic.desktop` |
| Install, update, uninstall | 🟢 on RJ's laptop, udev step included | the one-liner download is new on 2026-11-29 ([RELEASING.md](RELEASING.md)) |
| macOS | 🔴 type-checks only (`cargo check --target aarch64-apple-darwin`) | reading the receiver needs root and stops its audio; waiting for RJ's decision, see [macOS](#macos) |
| GitHub repo, releases, one-liner download | 🟢 repo and CI (2026-11-24); release workflow and `download_latest` (2026-11-29) | [rj-xy/hollymic](https://github.com/rj-xy/hollymic), branch `staging`; [RELEASING.md](RELEASING.md) |

## Fixed

- **2026-11-13, stuck old copy after an update:** `hollymic quit` left the old copy running with its USB thread spinning at 98 % CPU, and the installer then started a second copy. Cause: a USB transfer that failed was resubmitted in a loop (`usb.rs` `drain`/`read_reply`), so the worker never saw the stop request, and the main thread waited on it forever after removing the socket. Now a failed transfer ends the session (the worker reconnects), `drain` is bounded, stopping waits at most 2 s, the socket goes last, and `install.sh` waits for every copy to exit (and stops any that hang). Checked: three quit/restart cycles, each quit in ~90 ms, interface 0 back on `usbhid`, one copy running.

## Next tests

None open: the list from 2026-11-13 (NC on/off from the window and the tray, Weak/Strong, volume, phone speaker, unplug and replug, the window lifecycle on Wayland, the udev step) is covered by daily use (RJ, 2026-11-29).

## Open questions

- ~~**NC level per mic?**~~ Answered by RJ (2026-11-13): the level lives in each mic. On 2026-11-13 the receiver read NC **Strong** with both mics in the case, and still Strong with only Mic 2 on, because the Weak set in the web UI that morning went to Mic 1. The receiver reports the connected mic's level.
- ~~**Does Hollyland offer Lark M2 firmware through this API?**~~ Answered 2026-11-13 by [scripts/probe-firmware-api.sh](../scripts/probe-firmware-api.sh): the format is right (M2S `6302RX` V2.0.0.17, `6302TX` V2.1.0.17, A2 `6118RX`/`6118TX` V3.0.2.048 are offered), the server checks the signature (wrong one: `{"code":5000000,"msg":"验签异常"}`, "signature verification error"), and the Lark M2 (`6301RX`, `6301TX`, `6301RX_RU`) gets `null`: Hollyland offers no M2 firmware through the app. The reply carries `versionName` itself, so `getBatchDownloadUrl` is only a fallback now.
- **Icon look**: redrawn from RJ's photos on 2026-11-13 (wide receiver in the window, square body without the plug in the tray); RJ to confirm (`docs/images/tray-states.gif`, `assets/icons/receiver-wide.png`).

## macOS

RJ (2026-11-13): run as root if there's no way around it; if that's too hard, say so and he decides. Findings:

- **No way around root for reading.** The receiver answers with report ID `0xBB`, which its HID descriptor doesn't declare; IOHIDFamily drops those even with the device seized (hollyland-web-ui PROTOCOL §11.2). WebUSB and the iAP2 interface are held by macOS (`accessoryd`). `nusb` can't detach drivers on macOS; libusb can, only as root, by asking macOS to re-enumerate and *capture* the device.
- **Root costs the audio.** A capture takes the whole receiver away from macOS, including its USB audio, until it's released (hollyland-web-ui BRIDGE.md, "USB audio pauses while it runs"; seen with their bridge on a Mac on 2026-11-05/06). HollyMic polls every 3 s, so the mic would be unusable while HollyMic runs. That rules out the Linux design on a Mac.
- **What could work, best first:**
  1. **Settings only, no root:** send writes through IOKit HID (`IOHIDDeviceSetReport`, report `0xAA`). Verified on a Mac by the web UI: settings take effect, nothing can be read. The tray can't show battery or NC state, only what you last set. About a day's work plus a Mac to test.
  2. **Settings plus "read now" as root:** (1), plus a privileged helper that captures the receiver for ~2 s on demand to read battery, NC and versions; audio drops for those seconds. Needs a launchd daemon, a signed helper or a sudo prompt per read. Several days, fiddly.
  3. **Leave macOS out** and say so in the README.
- Decision pending with RJ.

## Ideas, not started

- Global shortcuts for NC on/off (KDE: run `hollymic nc on|off` from a custom shortcut today).
- Show which app is recording from the mic (PipeWire), since the meter already reads it.
- A `.deb`/AUR/Homebrew package once releases exist.
- Wake the tray faster on plug-in with hotplug events (`nusb::watch_devices`) instead of polling every 2 s.
