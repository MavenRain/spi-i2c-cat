# spi-i2c-cat

SPI and I2C controllers implemented from scratch in `RustHDL`, with
protocol FSMs modeled as free category graphs via `comp-cat-rs`.

## Overview

- **SPI master and slave**: all four CPOL/CPHA modes, 8-bit transfers,
  shift register, configurable clock divider, chip-select framing.
- **I2C master and slave**: START/STOP/RESTART generation, 7-bit
  addressing, ACK/NACK, open-drain bus model, arbitration detection,
  clock stretching support.
- **Categorical FSM modeling**: each protocol's state machine is a
  directed graph implementing `comp_cat_rs::collapse::free_category::Graph`.
  `GraphMorphism` maps transitions to action descriptors.  `interpret()`
  composes transitions into full transfer sequences.
- **Bus composition**: `MonoidalCategory` tensor product for multi-device
  SPI (parallel CS# lines); braided structure for I2C multi-master
  arbitration.
- **Property-based tests**: `proptest` suites verifying loopback
  correctness, full-duplex symmetry, address matching, ACK/NACK,
  data integrity, and mode consistency.

## Architecture

```text
Layer 1 (Pure)                        Layer 2 (HDL)
-------------------------------       ----------------------------
primitives/  I2cAddress7,             spi/hdl/
             ClockDivider,              shift_register, clock_gen,
             BaudRate                   master, slave, bus

spi/                                  i2c/hdl/
  mode        (CPOL/CPHA)               open_drain, arbitration,
  transaction (SpiFrame)                master, slave, bus
  graph/      (master/slave FSM)
  interpret/  (GraphMorphism)
  sim/        (golden model, Io runner)

i2c/                                  composition/
  condition   (Start/Stop/Restart)      spi_tensor  (parallel CS#)
  transaction (I2cFrame)                i2c_braid   (arbitration)
  graph/      (master/slave FSM)
  interpret/  (GraphMorphism)
  sim/        (golden model, bus model, Io runner)
```

**Layer 1** is pure: zero `mut`, combinators only.
**Layer 2** quarantines `mut` inside `RustHDL` `Logic::update` methods.

## Protocol FSMs as Free Categories

### SPI Master (8 states, 9 transitions)

```text
Idle -> AssertCs -> LoadBit -> DriveEdge -> SampleEdge -> CheckDone
  CheckDone -> LoadBit (loop for more bits)
  CheckDone -> DeassertCs -> Complete -> Idle
```

### I2C Master (12 states, 16 transitions)

```text
Idle -> Start -> SendAddress -> CheckAck
  CheckAck -> SendByte (write) | ReceiveByte (read) | Error (NACK)
  SendByte -> Restart -> SendAddress (repeated start)
  ReceiveByte -> SendAck | SendNack
  ... -> Stop -> Done -> Idle
```

Both SPI and I2C slave FSMs follow the same pattern with
`DetectStart`/`Detected`, address matching, and data exchange states.

## Usage

```rust
use spi_i2c_cat::spi::mode::SpiMode;
use spi_i2c_cat::spi::sim::runner::{SpiSimConfig, simulate_spi_loopback};

// SPI loopback simulation (deferred via Io)
let config = SpiSimConfig::new(
    vec![0xA5, 0x5A],
    vec![0x12, 0x34],
    SpiMode::mode0(),
);
let result = simulate_spi_loopback(config).run();
// result.master_rx() == [0x12, 0x34]
// result.slave_rx() == [0xA5, 0x5A]
```

```rust
use spi_i2c_cat::spi::graph::master_graph::{SpiMasterGraph, single_byte_transfer_path};
use spi_i2c_cat::spi::interpret::master_morphism::SpiMasterMorphism;
use spi_i2c_cat::spi::interpret::descriptor::SpiAction;
use comp_cat_rs::collapse::free_category::interpret;

// Compose a full transfer via the free category universal property
let path = single_byte_transfer_path();
let morphism = SpiMasterMorphism;
let actions = path.map(|p| {
    interpret::<SpiMasterGraph, _>(
        &morphism,
        &p,
        |_| SpiAction::identity(),
        SpiAction::compose,
    )
});
// actions.action_count() == 8
```

## Building

```sh
cargo build
cargo test
RUSTFLAGS="-D warnings" cargo clippy
cargo doc --no-deps --open
```

## Testing

94 tests across four levels:

- **Unit tests** (74): FSM graphs, interpretations, golden models,
  bus model, HDL module construction, composition.
- **Property tests** (16): SPI loopback (4 modes x 256 cases),
  full-duplex symmetry, I2C address matching, data integrity,
  write-readback round-trip, mode consistency.
- **Integration tests** (4): end-to-end master+slave pairs via `Io`.
- **Doctests** (4): `I2cAddress7`, `SpiMode`, `spi_loopback_golden`,
  `resolve_bus`.

```sh
cargo test              # all tests
cargo test --doc        # doctests only
cargo test spi_loopback # SPI proptest suite
cargo test i2c_address  # I2C proptest suite
```

## License

Licensed under either of

- MIT license
- Apache License, Version 2.0

at your option.
