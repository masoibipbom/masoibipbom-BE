use std::{fmt, sync::Arc};

use super::ValidationError;

const JPEG_START: [u8; 3] = [0xFF, 0xD8, 0xFF];
const JPEG_END: [u8; 2] = [0xFF, 0xD9];

#[derive(Clone, PartialEq, Eq)]
pub struct FacePhoto(Arc<[u8]>);

impl FacePhoto {
    pub const MAX_BYTES: usize = 32 * 1024;

    pub fn parse(bytes: &[u8]) -> Result<Self, ValidationError> {
        if bytes.len() > Self::MAX_BYTES {
            return Err(ValidationError::FaceTooLarge {
                max: Self::MAX_BYTES,
            });
        }
        if !bytes.starts_with(&JPEG_START) || !bytes.ends_with(&JPEG_END) {
            return Err(ValidationError::FaceNotJpeg);
        }
        Ok(Self(Arc::from(bytes)))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for FacePhoto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "FacePhoto({} byte)", self.0.len())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Face {
    pub photo: FacePhoto,
    pub revision: u32,
}

#[cfg(test)]
pub(crate) fn sample_jpeg(len: usize) -> Vec<u8> {
    let mut bytes = vec![0x11; len.max(JPEG_START.len() + JPEG_END.len())];
    bytes[..JPEG_START.len()].copy_from_slice(&JPEG_START);
    let end = bytes.len() - JPEG_END.len();
    bytes[end..].copy_from_slice(&JPEG_END);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_jpeg_within_limit() {
        let bytes = sample_jpeg(FacePhoto::MAX_BYTES);
        let photo = FacePhoto::parse(&bytes).expect("JPEG hợp lệ");
        assert_eq!(photo.bytes(), bytes.as_slice());
        assert_eq!(
            format!("{photo:?}"),
            format!("FacePhoto({} byte)", FacePhoto::MAX_BYTES)
        );
    }

    #[test]
    fn rejects_oversized_photo() {
        assert_eq!(
            FacePhoto::parse(&sample_jpeg(FacePhoto::MAX_BYTES + 1)),
            Err(ValidationError::FaceTooLarge {
                max: FacePhoto::MAX_BYTES
            })
        );
    }

    #[test]
    fn rejects_non_jpeg_bytes() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        assert_eq!(FacePhoto::parse(&png), Err(ValidationError::FaceNotJpeg));
        assert_eq!(FacePhoto::parse(&[]), Err(ValidationError::FaceNotJpeg));
        let mut truncated = sample_jpeg(64);
        truncated.pop();
        assert_eq!(
            FacePhoto::parse(&truncated),
            Err(ValidationError::FaceNotJpeg)
        );
    }
}
