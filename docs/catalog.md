# Mechanical catalog

All coordinates and dimensions are in millimetres. Each model has a fixed coordinate frame. Positions refer to the local frame before applying the insertion offset.

Published dimensions are numeric values stated in a source or derived directly from those values. Drawing estimates, photo estimates and planning assumptions indicate approximate geometry. Each part records independent XY and Z evidence. The original records are in [catalog/](../catalog/). No physical units were measured for this release.

## Pi 4 with fan-equipped PoE HATs

Both HAT variants are registered to the four Pi 4 mounting holes. The selected gap measures from the top face of the Pi PCB to the underside of the HAT PCB. The reference stack uses a 1.6 mm PCB thickness for each PCB. Fan height includes the screw-head envelope. These are planning dimensions and they can be changed before inserting a stack. The stack is aligned with the Pi 4 coordinate frame.

| Assembly | Default gap | Fan envelope | Transformer envelope | Estimated overall X × Y × Z | Z span |
|---|---:|---:|---:|---|---|
| Raspberry Pi 4B + PoE HAT | 8 | 8.5 | 7 | 88 × 59 × 21.5 | -1.8 to 19.7 |
| Raspberry Pi 4B + PoE+ HAT | 9 | 8.5 | 6.5 | 88.3 × 59 × 22.5 | -1.8 to 20.7 |

