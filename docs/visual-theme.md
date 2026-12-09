# Visual system

The supplied [Lunar Glass design system](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/design-reference/DESIGN.md), [tokens](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/design-reference/tailwind.config.js), [materials](https://github.com/omarbhl/attack-shark-x11-windows/blob/dev/design-reference/components/materials.css) and [screen references](https://github.com/omarbhl/attack-shark-x11-windows/tree/dev/design-reference/screens) define the base direction. The current user-requested overrides below take precedence over earlier mockups. Protocol behavior belongs to [protocol](protocol.md).

## Tokens and materials

| Token | Value | Role |
| --- | --- | --- |
| Deep Space | `#101319` | Background |
| Dark Glass | `#1B2029` | Rail and studio depth |
| Smoked Glass | `#252A32` | Module surfaces |
| Elevated Glass | `#303641` | Elevated surfaces |
| Snow White | `#E0E4EB` | Foreground and illumination |
| Frost Silver | `#C7CDD4` | Secondary text |
| Titanium Silver | `#9BA2AC` | Muted text |
| Lavender / highlight / deep | `#B9A5F5` / `#D5C5FF` / `#8065C4` | Selection and primary actions |

Inter provides UI hierarchy; JetBrains Mono with tabular digits provides numeric readouts and macro timing. Original brand artwork is retained. Outline icons use rounded 1.75 px strokes; the new macro set is user-provided Lucide-style artwork, not asserted upstream Lucide originals. See [icon provenance](../assets/ui/ICON_SOURCES.md).

Smoked cards, elevated navigation, recessed inputs, selected lavender glass and satin neutral active controls have separate helpers in `src/ui/theme.rs`. The rail is 220 px; module radii are 18 px. Cards normally use 20 px padding, 16 px section/column gaps and 8–12 px related-control gaps, with compact adjustments for smaller windows.

The gradient base, reflection arcs and subtle ASCII texture sit behind content. No orbital halo is shown behind the mouse. Mouse diagram bodies are opaque, and button targets remain clickable/focusable without rectangular hover fills. White/black artwork follows the saved local preference.

## Status overrides

Connected text is green (`#8ED9B0`), disconnected red. Transport colors only its icon: wired blue (`#91C8E4`), wireless lavender; the label stays white. No redundant leading radio icon is shown.

Frontend battery level icons are the supplied transparent segmented SVGs: 0–10% critical, 11–30% low, 31–75% normal and 76–100% full. Firmware fully-charged state selects full. Original icon colors are preserved. Charging retains blue descriptive text; unavailable/stale readings are dimmed with an unknown value. These bands differ intentionally from backend notification thresholds and the taskbar artwork's semantic bands; see the [battery contract](features/connection-battery.md).

## Page composition

Overview uses a full-width DPI card above side-by-side Response & Tracking and Power Saving cards. The redundant lower Profile card is absent; the labeled header selector remains. The normal layout fits the default window without scrolling, while smaller windows retain editor scrolling.

Button assignments has a selected-button inspector, category menus and five-row assignment list with individual recessed dropdowns. Forward sits above Back at their SVG side-button paths. The selected artwork region, callout and row share lavender selection; Advanced retains extra firmware controls.

Macro Studio uses a 248 px library (210 px compact) and flexible editor: name/summary, recording/insertion/history toolbar, recessed sequence, and playback/capacity footer. Library and sequence scroll independently. Advanced replaces the middle pane rather than extending the footer beyond the viewport. Unsupported Test/speed controls are omitted.

The tray popup is 400×450 logical pixels, with smaller work-area adjustments. Brand/Settings sit above the side-view mouse and battery summary; four quick-control tiles, a full-width Open action and separate Quit remain. No Local settings footer is shown. Both tray mouse buttons toggle the popup.

## Verification

Committed fixture previews: [Overview](images/overview.png) and [Macro Studio](images/macros.png). Full capture sets stay local under ignored `artifacts/`. Native capture helpers disable HID and settings saving; screenshots establish appearance, not physical acceptance. Actual taskbar interaction, mixed-DPI monitors and hardware effects remain in the [manual checklist](implementation-status.md).
