//! Plan options of the EXR II image input model in `fujimod-emulator-exr2-isp`.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    PackedWrites,
    PackedWords,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PhaseAck {
    Disabled,
    Inactive,
    Enabled,
    PreserveFields,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClockMode {
    InputEnable,
    RegisterPeriods,
    SourceMask,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ClockSource {
    Periodic {
        period_ticks: u64,
        first_delay_ticks: Option<u64>,
    },
    Sensor {},
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    pub mode: ClockMode,
    pub source: ClockSource,
    pub secondary: bool,
    pub companion_secondary: bool,
    /// With a sensor frame clock, a phase gate that turns on while the
    /// sensor has sync starts a frame: its phase edge is raised at once,
    /// comparators arm against that start and the next edge follows one
    /// frame period later.
    #[serde(default)]
    pub gate_start_edges: bool,
    /// With a value, a frame whose receiver raster changed after it began
    /// carries no RAW: armed RAW channels latch at the end of the next frame,
    /// the first to run at that raster from its start. An exposure frame's
    /// RAW is read out before the frame ends: its completion interrupt comes
    /// this many ticks before the frame's edge.
    #[serde(default)]
    pub exposure_raw_lead_ticks: Option<u64>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub reset_ticks: u64,
    pub command_ticks: u64,
    pub phase_ticks: u64,
    pub command: Option<Command>,
    pub command_controls: Vec<u32>,
    pub phase_ack: PhaseAck,
    pub clock: Option<Clock>,
    pub sensor_period_ticks: Option<u64>,
    pub raw_dma_ticks: u64,
    pub readback_ticks: u64,
    pub cfa: Option<Vec<u8>>,
}
