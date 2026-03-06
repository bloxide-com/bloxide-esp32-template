# Agent Orientation: bloxide-esp32-template

## What This Project Is

A template application for running [bloxide](https://github.com/bloxide-com/bloxide) hierarchical state machine actors on an ESP32-C3 microcontroller. The demo drives WS2812 (NeoPixel) addressable LEDs via the RMT peripheral, cycling through rainbow, pulse, and chase animation modes.

## Repository Layout

```
bloxide-esp32-template/
  messages/led-messages/       ← Layer 1: shared message types (LedMsg)
  actions/led-actions/         ← Layer 2: behavior traits + generic action fns
  bloxes/led-blox/             ← Layer 4: LED controller blox (state topology, context, MachineSpec)
  impl/esp32c3-led-impl/       ← Layer 3: concrete hardware behavior (RmtSmartLeds wrapper)
  bin/esp32c3-demo/            ← Layer 5: ESP32-C3 binary (hw init, channel wiring, supervision)
  skills/building-with-bloxide/ ← Bloxide framework guide for AI agents
```

## Key Skills

| Task | Skill |
|---|---|
| Building bloxes with bloxide | `skills/building-with-bloxide/SKILL.md` |

## Architecture

The project follows bloxide's five-layer architecture. A single LED animation blox (`led-blox`) drives a WS2812 strip through three animation states (Rainbow, Pulse, Chase), auto-cycling via timer-driven frame ticks. The blox is supervised by the bloxide supervisor.

## Build

```bash
# Requires nightly Rust toolchain + espflash
cargo run --release -p esp32c3-demo
```

## Hardware

- MCU: ESP32-C3
- LED: WS2812 strip on GPIO8 (configurable)
- LED count: 8 (configurable constant)
