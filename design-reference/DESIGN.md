---
name: "OpenShark — Lunar Glass Design System"
description: "Precision dark glassmorphism design system for OpenShark, an open-source Attack Shark X11 mouse configuration studio."
---

## Overview

OpenShark — Lunar Glass is a precision hardware control studio aesthetic derived from the Snow Country color palette. It pairs deep charcoal negative space, smoked and elevated frosted glass surfaces, satin aluminum active controls, and an orbital silver-white halo with restrained lavender accents. The interface communicates industrial design, optical precision, and engineering clarity rather than generic gaming RGB tropes.

## Colors

The palette is predominantly monochromatic with a cool temperature across charcoal, slate, and silver-white tones. Lavender (`#B9A5F5`) is reserved selectively for active states, selected controls, and primary actions. Normal connection states use Snow White (`#E0E4EB`) indicators with descriptive labels rather than green.

```yaml
colors:
  snow-white: "#E0E4EB"
  frost-silver: "#C7CDD4"
  titanium-silver: "#9BA2AC"
  slate: "#59606B"
  charcoal: "#252A32"
  deep-space: "#101319"
  obsidian: "#14171D"
  dark-glass: "#1B2029"
  smoked-glass: "#252A32"
  elevated-glass: "#303641"
  illuminated-glass: "#454D5C"
  text-primary: "#F1F3F7"
  text-secondary: "#C7CDD4"
  text-muted: "#9BA2AC"
  text-disabled: "#656C77"
  lavender-highlight: "#D5C5FF"
  lavender-primary: "#B9A5F5"
  lavender-secondary: "#A38AE8"
  lavender-deep: "#8065C4"
  normal: "#E0E4EB"
  warning: "#E8B76A"
  critical: "#F06B70"
  unknown: "#9BA2AC"
  dark:
    primary: "#B9A5F5"
    on-primary: "#101319"
    secondary: "#A38AE8"
    on-secondary: "#101319"
    surface: "#101319"
    on-surface: "#F1F3F7"
    surface-container: "#1B2029"
    surface-container-high: "#252A32"
    surface-container-highest: "#303641"
    on-surface-variant: "#C7CDD4"
    outline: "#59606B"
    outline-variant: "#454D5C"
```

## Typography

**Inter** serves as the primary UI typeface for headings, labels, and body copy, paired with **JetBrains Mono** for technical measurements, DPI stages, polling rates, and macro delays. All numerical readouts use `tabular-nums` for vertical alignment.

Icons: Lucide

```yaml
typography:
  display-lg:
    fontFamily: "Inter"
    fontSize: 32px
    fontWeight: 600
    lineHeight: 38px
    letterSpacing: -0.5px
  headline-lg:
    fontFamily: "Inter"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 34px
    letterSpacing: -0.35px
  title-lg:
    fontFamily: "Inter"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 24px
    letterSpacing: -0.15px
  title-md:
    fontFamily: "Inter"
    fontSize: 16px
    fontWeight: 500
    lineHeight: 22px
    letterSpacing: -0.1px
  body-md:
    fontFamily: "Inter"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 19px
    letterSpacing: 0px
  label-md:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0.1px
  label-sm:
    fontFamily: "Inter"
    fontSize: 10px
    fontWeight: 600
    lineHeight: 14px
    letterSpacing: 1.2px
  mono-lg:
    fontFamily: "JetBrains Mono"
    fontSize: 28px
    fontWeight: 500
    lineHeight: 32px
    letterSpacing: -0.5px
  mono-md:
    fontFamily: "JetBrains Mono"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "JetBrains Mono"
    fontSize: 11px
    fontWeight: 400
    lineHeight: 14px
    letterSpacing: 0.4px
```

## Layout & Spacing

Desktop studio layout uses a persistent 220px smoked-glass left navigation rail paired with a fluid main workspace canvas (1280px–1440px viewport). Spacing follows a strict 4px/8px base rhythm across cards, control groups, and section gaps.

```yaml
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 20px
  2xl: 24px
  3xl: 32px
  4xl: 40px
```

## Elevation & Depth

Hierarchy is established through four distinct translucent glass materials and a satin aluminum finish layered over an atmospheric multi-layer dark charcoal canvas:

- **Standard Smoked Glass:** Primary module cards (`backdrop-filter: blur(24px)`, `1px solid rgba(224, 228, 235, 0.15)`, top inner specular highlight `rgba(255, 255, 255, 0.12)`).
- **Elevated Glass:** Active navigation pills, floating popovers, and primary studio shells (`backdrop-filter: blur(32px)`, `1px solid rgba(224, 228, 235, 0.25)`).
- **Recessed Glass:** Well containers, input fields, and nested track backgrounds (`rgba(10, 13, 18, 0.36)`, `1px solid rgba(224, 228, 235, 0.09)`, inset shadow).
- **Selected Lavender Glass:** Active DPI stages, selected button assignments, and active macro rows (`rgba(185, 165, 245, 0.22)` to `rgba(128, 101, 196, 0.08)`, `1px solid rgba(185, 165, 245, 0.65)`).
- **Satin Aluminum Finish:** Prominent neutral active states such as the active polling rate segment (`#E0E4EB` to `#9BA2AC` linear gradient with `#252A32` dark charcoal text).
- **Atmospheric Layers:** Deep charcoal foundation, soft upper-left silver radial illumination, large curved orbital reflections, subtle 3–10% opacity ASCII microtexture behind content, and the signature silver-white orbital halo behind the Attack Shark X11 mouse.

## Shapes

Geometry balances precision-machined rounded rectangles (`10px`–`18px`) with circular technical dials (`50%`) and selective pill capsules for status pills and segmented controls.

```yaml
rounded:
  sm: 6px
  DEFAULT: 10px
  md: 14px
  lg: 18px
  xl: 24px
  full: 9999px
```

## Motion & Micro-interaction

Transitions are crisp, tactile, and restrained (`120ms`–`200ms`). The orbital halo is static by default; avoid continuously rotating rings, pulsing lights, or exaggerated scaling.

```yaml
motion:
  state-change:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-enter:
    duration: 200ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-exit:
    duration: 120ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## Voice & Content Strategy

Copy is concise, technical, and matter-of-fact. Use sentence case for navigation items, section titles, and button labels (`Button assignments`, `Automatic sync`, `New Macro`). Technical metadata uses uppercase tracking (`POINTER RESOLUTION CONTROL`, `ATTACK SHARK X11`). Connection states are communicated with silver indicators and descriptive labels (`Connected · 2.4 GHz · 87%`).

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Slider** → `@components/slider.html` — `slider-continuous`, `slider-discrete`, `slider-range`
- **Toggle** → `@components/toggle.html` — `toggle-standard`, `toggle-label`, `toggle-description`
- **Typography** → `@components/typography.html` — `typography-display`, `typography-body`, `typography-label`

## Do's and Don'ts

- **Do** keep the interface predominantly charcoal, slate, frost silver, and snow white, using lavender strictly for active/selected states and primary actions.
- **Do** use silver indicators (`#E0E4EB`) with descriptive labels for normal connection states.
- **Do** preserve the real Attack Shark X11 capabilities (5 onboard profile slots, 8 DPI stages, 125/250/500/1000 Hz polling rate, 5 programmable buttons).
- **Don't** use green for normal connection states, neon blue/teal, RGB rainbow glows, or aggressive gaming typography.
- **Don't** apply identical glass intensity to every surface; vary opacity, blur, and inner highlights to maintain clear hierarchy.
