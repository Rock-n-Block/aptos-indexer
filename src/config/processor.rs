use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, strum::IntoStaticStr, strum::EnumDiscriminants)]
#[serde(tag = "type", rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[strum_discriminants(
    derive(
        Deserialize,
        Serialize,
        strum::EnumVariantNames,
        strum::IntoStaticStr,
        strum::Display,
        clap::ValueEnum
    ),
    name(ProcessorName),
    clap(rename_all = "snake_case"),
    serde(rename_all = "snake_case"),
    strum(serialize_all = "snake_case")
)]
pub enum ProcessorConfig {
    AaveProcessor(AaveProcessorConfig),
}

impl ProcessorConfig {
    pub fn name(&self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AaveProcessorConfig {
    // Size of channel between steps
    #[serde(default = "AaveProcessorConfig::default_channel_size")]
    pub channel_size: usize,
    // Number of rows to insert, per chunk
    pub chunk_size: usize,
    // Aave Pool address, 0x-prefixed
    pub aave_pool: String,
}

impl AaveProcessorConfig {
    pub const fn default_channel_size() -> usize {
        10
    }
}
