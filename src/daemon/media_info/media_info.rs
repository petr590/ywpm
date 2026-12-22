use std::path::Path;

use imagesize::{ImageError, ImageResult};
use serde::{Deserialize, Serialize};

use super::{MediaType, Resolution};

#[derive(Debug, Eq, PartialEq, Hash, Clone, Serialize, Deserialize)]
pub(crate) struct MediaInfo {
    pub raw_ctime: (i64, i64),
    pub media_type: MediaType,

    #[serde(with = "super::resolution_format")]
    pub resolution: Resolution,
}

impl MediaInfo {
    pub fn new(path: impl AsRef<Path>, raw_ctime: (i64, i64)) -> Option<Self> {
        let path = path.as_ref();

        match get_image_resolution(path) {
            Ok(resolution) => Some(Self { raw_ctime, resolution, media_type: MediaType::Image }),

            Err(ImageError::CorruptedImage) => None,

            Err(_) => get_video_resolution(path).map(|resolution| Self { raw_ctime, resolution, media_type: MediaType::Video }),
        }
    }
}

fn get_image_resolution(path: &Path) -> ImageResult<Resolution> {
    let size = imagesize::size(path)?;

    Ok(Resolution::new(
        size.width.try_into().map_err(|_| ImageError::CorruptedImage)?,
        size.height.try_into().map_err(|_| ImageError::CorruptedImage)?,
    ))
}

fn get_video_resolution(path: &Path) -> Option<Resolution> {
    let ffprobe = ffprobe::ffprobe(path).ok()?;

    let stream = ffprobe.streams.iter().find(|stream| is_codec_type_video(&stream.codec_type))?;

    match (stream.width, stream.height) {
        (Some(width), Some(height)) => Some(Resolution::new(width.try_into().ok()?, height.try_into().ok()?)),

        _ => None,
    }
}

fn is_codec_type_video(codec_type: &Option<String>) -> bool {
    codec_type.as_ref().is_some_and(|codec_type| codec_type == "video")
}
