# bloxide-esp32-template

Template application for running [bloxide](https://github.com/bloxide-com/bloxide) hierarchical state machine actors on an ESP32-C3, with a WS2812 LED animation demo.

## What It Does

A single LED controller blox drives a WS2812 (NeoPixel) LED strip through three animation modes using the RMT peripheral:

- **Rainbow** — HSV hue cycle across the strip
- **Pulse** — All LEDs breathe in and out
- **Chase** — A bright pixel runs along the strip with a fading trail

Modes auto-cycle every ~5 seconds. The animation runs at ~30fps, driven by the bloxide timer service. The blox is supervised by the bloxide OTP-style supervisor.

## Hardware Requirements

- ESP32-C3 development board
- WS2812 / WS2812B LED strip (8 LEDs default, configurable)
- Data pin connected to **GPIO7** (configurable in `bin/esp32c3-demo/src/main.rs`)

## Project Structure

```
messages/led-messages/       Layer 1 — Message types (LedMsg)
actions/led-actions/         Layer 2 — Behavior traits + action functions
bloxes/led-blox/             Layer 4 — LED controller blox (runtime-agnostic)
impl/esp32c3-led-impl/       Layer 3 — Concrete WS2812 hardware driver
bin/esp32c3-demo/            Layer 5 — ESP32-C3 binary wiring
```

This follows bloxide's [five-layer architecture](https://github.com/bloxide-com/bloxide). The blox crate is fully runtime-agnostic — the same state machine logic could run on Tokio with a mock LED driver.

## Building & Flashing

```bash
# Install prerequisites
cargo install espflash

# Build and flash (release recommended for size)
cargo run --release -p esp32c3-demo
```

Requires a nightly Rust toolchain (configured in `rust-toolchain.toml`).

## Customization

| Setting | Location | Default |
|---|---|---|
| LED count | `bin/esp32c3-demo/src/main.rs` (`NUM_LEDS`) | 8 |
| GPIO pin | `bin/esp32c3-demo/src/main.rs` | GPIO7 |
| Tick interval | `actions/led-actions/src/lib.rs` (`TICK_MS`) | 33ms (~30fps) |
| Mode duration | `actions/led-actions/src/lib.rs` (`MODE_CHANGE_FRAMES`) | 150 frames (~5s) |

## License

MIT
