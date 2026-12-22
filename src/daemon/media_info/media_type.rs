use serde::{Deserialize, Serialize};
use strum::Display;

#[derive(Debug, Display, Eq, PartialEq, Hash, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum MediaType {
    Image,
    Video,
}
