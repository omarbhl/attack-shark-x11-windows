# Feature contracts

Current application: **2.0.0**. These contracts describe the current app and implementation together. Every implemented feature is **awaiting manual acceptance**. Use the unchecked [implementation status](../implementation-status.md) to record your own results; it is the acceptance ledger, not a list of planned code.

| Feature IDs | Contract |

|---|---|

| SYNC | [Automatic synchronization and feedback](automatic-sync.md) |

| LINK, BAT | [Connections, battery and semantic colors](connection-battery.md) |

| DPI, PERF | [Sensitivity and response](sensitivity.md) |

| LED, POWER | [Lighting, color selection and sleep](lighting-power.md) |

| MAP, MACRO | [Button assignments and onboard macros](buttons-macros.md) |

| LOCAL, BANK, READ | [Profiles and device readback](profiles-readback.md) |

| WIN, TRAY, STORE, LOG | [Windows integration, storage and diagnostics](windows-storage.md) |

Each contract owns its behavior, UI location, validation and source mapping. UI or protocol edits must update the matching contract and acceptance items in the same change. A checked acceptance item needs a real observation; compilation alone cannot tick one. Software and fixture screenshot checks are separate from physical acceptance; see [testing](../testing.md).

The sole external driver reference is [HarukaYamamoto0's source and documentation at 247eda6](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f). Source implementations take precedence where that repository's prose and code differ; unresolved differences are recorded explicitly. AttackShark X11 Windows's Windows HID padding and UI policy are application decisions, not additional protocol authorities.

- [Tray popup](tray-popup.md): both-button activation, reference styling, live mouse status, direct DPI/polling/lighting controls, macro navigation and disposable window lifetime.
