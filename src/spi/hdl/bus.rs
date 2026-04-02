//! SPI bus signal types for `RustHDL`.

use rust_hdl::prelude::*;

/// SPI bus signals from the master's perspective.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct SpiMasterBus {
    /// Serial clock output (driven by master).
    pub sclk: Signal<Out, Bit>,
    /// Master Out Slave In.
    pub mosi: Signal<Out, Bit>,
    /// Master In Slave Out.
    pub miso: Signal<In, Bit>,
    /// Chip select (active low, driven by master).
    pub cs_n: Signal<Out, Bit>,
}

impl Logic for SpiMasterBus {
    fn update(&mut self) {}
}

/// SPI bus signals from the slave's perspective.
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct SpiSlaveBus {
    /// Serial clock input.
    pub sclk: Signal<In, Bit>,
    /// Master Out Slave In.
    pub mosi: Signal<In, Bit>,
    /// Master In Slave Out.
    pub miso: Signal<Out, Bit>,
    /// Chip select (active low).
    pub cs_n: Signal<In, Bit>,
}

impl Logic for SpiSlaveBus {
    fn update(&mut self) {}
}
