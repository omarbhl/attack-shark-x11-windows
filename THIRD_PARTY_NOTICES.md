# Third-party notices

The current protocol authority and the new protocol, mapping, macro, readback and battery adaptations are based on **HarukaYamamoto0's attack-shark-x11-driver**, commit `247eda6153bd517e953f7505a133d43f923fe32f`:

https://github.com/HarukaYamamoto0/attack-shark-x11-driver

Copyright (c) 2026 HarukaYamamoto0. MIT license, reproduced in `licenses/attack-shark-x11-driver-MIT.txt`. Preserve its copyright and permission notice when distributing this adaptation. The author's source and reverse-engineering documentation are acknowledged in the application documentation and feature contracts.

Earlier AttackShark X11 Windows versions adapted PAW3311 lookup data, profile presets and behavior from iago-fragnan/attack-shark-x11-linux, commit `7216382660c1999c1ed4fde75a821b8f05fd5637`, under Apache License 2.0. Its attribution and license remain for retained material, including existing preset choices and lookup data. It is **not** a current protocol authority. License: `licenses/attack-shark-x11-linux-APACHE-2.0.txt`.

The source product photographs in `assets/mouse` are published by Attack Shark. The app embeds cropped transparent white/black mouse derivatives. URLs and image-rights status are in `assets/mouse/SOURCES.md`, included as `licenses/IMAGE_SOURCES.md` in portable releases. No open-source license or redistribution permission for these photographs has been verified; code licenses do not grant photograph rights.

Original AttackShark X11 Windows code is licensed under the root [MIT License](LICENSE). Third-party and adapted material retains the licenses and attribution described here; the root license does not replace those terms or grant rights to product photographs.

GPUI Kit, GPUI and gpui-tray use Apache-2.0. Other dependencies retain their own licenses; identities and versions are recorded in Cargo.lock.

## gpui-tray 0.3.0 local Windows patch

Source: https://crates.io/crates/gpui-tray/0.3.0. Vendored under vendor/gpui-tray with its original LICENSE. The Windows backend dispatches activation on right-click when no native menu is attached, allowing the custom AttackShark X11 Windows popup for either mouse button. Other backend behavior remains upstream.

## Lunar Glass typography and icons

Inter and JetBrains Mono are bundled from the Google Fonts repository under the SIL Open Font License; see `licenses/Inter-OFL.txt` and `licenses/JetBrainsMono-OFL.txt`. Lucide outline icons are adapted from GPUI Kit assets, with a 1.75 px stroke; existing GPUI/Lucide notices apply. Lunar Glass screen references and mouse/orbital artwork were provided by the user in the design ZIP.

## User-provided Macro Studio icons

The 31 SVGs supplied in `openshark-ui-icons.zip` are described by its README as custom Lucide-style approximations. Their source is the user-provided archive; no upstream Lucide provenance is asserted. See [icon provenance](assets/ui/ICON_SOURCES.md).
