# Documentation

Current application: **AttackShark X11 Windows 1.1.0**. Implemented behavior and physical acceptance are separate.

See the [v1.1.0 release notes](release-notes/v1.1.0.md) for upgrade instructions and the [known issues](known-issues.md) for hardware limitations.

| Document | Owns |
| --- | --- |
| [Software updates](features/updates.md) | Installation, backups, rollback and release signing |
| [Usage](usage.md) | Running, pages, tray controls, storage and recovery |
| [Feature contracts](features/README.md) | Current UI behavior, limits and implementation ownership |
| [Protocol](protocol.md) | Exact packets, framing and pinned external authority |
| [Architecture](architecture.md) | Modules, model, worker and window lifetime |
| [Visual system](visual-theme.md) | Current Lunar Glass implementation and user-requested overrides |
| [Testing](testing.md) | Software commands, safe boundaries and hardware acceptance |
| [v1.1.0 release notes](release-notes/v1.1.0.md) | Signed updates, sync recovery and tray colors |
| [v1.0.1 release notes](release-notes/v1.0.1.md) | White mouse alignment in the tray popup |
| [Assignment/macro test guide](testing/assignments-macros.md) | Explicit read/write/readback/restore commands and manual playback checks |
| [USB assignment/macro session](history/assignment-macro-session-2026-12-06.md) | Current physical failures, verified recovery and remaining acceptance work |
| [Implementation status](implementation-status.md) | User-owned manual checklist, grouped by current feature |
| [Known issues](known-issues.md) | Open limitations and evidence boundaries |
| [Roadmap](roadmap.md) | Remaining and deferred work |

Historical hardware, backend and function reviews live in [history/](history). They preserve observations and decisions, not current release pass claims. Generated logs and full screenshot collections stay local under ignored `artifacts/`; selected public screenshots are in [images/](images).

The sole external protocol authority is [Haruka's driver at 247eda6153bd517e953f7505a133d43f923fe32f](https://github.com/HarukaYamamoto0/attack-shark-x11-driver/tree/247eda6153bd517e953f7505a133d43f923fe32f). Source establishes implementation, identified-device observations establish hardware behavior, and user requirements establish interaction policy. Update the relevant contract and acceptance checklist alongside behavior changes. Use [the contribution guide](../CONTRIBUTING.md) for repository checks.
