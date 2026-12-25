# FDM Mounts & Hardware for SolidCraft

![FDM Mounts & Hardware for SolidCraft](images/workshop-card.png)

Clean-room Rust/WebAssembly plugin for **SolidCraft** adding **9 print-ready hardware & mounting tools** for FDM 3D printing — built as the companion plugin to **[FDM Toolkit](https://github.com/Hainlein4711/solidcraft-fdm-toolkit)**.

- **One ribbon drop-down**, **FDM Mounts** in the **Model** tab: magnet pockets, keyhole and slotted holes, zip-tie anchors, PCB/fan/NEMA/VESA mount patterns, PCB snap clips, sliding dovetails, bearing seats & D-shafts, and connector panel cutouts.
- **Persistent fit clearance**: set your printer's per-side fit clearance once via **Default fit clearance** and reuse it across all hardware tools (or override per feature). Calibrated with FDM Toolkit's tolerance test? Enter half of its saved value: the Toolkit saves the difference in diameter.
- **Bilingual**: English (default) and German (`Plugin language`), matching *FDM Toolkit*.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

Tools that change an existing part work on it as it is when you run them: if you change the part later, run the tool again (SolidCraft does not re-run plugin tools when earlier features change).

---

## Install

1. **Via SolidCraft Workshop** *(recommended)*: Open **[FDM Mounts & Hardware on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts)** and click **Open in SolidCraft**.
2. **Install from URL**: in SolidCraft open **Plugins -> Install from URL** and paste `Hainlein4711/solidcraft-fdm-mounts`. SolidCraft fetches the latest release from [Releases](https://github.com/Hainlein4711/solidcraft-fdm-mounts/releases/latest).

---

## Tools at a Glance

| Tool | In the FDM Mounts drop-down | What it creates | Presets / Modes |
|---|---|---|---|
| `magnet-pocket` | **Magnet pocket** | Open press-fit or embedded neodymium magnet pockets + optional vent hole | `6x2`..`15x3`, `10x5x2`, `20x5x2`, `custom` / `open`, `embedded` |
| `keyhole-slot` | **Keyhole slot** | Stepped screw-head & shank keyhole slots for wall mounting | `M3`–`M6`, `custom` |
| `zip-tie-anchor` | **Zip-tie anchor** | 45° printable cable-tie bridges or flush recessed U-channels | `2.5`, `3.6`, `4.8`, `7.6`, `custom` / `raised`, `recessed` |
| `mount-pattern` | **Mount pattern** | Standard board, fan, motor & VESA hole/boss grids (+ optional fan cutout) | `rpi-full`, `rpi-zero`, `rpi-pico`, `arduino-uno`, `fan-40/60/80/120`, `nema-17`, `vesa-75/100`, `custom-grid` |
| `dovetail-joint` | **Dovetail joint** | Sliding dovetail sockets & pins with perpendicular flank clearance | `socket`, `pin` |
| `bearing-seat` | **Bearing seat** | Stepped radial/linear bearing seats with relief shoulder, or D-shaft bores | `608`, `6000`, `625`..`623`, `MR105`, `MR128`, `6700`, `6800`, `LM8UU`, `LM10UU`, `d-shaft-5/6/8`, `custom-*` |
| `panel-cutout` | **Panel cutout** | Enclosure cutouts for switches, power, USB, D-sub, audio, RF, LEDs, pots & displays (+ optional mounting or tab holes) | 32 presets from `kcd1` to `pot-9.5mm` (listed below), `custom-rect`, `custom-round` |
| `slotted-hole` | **Slotted hole** | Adjustable mounting slots with optional stepped head counterbore | `M2`–`M8`, `custom` |
| `pcb-snap-clip` | **PCB snap clip** | Screwless snap-in PCB retention clips with 45° catch hook | `0.8`–`4.0 mm` PCB |
| `clearance` | **Default fit clearance** | Saves or resets your default per-side clearance in user storage | Default `0.2 mm` |
| `language` | **Plugin language** | Switches runtime messages & hints between English and German | `en`, `de` |

---

## Tool Details

### 1. Magnet Pocket (`magnet-pocket`)
![Magnet pocket](images/magnet-pocket.png)

Cuts cylindrical or rectangular magnet pockets on flat faces:
- **Presets**: `6x2`, `6x3`, `8x2`, `8x3`, `10x2`, `10x3`, `12x3`, `15x3`, `10x5x2`, `20x5x2`, or `custom-round` / `custom-rect`.
- **`open` mode**: pocket on the face with optional entry chamfer and optional 2 mm rear vent/push-out hole.
- **`embedded` mode**: closed internal cavity at `cover_thickness` below the picked face for pause-at-layer insertion.

### 2. Keyhole Slot (`keyhole-slot`)
![Keyhole slot](images/keyhole-slot.png)

Cuts a stepped keyhole wall-mount slot in three stages: entry hole, narrow front shank slot, and wide rear head undercut chamber (`M3`–`M6` or `custom`, rotatable via `angle`).

### 3. Zip-Tie Anchor (`zip-tie-anchor`)
![Zip-tie anchor](images/zip-tie-anchor.png)

- **`raised`**: adds a 45° self-supporting trapezoidal saddle bridge on a flat face and cuts the cable-tie tunnel through it.
- **`recessed`**: cuts a flush U-channel under the surface (two entry pockets + deeper bridge tunnel) for snag-free cable routing.

### 4. Mount Pattern (`mount-pattern`)
![Mount pattern](images/mount-pattern.png)

Places standardized hole/standoff grids centered on a picked point:
- **Boards**: `rpi-full` (58×49 mm), `rpi-zero` (58×23 mm), `rpi-pico` (47×11.4 mm), `arduino-uno`.
- **Fans, Motors & VESA**: `fan-40`, `fan-60`, `fan-80`, `fan-120` (with optional `center_cutout` fan opening), `nema-17`, `vesa-75`, `vesa-100`, or `custom-grid`.
- **Hole styles**: `insert-boss` (standoff + 45° base flare + heat-set hole), `heat-set-hole`, or `clearance-hole`.

### 5. Dovetail Joint (`dovetail-joint`)
![Dovetail joint](images/dovetail-joint.png)

Creates mating sliding dovetail `socket` cuts or `pin` joins along any flat face, applying exact perpendicular flank clearance (`clearance / cos(taper_angle)`).

### 6. Bearing Seat & D-Shaft (`bearing-seat`)
![Bearing seat](images/bearing-seat.png)

- **Bearing seats**: `608`, `6000`, `625`, `624`, `623`, `MR105`, `MR128`, `6700`, `6800`, `LM8UU`, `LM10UU`, `custom-bearing` — precision bore with inner relief shoulder so the outer race seats cleanly without rubbing the inner race.
- **D-shaft bores**: `d-shaft-5`, `d-shaft-6`, `d-shaft-8`, `custom-d-shaft` — subtracts a cylindrical tool trimmed to exact flat height for backlash-free motor/knob shafts.

### 7. Panel Cutout (`panel-cutout`)
![Panel cutout](images/panel-cutout.png)

Cuts an enclosure opening for a standard part at each picked point of a flat face. The fit clearance (saved default, or the **Fit clearance** field) is added on every side; **Rotation** turns the opening in the face. **Add mounting holes** also drills the extra holes a preset lists below (off by default). The dialog shows the chosen part and its size under the preset, in the plugin language.

| Group | Presets (opening before fit clearance) |
|---|---|
| Switches & power | `kcd1` rocker switch 19.2 × 13 mm, `toggle-6mm` Ø 6.3 mm, `tact-12mm` 12 mm push button Ø 12.2 mm, `iec-c14` power inlet 27.5 × 20 mm with beveled corners (+ 2 × M3 holes 40 mm apart), `dc-5521` barrel jack Ø 11 mm, `xt60` 15.8 × 8.1 mm and `xt30` 10.5 × 5.4 mm (polarized, beveled), `banana-4mm` Ø 8 mm |
| USB & network | `usb-c` 9 × 3.2 mm (rounded ends), `usb-a` 14.5 × 7 mm, `micro-usb` 8 × 3 mm, `hdmi` 15 × 5.5 mm, `rj45` 16 × 13.5 mm, `keystone` 14.7 × 19.3 mm |
| D-sub (connector fitted from behind the panel) | `de9` 20.5 × 11.4 mm, `da15` 28.8 × 11.4 mm, `db25` 42.5 × 11.4 mm: D-shaped, wide end up, sides at 10° (+ 2 × Ø 3.2 mm holes 25 / 33.3 / 47 mm apart) |
| Audio | `xlr-d` XLR panel connector in the common D-series housing, Ø 23.6 mm (+ 2 × Ø 3.2 mm holes on one diagonal of a 19 × 24 mm pattern: upper left and lower right as seen on the picked face), `jack-3.5` 3.5 mm jack with M6 thread Ø 6.2 mm, `jack-6.35` 6.35 mm jack with 3/8" thread Ø 9.7 mm |
| RF bulkheads (D-hole, so the connector cannot turn) | `bnc` Ø 9.7 mm with the flat 8.9 mm from the far side, `sma` Ø 6.5 mm with the flat 6 mm from the far side; the flat is on the right, turn it with **Rotation** |
| LEDs & potentiometers | `led-3mm` clip holder Ø 4.5 mm, `led-5mm` clip holder Ø 6.5 mm, `pot-7mm` M7 bushing Ø 7.2 mm (+ tab hole Ø 2.5 mm, 7.8 mm above the shaft), `pot-9.5mm` 3/8" bushing Ø 9.7 mm (+ tab hole Ø 2 mm, 7.9 mm above the shaft) |
| Cable glands & round connectors | `pg7` Ø 12.5 mm, `pg9` Ø 15.2 mm, `m12` Ø 12 mm, `gx16` Ø 16 mm |
| Displays | `oled-096` window 26 × 14 mm (+ 4 × M2 holes), `lcd-1602` window 72 × 25 mm (+ 4 × M2.5 holes) |
| Your own size | `custom-rect` (**Width**, **Height**), `custom-round` (**Diameter**) |

Sizes come from standards and makers' recommended panel holes where those exist (D-sub openings and hole spacing after CECC 75301-802; XLR D-series, BNC, SMA and LED clip holder drawings), otherwise from common panel-mount practice. Parts differ between makers: check the drawing of the part you bought and use `custom-rect` / `custom-round` when it differs. The potentiometer tab position varies most; if yours does not match, leave **Add mounting holes** off and drill the tab hole by hand.

### 8. Slotted Hole (`slotted-hole`)
![Slotted hole](images/slotted-hole.png)

Cuts adjustable mounting slots (`M2`–`M8` or `custom`) on flat faces with optional stepped screw-head counterbore.

### 9. PCB Snap Clip (`pcb-snap-clip`)
![PCB snap clip](images/pcb-snap-clip.png)

Places screwless snap-in PCB retention clips with a 45° catch hook and configurable standoff height (`0.8`–`4.0 mm` PCB thickness).

---

## Companion Plugin

Looking for heat-set insert holes, DIN 934/562 nut pockets & side slots, print orientation, overhang preflight, printer splitting, snap-fits, flexures, hinges, knurls, or tolerance calibration?
-> Install **[FDM Toolkit](https://github.com/Hainlein4711/solidcraft-fdm-toolkit)**!

---

## Works well with

- **[KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import)** — Import `.kicad_pcb` boards to align panel cutouts and snap clips with real connector positions.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Start with a parametric enclosure and customize it with cutouts, magnets, and clips.
- **[Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts)** — Place accurate dev boards, fans, and displays before cutting mounting features.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Pair hardware mounts with heat-set inserts, nut pockets, and preflight checks.
- **[Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs)** — Drilling templates for keyhole slots and mounting holes.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

- Found a bug, missing a connector/board preset, or printed something with FDM Mounts & Hardware? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-fdm-mounts/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

FDM Mounts & Hardware is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your 3D printing projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

Dual-licensed under **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`).
