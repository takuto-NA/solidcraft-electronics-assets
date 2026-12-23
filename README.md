# Electronics Assets for SolidCraft

An offline, data-driven plugin for designing enclosures, brackets and panels around development boards and electronic modules.

**Download** [electronics-assets-0.4.0.zip](https://github.com/takuto-NA/solidcraft-electronics-assets/releases/download/v0.4.0/electronics-assets-0.4.0.zip) · [Catalog and source evidence](docs/catalog.md) · [日本語](#日本語)

## What you can insert

- Native SolidCraft models with PCB/enclosure outlines, modeled through bores, protruding connectors, shields, buttons and other large components. Reference sketches mark connector faces and nominal mounting locations on the model itself.
- Mounting or panel-cutout sketches, including nominal thread locations and clearance-land construction circles when documented.
- Connector opening sketches or separate straight access volumes. Enter the plug/cable travel and extra side clearance you need.
- Header pin-position sketches with drill circles when a diameter is published.
- Quarter-turn orientation around the catalog datum for the model and all reference tools. Mounting circles can use a selected screw diameter, and reference geometry can be created directly in the active component.
- Raspberry Pi 4 with the official PoE HAT or PoE+ HAT. Adjust the gap between boards, fan/screw height and transformer height. Four standoffs align to the base board mounting pattern.

Every inserted component retains its source record and settings in the design. Geometry uses ordinary SolidCraft features, so it stays editable after the plugin is removed.

## Supported products

| Family | References |
|---|---|
| Raspberry Pi | 4 Model B, 5, Pico Rev3, PoE HAT, PoE+ HAT, Pi 4 + both HAT variants |
| Espressif | ESP32-DevKitC V4 (WROOM), ESP32-S3-DevKitC-1 v1.1 (WROOM-1), ESP32-WROOM-32E |
| M5Stack | Dial K130, Dial v1.1, ATOM Lite, ATOM Matrix, AtomS3, AtomS3-Lite, Core2 v1.1, Basic v2.6, StickC Plus2, Unit Angle U005, Unit HEX A045, Atomic Motion Base A090 |

For the exact revision, dimensions and omissions of each reference, see [the catalog](docs/catalog.md).

## Reference models

These previews were rendered from the generated SolidCraft bodies and sketches.

| Pi 4 + PoE HAT | Pi 4 + PoE+ HAT |
|---|---|
| ![Pi 4 with original PoE HAT](docs/images/pi4-poe.png) | ![Pi 4 with PoE+ HAT](docs/images/pi4-poe-plus.png) |
| **M5Dial (rear face)** | **ATOM Lite (rear face)** |
| ![Dial rear face with access sketches](docs/images/dial.png) | ![ATOM Lite with rear fastener and expansion references](docs/images/atom-lite.png) |
| **Unit Angle U005** | **Pi 4 mounting holes** |
| ![Angle unit with through holes and knob](docs/images/unit-angle.png) | ![Pi 4 top view](docs/images/pi4.png) |
| **Unit HEX A045** | **Atomic Motion Base A090** |
| ![Hexagonal LED board](docs/images/hex-a045.png) | ![Motion base with mounting bores and battery envelope](docs/images/atomic-motion-a090.png) |

[Unit HEX rear view](docs/images/hex-a045-rear.png)

## Install and use

Requires SolidCraft 0.68.0 or later.

1. Download the release ZIP and choose **Preferences → Plugins → Install plugin** in SolidCraft. You can also use the public GitHub repository URL in the install dialog when URL installation is available.
2. On the Model tab, click **Electronics** in the Plugins group. Select a product or filter the catalog by model or SKU, then click **Insert**. The selected Dial or PoE stack shows its applicable fit dimensions. Open **Placement** to set the rotation and offsets.
3. Open the **Electronics tools** dropdown for **Sketch mounting holes**, **Create port access**, **Sketch pin positions** and **View dimensions**. The port access tool offers either a rectangle in the connector-face plane or a volume swept outward by the travel you enter.
4. Build or move your enclosure relative to the named component and use SolidCraft's interference inspection. Hide or remove the separate access component when finished.

Most devices use the lower-left PCB or housing corner at underside Z=0. The M5Dial uses the center of the nominal Ø45 opening at the front face of the panel (Z=0). Its head projects upward and its barrel and rear connectors downwards. Unit HEX uses the PCB center and its rear face at Z=0. Atomic Motion Base uses the lower-left housing corner viewed from the battery side, switch toward −Y. The catalog records the axis orientation for each model.

### Making an enclosure from the references

Choose the same product, then open **Placement** to match the rotation and X/Y datum of the model and its references. For a mounting sketch, set Offset Z so the catalog mounting plane lands on the enclosure face you want to cut. Set **Create in → Active component** to create the sketch inside your case component. You can then extrude its circles as a cut.

The default diameter is the catalog's bore or nominal thread. Use **Hole diameter override** to specify a different screw clearance or pilot hole. For example, a Unit Angle has two Ø5 mounting bores. A panel using M4 bolts can use Ø4.4 circles at the same centers. The command result includes the generated centers and diameters.

An active-component **Create port access** volume can be used as a SolidCraft Combine cut tool. First inspect its interference with the case, then combine it with the case body using Cut. Keeping the tool enables a second clearance check before hiding it.

A nominal thread mark only locates the intended screw. Unknown hole depths remain unspecified, and the shell remains a solid reference. Most connector shells are rectangular occupancy envelopes. The port access tool positions a separate reference for the opening or mating space. Confirm actual connector depth, part variation, fit and cable/fan clearance for tight cases.

## Build

Install stable Rust and the WebAssembly target, plus Python 3.11 or later.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
python tools/build.py
```

For an offline rebuild after fetching dependencies, pass `--offline`. To exercise the package on an installed SolidCraft CLI:

```sh
python tools/build.py --check --cli solidcraft-cli
```

The installable ZIP and its SHA-256 checksum are in `dist/`. Host cases run in scratch designs. See [contributing](CONTRIBUTING.md) for adding dimensions and checking geometry.

Version 0.4.0 passed all 13 Rust unit tests and 50 SolidCraft 0.68.0 host cases. Geometry tests cover rotated models and Pi stacks, mounting and pin sketches, and connector access. Exact solid inspection confirmed the six-sided HEX PCB, the two Ø4.85 Motion Base mounting bores, the model extents and zero internal intersections in both new references. Desktop interaction checks for version 0.3.0 confirmed the two ribbon buttons, four dropdown actions, folded placement fields and product-specific fields for Dial, PoE+ and Unit Angle.

## 日本語

電子機器にケースや治具を設計するための寸法リファレンスです。特に以下を収録しています。

- M5Dial / Dial v1.1（推奨パネル穴 Ø45 ±0.2 mm、取付板厚 0–6 mm、前後の突出と端子位置）
- M5Stack ATOM Lite / Matrix ほか（外形、背面固定位置、USB-C / Groveの開口位置）
- M5Stack 回転角ユニット U005（24 × 32 mm、取付穴 Ø5 × 2、つまみ含む高さは図面で22.3 mm）
- M5Stack Unit HEX A045（36 × 31.2 mmの六角基板、LED 37個、裏面3端子。スイッチサイエンスSKU 6058）
- M5Stack Atomic Motion Base A090（取付穴 Ø4.85 × 2、モーター・サーボ・Grove端子、スイッチと電池の占有空間。SKU 9511）
- Raspberry Pi 4 / 5 および Pi 4 + 公式PoE HAT / PoE+ HAT（組立高さの調整、基板固定穴、コネクタ周囲の干渉確認）
- ESP32開発基板など

リリースZIPをSolidCraftのプラグイン設定からインストールします。Modelタブには **Electronics** と **Electronics tools** の2つのボタンが表示されます。Electronicsで機種を選んでモデルを挿入し、Electronics toolsから取付穴・端子アクセス・ピン位置・寸法確認を選べます。

取付穴径は上書きでき、ケースを編集中のコンポーネントへスケッチ・端子アクセス形状を直接作成できます。必要なときに **Placement** を開くと、0°・90°・180°・−90°の向きと基準位置を指定できます。同じ製品・向き・基準位置を指定すれば、ケース側の加工にそのまま使えます。

メーカー図面の明記寸法、図面・写真からの概算、設計上の仮定をデータに区別して保存しています。PoE HATのスペーサーやファンの高さは現物に合わせて調整できます。

Pi 4にPoE HATを重ねた初期値の外形は約88 × 59 × 21.5 mm、PoE+ HATでは約88.3 × 59 × 22.5 mmです。組立高さは使用するスペーサー・ネジ・ファンに応じて変わります。

## License

MIT OR Apache-2.0. Original model construction and data transcription only. Manufacturer datasheets and photographs remain external links. Product names identify the hardware represented. See [attribution](ATTRIBUTION.md).