- **Raspberry Pi 4B + PoE HAT.** A distributor lists 8 mm standoffs for the revised PoE HAT. The model uses a provisional 5.5 mm round spacer envelope. [Distributor](https://core-electronics.com.au/raspberry-pi-poe-hat-official.html).
- **Raspberry Pi 4B + PoE+ HAT.** The default 9 mm spacer gap is based on a community report. The model uses a provisional 5.5 mm round spacer envelope. [Community report](https://forums.pimoroni.com/t/official-raspberry-pi-poe-hat-shorts-out-on-pi-3b/19416).

Use the models to check enclosure walls, standoff placement and the space above the fans. Connector access for both stacks uses the Pi 4 ports. Cable bend radius and airflow depend on the final assembly.

## Products

| Product | Size reference |
|---|---|
| [M5Stack Dial (K130)](#m5stack-dial-k130) | Ø51 x 32.3 mm; Ø45 panel |
| [M5Stack Dial v1.1 (K130-V11)](#m5stack-dial-v11-k130-v11) | Ø51 x 32.3 mm; Ø45 panel |
| [M5Stack ATOM Lite (C008)](#m5stack-atom-lite-c008) | 24 x 24 x 9.5 mm |
| [M5Stack ATOM Matrix (C008-B)](#m5stack-atom-matrix-c008-b) | 24 x 24 x 13.8 mm |
| [M5Stack Unit Angle (U005)](#m5stack-unit-angle-u005) | 24 x 32 x 22.3 mm drawing |
| [M5Stack Unit HEX (A045)](#m5stack-unit-hex-a045) | 36 x 31.2 x 6.95 mm drawing |
| [M5Stack Atomic Motion Base (A090)](#m5stack-atomic-motion-base-a090) | 24 x 75.4 mm; ~25.6 high with cell |
| [Raspberry Pi 4 Model B](#raspberry-pi-4-model-b) | 85 x 56 mm PCB |
| [Raspberry Pi PoE HAT](#raspberry-pi-poe-hat) | 65 x 56.5 mm PCB |
| [Raspberry Pi PoE+ HAT](#raspberry-pi-poe-hat-1) | 65 x 56.5 mm PCB |
| [Espressif ESP32-DevKitC V4 (WROOM-32 family)](#espressif-esp32-devkitc-v4-wroom-32-family) | 27.94 x 48.26 mm PCB |
| [Espressif ESP32-S3-DevKitC-1 v1.1 (WROOM-1)](#espressif-esp32-s3-devkitc-1-v11-wroom-1) | 25.4 x 62.74 mm PCB |
| [Espressif ESP32-WROOM-32E module](#espressif-esp32-wroom-32e-module) | 18 x 25.5 x 3.1 mm |
| [M5Stack AtomS3-Lite](#m5stack-atoms3-lite) | 24 x 24 x 9.5 mm |
| [M5Stack AtomS3 (C123)](#m5stack-atoms3-c123) | 24 x 24 x 12.9 mm |
| [M5Stack Core2 v1.1](#m5stack-core2-v11) | 54 x 54 x 16.5 mm |
| [M5Stack Basic v2.6 (K001-V26)](#m5stack-basic-v26-k001-v26) | 54 x 54 x 17.2 mm max |
| [M5Stack StickC Plus2](#m5stack-stickc-plus2) | 24 x 48 x 13.5 mm |
| [Raspberry Pi 5](#raspberry-pi-5) | 85 x 56 mm PCB |
| [Raspberry Pi Pico Rev3](#raspberry-pi-pico-rev3) | 21 x 51 x 1 mm PCB |

### M5Stack Dial (K130)

Front Ø51, overall 32.3 deep, Ø45 ±0.2 panel cutout, panel 0–6 thick, retainer 5 thick. Panel front Z=0; head +14.6, rear -17.7. USB-C -Y; Grove A/B and power rear -Z. Rear opening profiles are drawing estimates.

Center of the recommended panel hole (0,0,0). Z=0 is the finished front panel face. Looking at the dial face, arrow up points +Y, USB-C -Y; rear view reflects X.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Panel opening | (0, 0) | 45 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C cable access | -Y | -22 | (-5, -14.2) → (5, -9.5) | Drawing estimate |
| Grove A rear access | -Z | -14.2 | (-19.5, -5) → (-14.5, 5) | Drawing estimate |
| Grove B rear access | -Z | -14.2 | (14.5, -5) → (19.5, 5) | Drawing estimate |
| DC power terminal rear | -Z | -14.2 | (-4, 11) → (4, 20) | Drawing estimate |

The ring follows entered panel thickness so its bearing face is at Z=-panel thickness. Thread form, ribs and recessed details are omitted.
Access rectangles are drawing estimates. Measure rear connector and mating cable geometry when tighter tolerances matter.
Original K130 and v1.1 have separate identities; their published external drawing gives the same dimensions.

Sources

- M5Dial Japanese product PDF p.8, dated 2026-09-08. [Source](https://m5stack.oss-cn-shenzhen.aliyuncs.com/resource/docs/static/pdf/static/ja/core/M5Dial.pdf#page=8)
- Specifications, revision and port names. [Source](https://docs.m5stack.com/en/core/Dial)

### M5Stack Dial v1.1 (K130-V11)

Front Ø51, overall 32.3 deep, Ø45 ±0.2 panel cutout, panel 0–6 thick, retainer 5 thick. Panel front Z=0; head +14.6, rear -17.7. USB-C -Y; Grove A/B and power rear -Z. Rear opening profiles are drawing estimates.

Center of the recommended panel hole (0,0,0). Z=0 is the finished front panel face. Looking at the dial face, arrow up points +Y, USB-C -Y; rear view reflects X.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Panel opening | (0, 0) | 45 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C cable access | -Y | -22 | (-5, -14.2) → (5, -9.5) | Drawing estimate |
| Grove A rear access | -Z | -14.2 | (-19.5, -5) → (-14.5, 5) | Drawing estimate |
| Grove B rear access | -Z | -14.2 | (14.5, -5) → (19.5, 5) | Drawing estimate |
| DC power terminal rear | -Z | -14.2 | (-4, 11) → (4, 20) | Drawing estimate |

The ring follows entered panel thickness so its bearing face is at Z=-panel thickness. Thread form, ribs and recessed details are omitted.
Access rectangles are drawing estimates. Measure rear connector and mating cable geometry when tighter tolerances matter.
Original K130 and v1.1 have separate identities; their published external drawing gives the same dimensions.

Sources

- Official Dial v1.1 Model Size image linked from product page. [Source](https://static-cdn.m5stack.com/resource/docs/products/core/M5Dial/img-4739e0cc-227a-4f6b-9956-48915212e9c8.png)
- Specifications, revision and port names. [Source](https://docs.m5stack.com/en/core/Dial_v1.1)

### M5Stack ATOM Lite (C008)

24 x 24 x 9.5 housing. Center rear M2 reference at (12,12), depth unknown. USB-C and Grove access on -Y; rear expansion pins.

Lower-left housing corner viewed from top button/display; rear Z=0, edge with USB-C/Grove -Y.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Central M2 fixing | (12, 12) | 2 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C access | -Y | 0 | (7.3, 5.7) → (16.7, 9.5) | Drawing estimate |
| Grove access | -Y | 0 | (5.9, 0) → (18.1, 6.2) | Drawing estimate |
| Rear GPIO socket row left | -Z | 0 | (3, 2.7) → (6.2, 15.8) | Drawing estimate |
| Rear GPIO socket row right | -Z | 0 | (17.8, 2.7) → (21, 14.3) | Drawing estimate |

Solid shell envelope with approximate corner radius. Rear screw reference uses nominal M2 circle, depth unverified. Cable mating blocks are generated from reference access rectangles.

Sources

- Manufacturer Model Size drawing linked from product docs. [Source](https://m5stack.oss-cn-shenzhen.aliyuncs.com/resource/docs/products/core/ATOM%20Lite/model%20size.jpg)
- Manufacturer product size, port and mounting description. [Source](https://docs.m5stack.com/en/core/Atom-Lite?sub_id=null)

### M5Stack ATOM Matrix (C008-B)

24 x 24 x 13.8 housing. Center rear M2 reference at (12,12), depth unknown. USB-C and Grove access on -Y; rear expansion pins.

Lower-left housing corner viewed from top button/display; rear Z=0, edge with USB-C/Grove -Y.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Central M2 fixing | (12, 12) | 2 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C access | -Y | 0 | (7.3, 5.8) → (16.7, 9.4) | Drawing estimate |
| Grove access | -Y | 0 | (5.9, 0) → (18.1, 6.3) | Drawing estimate |
| Rear GPIO socket row left | -Z | 0 | (3, 2.7) → (6.2, 15.8) | Drawing estimate |
| Rear GPIO socket row right | -Z | 0 | (17.8, 2.7) → (21, 14.3) | Drawing estimate |

Solid shell envelope with approximate corner radius. Rear screw reference uses nominal M2 circle, depth unverified. Cable mating blocks are generated from reference access rectangles.

Sources

- Manufacturer Model Size drawing linked from product docs. [Source](https://m5stack-doc.oss-cn-shenzhen.aliyuncs.com/1228/c008b-model-size.pdf)
- Manufacturer product size, port and mounting description. [Source](https://docs.m5stack.com/en/core/Atom-Matrix)

### M5Stack Unit Angle (U005)

24 x 32 x 8 housing, R4. 2 x Ø5 through at (4,12) and (20,12), 16 pitch. Knob axis (12,24), Ø9.5, top Z=22.3 (spec table rounds to 22). Grove at -Y.

Housing lower-left corner looking at knob, bottom Z=0. Knob y=24, Grove -Y.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| LEGO fixing left | (4, 12) | 5 | 0 | Published |
| LEGO fixing right | (20, 12) | 5 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| Grove 4-pin access | -Y | 0 | (6.9, 2.6) → (17.1, 8) | Drawing estimate |

The knob is a simple rotating cylindrical envelope without ribs or exact shaft contour.
Table gives 22 mm total; dimension drawing gives 22.3 mm, used for geometry.

Sources

- Official Unit Angle PDF p.3, Model Size, downloaded 2026-12-22. [Source](https://m5stack.oss-cn-shenzhen.aliyuncs.com/resource/docs/static/pdf/static/en/unit/angle.pdf#page=3)
- Product size 32 x 24 x 22 and two LEGO-compatible holes. [Source](https://docs.m5stack.com/en/unit/Unit_Angle)
- User-selected U005 listing. [Source](https://shop.iothonpo.com/product/m5stack-u005/)

### Raspberry Pi 4 Model B

85 x 56 PCB, R3, 4 x Ø2.7 on 58 x 49; hole centers (3.5,3.5), (61.5,3.5), (3.5,52.5), (61.5,52.5). USB/Ethernet +X; USB-C, 2x HDMI and AV -Y; SD underside -X. PCB Z 1.6 estimated.

Origin at the lower-left PCB bounding corner, underside Z=0, viewed from the component side. USB-A/Ethernet face +X; power/HDMI face -Y.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Case mounting 1 | (3.5, 3.5) | 2.7; land Ø6 | 0 | Published |
| Case mounting 2 | (61.5, 3.5) | 2.7; land Ø6 | 0 | Published |
| Case mounting 3 | (3.5, 52.5) | 2.7; land Ø6 | 0 | Published |
| Case mounting 4 | (61.5, 52.5) | 2.7; land Ø6 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| Ethernet (RJ45) shell | +X | 88 | (38, 1.6) → (53.5, 15.1) | Drawing estimate |
| USB 3.0 pair shell | +X | 88 | (20, 1.6) → (34, 17.6) | Drawing estimate |
| USB 2.0 pair shell | +X | 88 | (1.7, 1.6) → (16.3, 17.6) | Drawing estimate |
| USB-C power shell | -Y | -1.3 | (6.9, 1.6) → (15.5, 4.8) | Drawing estimate |
| Micro-HDMI 0 shell | -Y | -1.4 | (22.4, 1.6) → (29.6, 4.6) | Drawing estimate |
| Micro-HDMI 1 shell | -Y | -1.4 | (35.9, 1.6) → (43.1, 4.6) | Drawing estimate |
| Audio AV jack shell | -Y | -2.5 | (50.5, 1.6) → (57.5, 7.6) | Drawing estimate |
| microSD card insertion | -X | 1.4 | (21.3, -1.8) → (34.1, 0) | Photo estimate |

The 85 x 56 dimension belongs to the PCB; the connectors extend beyond it.
Connector boxes occupy the outer shell including tabs and are useful for preliminary interference, including near screw holes. They do not reproduce socket cavities or loose cables.
Underside sockets and solder tails use provisional heights; small SMDs and board-revision changes are not exhaustively represented.

Sources

- Pi 4 mechanical drawing, p.1; published Z labels and dimensions. [Source](https://pip-assets.raspberrypi.com/categories/545-raspberry-pi-4-model-b/documents/RP-008343-DS-1-raspberry-pi-4-mechanical-drawing.pdf)
- Adafruit product 4296 underside image; board outline calibration. [Source](https://cdn-shop.adafruit.com/970x728/4296-12.jpg)
- Side/connector photographs for identification. [Source](https://www.adafruit.com/product/4296)

### Raspberry Pi PoE HAT

65 x 56.5 PCB, 4 x Ø2.75 on 58 x 49; 25 x 25 fan. Fan and transformer heights are photo estimates. Default stock spacer planning value 8 mm; use measured gap and heights.

As mounted on Pi 4, lower-left HAT PCB bounding corner, underside Z=0; GPIO +Y. Holes register to Pi 4 without X/Y shift.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| HAT mount 1 | (3.5, 3.5) | 2.75; land Ø6.2 | 0 | Published |
| HAT mount 2 | (61.5, 3.5) | 2.75; land Ø6.2 | 0 | Published |
| HAT mount 3 | (3.5, 52.5) | 2.75; land Ø6.2 | 0 | Published |
| HAT mount 4 | (61.5, 52.5) | 2.75; land Ø6.2 | 0 | Published |

The drawing is a plan view; fan, transformer and underside Z geometry are approximate planning aids. Fan height includes screw-head envelope.
Hardware revisions and spacer kits differ. Use the measured spacer gap and fan/transformer heights for enclosure sizing, and allow clearance for fan airflow and wiring.

Sources

- Original HAT mechanical drawing p.1 incl. mounting-hole notes. [Source](https://pip-assets.raspberrypi.com/categories/668-raspberry-pi-poe-hat/documents/RP-008319-DS-1-poe-hat-mechanical-drawing.pdf)
- Adafruit angled photo 3953-01, 25 mm fan used only for approximate height. [Source](https://cdn-shop.adafruit.com/970x728/3953-01.jpg)
- Adafruit assembled view [Source](https://cdn-shop.adafruit.com/970x728/3953-03.jpg)
- Distributor lists 8 mm standoffs. [Source](https://core-electronics.com.au/raspberry-pi-poe-hat-official.html)
- Compatible with Pi 4 and Pi 3B+; 25 mm fan. [Source](https://www.raspberrypi.com/products/poe-hat/)
- Adafruit back-top image 3953-06, reflected X; board x=142..542, y=190..536 px. [Source](https://cdn-shop.adafruit.com/970x728/3953-06.jpg)
- SUNON MF25060V2-1000U-A99 fan family, matching the photographed label. Drawing thickness 6.5 ±0.3. [Source](https://www.sunon.com/jp/MANAGE/Docs/WEBCONT/Files/1750/DC%20Fan_20250731%28255-E%29_%E7%B6%B2%E9%A0%81%E7%94%A8.pdf#page=18)

### Raspberry Pi PoE+ HAT

65 x 56.5 PCB, 4 x Ø2.75 on 58 x 49; 25 x 25 fan. Fan and transformer heights are photo estimates. Default stock spacer planning value 9 mm; use measured gap and heights.

As mounted on Pi 4, lower-left HAT PCB bounding corner, underside Z=0; GPIO +Y. Holes register to Pi 4 without X/Y shift.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| HAT mount 1 | (3.5, 3.5) | 2.75; land Ø6 | 0 | Published |
| HAT mount 2 | (61.5, 3.5) | 2.75; land Ø6 | 0 | Published |
| HAT mount 3 | (3.5, 52.5) | 2.75; land Ø6 | 0 | Published |
| HAT mount 4 | (61.5, 52.5) | 2.75; land Ø6 | 0 | Published |

The drawing is a plan view; fan, transformer and underside Z geometry are approximate planning aids. Fan height includes screw-head envelope.
Hardware revisions and spacer kits differ. Use the measured spacer gap and fan/transformer heights for enclosure sizing, and allow clearance for fan airflow and wiring.

Sources

- Product brief physical specification, p.4. [Source](https://pip-assets.raspberrypi.com/categories/748-raspberry-pi-poe-hat/documents/RP-008321-DS-1-poe-plus-hat-product-brief.pdf#page=4)
- Adafruit side photo 5058-07, extra stacking header is visible; estimate height above HAT PCB only. [Source](https://cdn-shop.adafruit.com/970x728/5058-07.jpg)
- Adafruit assembled view [Source](https://cdn-shop.adafruit.com/970x728/5058-11.jpg)
- Community-reported 9 mm stock spacers; manufacturer does not label their length. [Source](https://forums.pimoroni.com/t/official-raspberry-pi-poe-hat-shorts-out-on-pi-3b/19416)
- Compatible with Pi 4 and Pi 3B+; 25 mm fan. [Source](https://www.raspberrypi.com/products/poe-plus-hat/)
- Adafruit back-top image 5058-05, reflected X; board x=107..663, y=114..595 px. [Source](https://cdn-shop.adafruit.com/970x728/5058-05.jpg)
- Independent review identifies pictured ADDA AD0205MX-K59 and reports 25 x 25 x 6 mm fan. [Source](https://www.martinrowan.co.uk/2021/06/raspberry-pi-poe-hat-review-part-1/)

### Espressif ESP32-DevKitC V4 (WROOM-32 family)

27.94 x 48.26 PCB; 19 contacts per row at 2.54 pitch, 25.40 between rows. Antenna overhang 6.04. No mounting holes in this board drawing. Header and USB heights are provisional.

PCB lower-left viewed from component side; underside Z=0, antenna +Y and USB -Y. Selected WROOM module version, male pin header envelope.

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| Micro-USB access | -Y | -0.9 | (10.1, 1.6) → (17.8, 4.8) | Drawing estimate |

Official Espressif board version only. Generic clone boards differ dramatically in outline and connector positioning.
Header and USB heights, antenna stack, button Z and board thickness are estimates/assumptions. Mounting bores are absent from these drawings; electrical pin centers are a separate sketch.

Sources

- Manufacturer dimension view, no PCB thickness or connector height labels. [Source](https://dl.espressif.com/dl/schematics/esp32_devkitc_v4_dimensions.pdf)
- Espressif module physical dimensions, WROOM antenna version. [Source](https://documentation.espressif.com/esp32-wroom-32e_esp32-wroom-32ue_datasheet_en.pdf#page=40)
- Board revision and pin rows. [Source](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32/esp32-devkitc/user_guide.html)

### Espressif ESP32-S3-DevKitC-1 v1.1 (WROOM-1)

25.4 x 62.74 PCB; 22 contacts per row at 2.54 pitch, 22.86 between rows. Antenna overhang ≈6.3. No mounting holes in this board drawing. Header and USB heights are provisional.

PCB lower-left viewed from component side; underside Z=0, antenna +Y and USB -Y. Selected WROOM module version, male pin header envelope.

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| UART Micro-USB access | -Y | -0.9 | (2, 1.6) → (10.1, 4.8) | Drawing estimate |
| USB Micro-USB access | -Y | -0.9 | (15.4, 1.6) → (23.5, 4.8) | Drawing estimate |

Official Espressif board version only. Generic clone boards differ dramatically in outline and connector positioning.
Header and USB heights, antenna stack, button Z and board thickness are estimates/assumptions. Mounting bores are absent from these drawings; electrical pin centers are a separate sketch.

Sources

- Manufacturer dimension view, no PCB thickness or connector height labels. [Source](https://dl.espressif.com/dl/schematics/PCB_ESP32-S3-DevKitC-1_V1.1_20220429.pdf#page=3)
- Espressif module physical dimensions, WROOM antenna version. [Source](https://www.espressif.com/sites/default/files/documentation/esp32-s3-wroom-1_wroom-1u_datasheet_en.pdf)
- Board revision and pin rows. [Source](https://docs.espressif.com/projects/esp-idf/en/v5.0.3/esp32s3/hw-reference/esp32s3/user-guide-devkitc-1.html)

### Espressif ESP32-WROOM-32E module

18 x 25.5 x 3.1 (±0.15 each); module substrate 0.8; PCB antenna region ≈6.19. SMD module only, no mechanical fixing hole.

Module underside Z=0; left lower corner; antenna +Y.

Castellations, pads and shield fillets are not reproduced. Use the official PCB land pattern for electronics layout.

Sources

- Datasheet Physical Dimensions Fig.10. [Source](https://documentation.espressif.com/esp32-wroom-32e_esp32-wroom-32ue_datasheet_en.pdf#page=40)
- Module list with envelope sizes. [Source](https://www.espressif.com/en/products/modules/esp32/wroom-32)

### M5Stack AtomS3-Lite

24 x 24 x 9.5 housing. Center rear M2 reference at (12,12), depth unknown. USB-C and Grove access on -Y; rear expansion pins.

Lower-left housing corner viewed from top button/display; rear Z=0, edge with USB-C/Grove -Y.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Central M2 fixing | (12, 12) | 2 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C access | -Y | 0 | (7.3, 5.7) → (16.7, 9.5) | Drawing estimate |
| Grove access | -Y | 0 | (5.9, 0) → (18.1, 6.2) | Drawing estimate |
| Rear GPIO socket row left | -Z | 0 | (3, 2.7) → (6.2, 15.8) | Drawing estimate |
| Rear GPIO socket row right | -Z | 0 | (17.8, 2.7) → (21, 14.3) | Drawing estimate |

Solid shell envelope with approximate corner radius. Rear screw reference uses nominal M2 circle, depth unverified. Cable mating blocks are generated from reference access rectangles.
The vendor page links the same diagram as ATOM Lite. Shared rear and port geometry is provisional for this SKU.

Sources

- Manufacturer Model Size drawing linked from product docs. [Source](https://static-cdn.m5stack.com/resource/docs/products/core/AtomS3%20Lite/img-1ff0758c-2ca5-4cb8-adb8-b52d55af34a8.png)
- Manufacturer product size, port and mounting description. [Source](https://docs.m5stack.com/en/core/AtomS3-Lite?sub_id=null)

### M5Stack AtomS3 (C123)

24 x 24 x 12.9 housing. Mount dimensions not in drawing. USB and Grove access on adjacent edges.

Bottom Z=0, screen up, USB -X, Grove -Y as interpreted from projections.

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C side access | -X | 0 | (13.2, 2) → (19.8, 5) | Drawing estimate |
| Grove access | -Y | 0 | (5.8, 1.4) → (20, 10.6) | Drawing estimate |

Solid shell envelope with approximate corner radius. Rear screw reference uses nominal M2 circle, depth unverified. Cable mating blocks are generated from reference access rectangles.
Small official image has few callouts. Port placement is provisional.

Sources

- Manufacturer Model Size drawing linked from product docs. [Source](https://static-cdn.m5stack.com/resource/docs/products/core/AtomS3/img-abe8d8b0-3d8c-4f42-a84a-093bfed0aa38.png)
- Manufacturer product size, port and mounting description. [Source](https://docs.m5stack.com/en/core/AtomS3)

### M5Stack Core2 v1.1

54 x 54 x 16.5 shell. Rear 4 x Ø3.2 on 44 x 44 (5/49 edge offsets), Ø2.7 keyhole neck. USB-C/Grove -X. Rear hole depths not published.

Lower-left corner looking at the screen. Screen +Z; USB/Grove -X; rear face Z=0.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Rear fastener access 1 | (5, 5) | 3.2 | 0 | Published |
| Rear fastener access 2 | (49, 5) | 3.2 | 0 | Published |
| Rear fastener access 3 | (5, 49) | 3.2 | 0 | Published |
| Rear fastener access 4 | (49, 49) | 3.2 | 0 | Published |
| Rear keyhole narrow datum | (27, 49) | 2.7 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C access | -X | 0 | (22.3, 6.2) → (31.8, 10.1) | Drawing estimate |
| Grove access | -X | 0 | (7.7, 4.5) → (18.7, 12) | Drawing estimate |
| microSD access | -Y | 0 | (14, 7.3) → (27, 11.5) | Drawing estimate |

Four rear Ø3.2 openings are not confirmed tapped threads. Their locations and the keyhole's narrow datum can be inserted as sketches; depths and internal geometry are unknown.

Sources

- Manufacturer orthographic Model Size drawing. [Source](https://static-cdn.m5stack.com/resource/docs/products/core/Core2%20v1.1/img-7deeba31-ce3d-4118-8351-e3f787147e97.jpg)
- Product specifications. [Source](https://docs.m5stack.com/en/core/Core2_v1.1)

### M5Stack Basic v2.6 (K001-V26)

54 x 54 x 17 shell, 17.2 with buttons; R5; two rear M3 positions at (5,5) and (49,5). USB-C/Grove -X.

Lower-left corner viewed from display. Rear Z=0, display +Z, USB/Grove -X.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Rear M3 left | (5, 5) | 3 | 0 | Published |
| Rear M3 right | (49, 5) | 3 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C access | -X | 0 | (22.3, 6) → (31.8, 10) | Drawing estimate |
| Grove access | -X | 0 | (8, 4) → (18.5, 11.5) | Drawing estimate |

Nominal rear M3 fixing axes; engagement depth unknown. Other contacts and side controls are represented by the case envelope.

Sources

- Basic v2.6 manufacturer size drawing. [Source](https://m5stack.oss-cn-shenzhen.aliyuncs.com/resource/docs/products/core/BASIC%20v2.6/module%20size.jpg)
- Product specifications. [Source](https://docs.m5stack.com/en/core/Basic_v2.6)

### M5Stack StickC Plus2

24 x 48 x 13.5, R3. Rear centers 16 apart, lines 4.5 and 9.4 from end; diameters not shown. USB-C/Grove -Y, HAT expansion +Y.

Lower-left corner when looking at screen, rear Z=0, screen +Z, USB/Grove edge -Y.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Rear hole center 1 | (4, 4.5) | Unspecified | 0 | Published |
| Rear hole center 2 | (20, 4.5) | Unspecified | 0 | Published |
| Rear hole center 3 | (4, 9.4) | Unspecified | 0 | Published |
| Rear hole center 4 | (20, 9.4) | Unspecified | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB-C access | -Y | 0 | (7.4, 9) → (16.6, 12.5) | Drawing estimate |
| Grove access | -Y | 0 | (5.8, 2) → (18.2, 9) | Drawing estimate |
| HAT expansion access | +Y | 48 | (1.2, 2) → (22.8, 5.9) | Drawing estimate |

Plus2 docs link the earlier StickC Plus image. Treat port positions and rear fixing centers as shared-drawing preview; product size is published for Plus2.

Sources

- Model Size image linked from Plus2, shared with StickC Plus. [Source](https://m5stack.oss-cn-shenzhen.aliyuncs.com/resource/docs/products/core/m5stickc_plus/%E5%B0%BA%E5%AF%B8%E5%9B%BE.jpg)
- Product specifications. [Source](https://docs.m5stack.com/en/core/StickC-Plus2)

### Raspberry Pi 5

85 x 56 PCB; 4 x Ø2.7 on 58 x 49, 2 x Ø3 cooler holes at (3.5,9.5), (61.5,46.5). USB and RJ45 +X; USB-C/HDMI -Y, power button and microSD -X. Z partly drawing-estimated.

Origin at the lower-left PCB bounding corner, underside Z=0, viewed from the component side. USB-A/Ethernet face +X; power/HDMI face -Y.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Case mounting 1 | (3.5, 3.5) | 2.7 | 0 | Published |
| Case mounting 2 | (61.5, 3.5) | 2.7 | 0 | Published |
| Case mounting 3 | (3.5, 52.5) | 2.7 | 0 | Published |
| Case mounting 4 | (61.5, 52.5) | 2.7 | 0 | Published |
| Cooler lower-left | (3.5, 9.5) | 3 | 0 | Published |
| Cooler upper-right | (61.5, 46.5) | 3 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| USB dual stack upper access | +X | 88 | (39.7, 1.4) → (54.3, 17.4) | Drawing estimate |
| USB dual stack middle access | +X | 88 | (21.8, 1.4) → (36.4, 17.4) | Drawing estimate |
| Ethernet jack access | +X | 88 | (2.2, 1.4) → (18.2, 15.3) | Drawing estimate |
| USB-C power access | -Y | -1.3 | (6.8, 1.4) → (15.6, 4.6) | Drawing estimate |
| Micro-HDMI 0 access | -Y | -1.7 | (22.2, 1.4) → (29.4, 4.8) | Drawing estimate |
| Micro-HDMI 1 access | -Y | -1.7 | (35.6, 1.4) → (42.8, 4.8) | Drawing estimate |
| Power button access | -X | -0.45 | (11.6, 1.4) → (14.9, 3.6) | Drawing estimate |
| microSD socket underside access | -X | -1.7 | (22.5, -1.5) → (33.5, 0) | Drawing estimate |

The two additional Ø3 holes are cooler mounting holes. Pi 4 HAT PoE variants are not registered to Pi 5.
Side-view heights are approximate. The fitted active cooler, cable plugs, and unshown component heights are absent.

Sources

- Top and side mechanical views, p.1. [Source](https://pip-assets.raspberrypi.com/categories/892-raspberry-pi-5/documents/RP-008347-DS-1-raspberry-pi-5-mechanical-drawing.pdf)
- Pi 5 parts overview. [Source](https://www.raspberrypi.com/documentation/computers/sbcs.html)

### Raspberry Pi Pico Rev3

21 x 51 x 1 PCB. 4 x Ø2.1 ±0.05, centers (4.8,2), (16.2,2), (4.8,49), (16.2,49). USB at +Y, 2 x 20 pins on 2.54 pitch (17.78 between rows). Unpopulated header.

Lower-left PCB corner, underside Z=0; USB +Y, SWD -Y. No installed pin headers.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Mount 1 | (4.8, 2) | 2.1 | 0 | Published |
| Mount 2 | (16.2, 2) | 2.1 | 0 | Published |
| Mount 3 | (4.8, 49) | 2.1 | 0 | Published |
| Mount 4 | (16.2, 49) | 2.1 | 0 | Published |

Connector reference rectangles use the transverse axes (Y/Z for X-facing ports, X/Z for Y-facing ports, X/Y for Z-facing ports). The access tool extrudes from the face in the selected outward direction.

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| Micro-USB shell | +Y | 52.3 | (6.5, 1) → (14.5, 4) | Drawing estimate |

Only the four mounting bores are cut in the PCB. Forty user-pin bores are available in the pin positions sketch; castellation geometry is not reproduced.
Components other than the USB, processor and button are omitted. USB height is an assumption.

Sources

- Mechanical specification §2, Fig.3 (board Rev3). [Source](https://pip-assets.raspberrypi.com/categories/610-raspberry-pi-pico/documents/RP-008307-DS-3-pico-datasheet.pdf#page=7)

### M5Stack Unit HEX (A045)

The manufacturer drawing gives a **36 × 31.2 mm** hexagonal PCB, 1 mm PCB thickness and 6.95 mm complete height. The 37 LED packages follow a staggered grid with 5 mm horizontal and 4.33 mm vertical pitch. The manufacturer's current specification rounds total height to 7 mm. The retailer and earlier manufacturer text give different rounded dimensions, so verify the board revision if the case fit is tight.

The datum is the center of the PCB rear surface (Z=0). The six-sided outline has tips at X=±18 and flats at Y=±15.6. The LED face is +Z and the dedicated power input faces −Y. IN is +X and OUT is −X when viewed from the LED side.

| Feature | Nominal reference |
|---|---|
| PCB thickness | 1.0 |
| LED pitch | 5.0 × 4.33 staggered |
| Front LED projection | ~0.65 above PCB, drawing estimate |
| Rear connectors | ~5.3 below PCB, derived from drawing |
| Perimeter castellations | Bore and fastening dimensions unspecified |

| Port | Outward axis | Face plane | Transverse min → max | Evidence |
|---|---|---:|---|---|
| Grove IN (+X) | +X | 13.9 | (−6, −5.3) → (6, 0) | Drawing estimate |
| Grove OUT (−X) | −X | −13.9 | (−6, −5.3) → (6, 0) | Drawing estimate |
| Power input Grove | −Y | −15.2 | (−6, −5.3) → (6, 0) | Drawing estimate |

The model includes a six-sided solid PCB, all 37 LED package envelopes, three connector envelopes, and estimated bands for rear passives and solder tails. Use the board outline for an edge-supporting enclosure. The rear image shows castellations and the power connector close to the board edge. Check their actual dimensions when designing an edge clamp or close-fitting opening.

Sources

- Official A045 orthographic Model Size with LED pitches and connector offsets. [Drawing](https://m5stack-doc.oss-cn-shenzhen.aliyuncs.com/764/A045_Model_Size_sch_01.png)
- Unit HEX A045 product specification and size drawing, pp. 2–3. [Manual](https://m5stack.oss-cn-shenzhen.aliyuncs.com/resource/docs/static/pdf/static/en/unit/hex.pdf#page=3)
- Rear photo marked V1.1, including IN, OUT and power connectors. [Photo](https://m5stack-doc.oss-cn-shenzhen.aliyuncs.com/764/A045-PCB_main-pictures_01.jpg)
- SKU 6058, M5STACK-A045. [Switch Science](https://www.switch-science.com/products/6058)

### M5Stack Atomic Motion Base (A090)

Original A090 base for the Atom series. The mechanical drawing gives a 24 × 72 mm housing with R3 plan corners, 75.4 mm including the switch, 10.4 mm ATOM seating height, 15 mm to the pin tips and 20.7 mm to the empty battery-holder top. The specification table gives 74 × 24 × 20.7 mm. The side photos with the supplied 16340 cell show a peak of approximately **25.6 mm**, estimated by scaling the visible height against the 72 mm housing length (about 199/559 × 72). The installed-cell body is a conservative rectangular clearance envelope, including the curved corners.

The origin is the lower-left housing corner in the view from the battery side. The flat back is Z=0 and the switch faces −Y. Port C and M1 face −X. Port B and M2 face +X. The 24 × 24 mm ATOM seating area starts at X=Y=0 and its rear seating plane is Z=10.4. Place a compatible ATOM on that seat and align the socket pattern and port orientation to the actual unit. The male contacts occupy the mating interface, whose socket cavities are simplified.

| Mounting feature | Center XY | Diameter | Z plane | Evidence |
|---|---|---:|---:|---|
| Through fixing left | (4, 20) | 4.85 | 0 | Published |
| Through fixing right | (20, 20) | 4.85 | 0 | Published |
| ATOM fixing screw axis | (12, 12) | Unspecified | 10.4 | Drawing estimate |

The Atom Motion K053 kit includes an M2 × 8 machine screw for fixing the ATOM. The male header reference has one four-contact row and one five-contact row at X≈4.38 and 19.62. Both start near Y=4.4 with 2.54 mm pitch and rise from Z=10.4 to the dimensioned tip height of 15 mm. Header locations and contact widths are drawing estimates.

| Port | Outward axis | Face plane | Transverse min → max |
|---|---|---:|---|
| M1 DC motor | −X | 0 | (59, 2) → (64.5, 5.4) |
| S1 servo | −X | 0 | (48.7, 2) → (57, 5.4) |
| S2 servo | −X | 0 | (38.7, 2) → (46.9, 5.4) |
| Port C (blue Grove) | −X | 0 | (25.2, 0) → (35.9, 5.5) |
| M2 DC motor | +X | 24 | (59, 2) → (64.5, 5.4) |
| S3 servo | +X | 24 | (48.7, 2) → (57, 5.4) |
| S4 servo | +X | 24 | (38.7, 2) → (46.9, 5.4) |
| Port B (black Grove) | +X | 24 | (25.2, 0) → (35.9, 5.5) |
| Power switch actuation | −Y | −3.4 | (8.4, 2.6) → (15.6, 7.7) |
| Battery lift clearance | +Z | 25.6 | (2.7, 24.6) → (21.3, 67.8) |

The side port rectangles and switch travel are drawing estimates, with labels confirmed by photographs. Battery lift is a planning volume for service space. Housing socket cavities, magnets and internal screws are simplified. The cell envelope and the holder occupy separate bodies so the empty-holder configuration can be evaluated.

Sources

- Original A090 orthographic Model Size. [Drawing](https://static-cdn.m5stack.com/resource/docs/products/atom/Atomic%20Motion%20Base/img-724e1d6d-a17d-43b3-b987-364bbf109ae1.jpg)
- Original A090 specifications and Atom-Bus pin map. [Manufacturer](https://docs.m5stack.com/en/atom/Atomic_Motion_Base)
- Atom Motion K053 kit screw specification, p. 2. [Kit manual](https://m5stack.oss-cn-shenzhen.aliyuncs.com/resource/docs/static/pdf/static/en/atom/atom_motion.pdf#page=2)
- Installed-cell side photos with connector labels. [Port C side](https://static-cdn.m5stack.com/resource/docs/products/atom/Atomic%20Motion%20Base/img-7bbb5a49-e7f3-4b02-bb58-3c8fff5a2000.webp), [Port B side](https://static-cdn.m5stack.com/resource/docs/products/atom/Atomic%20Motion%20Base/img-356c9358-e01b-4974-929e-31d3df17ab03.webp)
- SKU 9511, M5STACK-A090. [Switch Science](https://www.switch-science.com/products/9511)
