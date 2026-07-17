use crate::model::HardwareModel;

/// The composition root representing a single emulated Game Boy instance.
#[derive(Debug)]
pub struct GameBoy {
    model: HardwareModel,
}

impl GameBoy {
    /// Creates a new `GameBoy` instance for the specified hardware model.
    #[must_use]
    pub fn new(model: HardwareModel) -> Self {
        Self { model }
    }

    /// Returns the selected hardware model for this emulator instance.
    #[must_use]
    pub fn model(&self) -> HardwareModel {
        self.model
    }

    /// Resets the emulated instance back to its architecturally defined initial state.
    pub fn reset(&mut self) {
        // At this stage, there is no mutable state besides the hardware model,
        // which reset preserves.
    }
}
