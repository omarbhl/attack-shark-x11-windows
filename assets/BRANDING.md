# AttackShark X11 Windows brand assets

Supplied by the user on 2026-12-03 for use in AttackShark X11 Windows. No separate license statement accompanied these files.

- attackshark-x11-windows-white.svg: unchanged source logo from the user.

- icon.ico: transparent, centered logo rasterizations at 16/20/24/32/48/64/128/256 pixels for Windows executable resources.

- tray/: all 104 unchanged SVGs from openshark-tray-icons-v2.zip, including 101 percentage levels, charging, disconnected and unknown.

The original SVG files remain unchanged. Starting in 1.4.2, the taskbar renderer removes the bottom text, expands the shark/ring group from 75% to full size, and trims the viewBox to 1 1 30 30. The 29.5-unit outer ring fills roughly 98% of the available icon width; the small margin preserves the stroke. Percentage stays in the tooltip. Unknown telemetry uses a dashed gray ring, distinct from an empty zero-percent ring. src/icon.rs converts normalized pathLength=100 circle dash values into actual circumference units before rendering because usvg 0.47 does not apply that normalization. Font loading is cached once, and the tray icon is rerendered only on displayed-state changes. Taskbar artwork retains the supplied palette. Version 1.5.0 separately adds the custom popup using code-native controls and embedded charcoal/dot background artwork.

Tiny text, light taskbar contrast and native appearance await manual acceptance. SVG text uses Arial with sans-serif fallback. A white silhouette is used exactly as supplied.

Version 1.6.0 renders semantic ring colors: red 0–5%, amber 6–20%, green above 20%, blue charging, amber dashed unknown and gray disconnected. Original SVG source assets remain unchanged. The shared settings icon is an app-authored symmetric cog.

Version 1.6.1 prunes unused legacy fin/generic-mouse/battery SVGs and unused UI edit/more/mountain glyphs. The active logo, Windows ICO, all 104 tray-state/percentage SVGs and used UI vectors remain embedded. Photo provenance is separate in mouse/SOURCES.md.

Version 1.7.1 uses the user-supplied Low Tide palette and app-authored thin-wave SVG backgrounds. The old mountain/ASCII/dot decoration is replaced by wave paths; logo geometry, mouse photos and semantic tray ring states are unchanged. See docs/visual-theme.md.

Version 1.7.2 applies the supplied Snow Country glass specification: Snow E0E4EB, Frost C7CDD4, Silver 9BA2AC, Slate 59606B and Charcoal 252A32. Static app-authored ASCII backgrounds replace Low Tide waves. Existing tray state rendering now uses neutral silver healthy/charging, restrained lavender wireless in the app, and amber/red warning/critical. Logo geometry and source tray SVGs are unchanged. See docs/visual-theme.md.

Version 1.8.1 adds `tray/numeric/`: 205 unchanged user-supplied SVGs from openshark-numeric-tray-icons.zip (2026-12-04). The 101 normal numbers, 101 charging numbers, charging-unknown, unknown and disconnected variants use Inter SemiBold outlines with no external font dependency. These assets were supplied for dark taskbars; light-taskbar contrast remains a manual check. Runtime warning colors follow existing semantic thresholds; charging retains the supplied lavender underline.

Version 1.9.0 adopts the user-supplied Lunar Glass design references. `ui/lunar-backdrop.svg` contains the static six-percent ASCII atmospheric base; curved reflections, orbital halo and accurate top mouse outline are decoded from the supplied screens. Highlighted button paths, a subtle white-body variant and a heavier tiny thumbnail derive from that outline. `assets/fonts/` bundles Inter and JetBrains Mono under the OFL files in `licenses/`. Lucide outlines use a 1.75 px stroke. The original brand SVG is unchanged. See design-reference/README.md and docs/visual-theme.md for provenance and native rendering adaptations.

Segmented battery icons were supplied in openshark-segmented-battery-icons.zip on 2026-12-06. The four SVGs in ui/battery/ are byte-identical copies; no separate license statement was supplied. Display ranges follow the accompanying legend. Existing taskbar icon assets remain unchanged.

The v2 project name is `attackshark-x11-windows`. The retained shark emblem was originally supplied as `openshark-white.svg`; its artwork is unchanged under the new asset filename.

Repository presentation assets live in `docs/images/`: a charcoal rendering of the unchanged shark path, an approved AI-generated tray/taskbar illustration, and an editable SVG/PNG social card. The illustration is labeled separately from native fixture screenshots. See `docs/images/SOURCES.md` for provenance.
