//! Generic 8-bit shift register for SPI TX/RX.
//!
//! Shifts MSB-first on each clock edge.  Used by both master and
//! slave to serialize/deserialize data.

use rust_hdl::prelude::*;

/// 8-bit shift register with parallel load and serial I/O.
///
/// - `load`: assert to parallel-load `data_in` into the register.
/// - `shift`: assert to shift one bit (MSB out, `serial_in` at LSB).
/// - `serial_out`: the MSB of the register (the bit being transmitted).
/// - `data_out`: the full 8-bit register contents (received byte).
#[derive(Clone, Debug, Default, LogicBlock)]
pub struct ShiftRegister8 {
    /// Clock input.
    pub clock: Signal<In, Clock>,
    /// Parallel data to load.
    pub data_in: Signal<In, Bits<8>>,
    /// Assert to parallel-load `data_in`.
    pub load: Signal<In, Bit>,
    /// Assert to shift one bit.
    pub shift: Signal<In, Bit>,
    /// Serial input (shifted into LSB on shift).
    pub serial_in: Signal<In, Bit>,
    /// Serial output (MSB of the register).
    pub serial_out: Signal<Out, Bit>,
    /// Parallel output (full register contents).
    pub data_out: Signal<Out, Bits<8>>,
    shift_reg: DFF<Bits<8>>,
}

impl Logic for ShiftRegister8 {
    fn update(&mut self) {
        self.shift_reg.clock.next = self.clock.val();

        // Default: hold
        self.shift_reg.d.next = self.shift_reg.q.val();

        if self.load.val() {
            self.shift_reg.d.next = self.data_in.val();
        } else if self.shift.val() {
            // Shift left: MSB goes out, serial_in enters at LSB
            let current = self.shift_reg.q.val();
            let shifted = current << 1;
            // Set LSB to serial_in
            let with_new_bit = if self.serial_in.val() {
                shifted | bits(1_u64)
            } else {
                shifted
            };
            self.shift_reg.d.next = with_new_bit;
        }

        // MSB is bit 7
        self.serial_out.next = self.shift_reg.q.val().get_bit(7);
        self.data_out.next = self.shift_reg.q.val();
    }
}
