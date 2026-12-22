use serde::{Deserialize, Deserializer, Serializer};

use super::Resolution;

pub(super) fn serialize<S>(resolution: &Resolution, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(resolution.to_string().as_str())
}

pub(super) fn deserialize<'de, D>(deserializer: D) -> Result<Resolution, D::Error>
where
    D: Deserializer<'de>,
{
    let s: String = Deserialize::deserialize(deserializer)?;
    s.parse().map_err(serde::de::Error::custom)
}
