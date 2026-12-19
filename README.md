# FDM Mounts & Hardware for SolidCraft

![FDM Mounts & Hardware for SolidCraft](images/workshop-card.png)

Clean-room Rust/WebAssembly plugin for **SolidCraft** adding **9 print-ready hardware & mounting tools** for FDM 3D printing — built as the companion plugin to **[FDM Toolkit](https://github.com/Hainlein4711/solidcraft-fdm-toolkit)**.

- **One ribbon drop-down**, **FDM Mounts** in the **Model** tab: magnet pockets, keyhole and slotted holes, zip-tie anchors, PCB/fan/NEMA/VESA mount patterns, PCB snap clips, sliding dovetails, bearing seats & D-shafts, and connector panel cutouts.
- **Persistent fit clearance**: set your printer's per-side fit clearance once via **Default fit clearance** and reuse it across all hardware tools (or override per feature). Calibrated with FDM Toolkit's tolerance test? Enter half of its saved value: the Toolkit saves the difference in diameter.
- **Bilingual**: English (default) and German (`Plugin language`), matching *FDM Toolkit*.

---

## Install

1. **Via SolidCraft Workshop** *(recommended)*: Open **[FDM Mounts & Hardware on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts)** and click **Open in SolidCraft**.
2. **Install from URL**: in SolidCraft open **Plugins -> Install from URL** and paste the latest release ZIP URL from [Releases](https://github.com/Hainlein4711/solidcraft-fdm-mounts/releases/latest) (`fdm-mounts-0.1.0.zip`).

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
| `panel-cutout` | **Panel cutout** | Enclosure cutouts for switches, power, USB & displays (+ mounting holes) | `kcd1`, `iec-c14`, `usb-c`, `usb-a`, `micro-usb`, `hdmi`, `rj45`, `keystone`, `xt60`, `xt30`, `dc-5521`, `toggle-6mm`, `banana-4mm`, `pg7`/`pg9`/`m12`/`gx16`, `oled-096`, `lcd-1602`, `custom-*` |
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

Cuts enclosure openings with saved clearance: `kcd1` rocker switch, `usb-c` (stadium profile), `usb-a`, `micro-usb`, `rj45`, `xt60` (polarized beveled), `dc-5521`, `pg7`/`pg9`/`m12`/`gx16` round glands, `oled-096` (with optional M2 holes), `lcd-1602` (with optional M2.5 holes), `custom-rect`, `custom-round`.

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

## Feedback

- Found a bug, missing a connector/board preset, or printed something with FDM Mounts & Hardware? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-fdm-mounts/issues).

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

FDM Mounts & Hardware is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your 3D printing projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

Dual-licensed under **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`).
