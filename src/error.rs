use std::io;
use zune_image::errors::ImageErrors;

pub enum Error {
    ImageSizeParseError,
    DirListError(io::Error),
    DirCreateError(io::Error),
    NoFilesError,
    FileStatError(io::Error),
    ImageOpenError(ImageErrors),
    ImageResizeError(ImageErrors),
    ImageSaveError(ImageErrors),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Error::ImageSizeParseError =>
                    format!("invalid image size provided. Expected format is width,height"),
                Error::DirListError(e) => format!("failed to list files in directory: {}", e),
                Error::DirCreateError(e) => format!("failed to create output directory: {}", e),
                Error::NoFilesError => format!("no files in target directory"),
                Error::FileStatError(e) => format!("failed to get file entry details: {}", e),
                Error::ImageOpenError(e) => format!("failed to open image file: {}", e),
                Error::ImageResizeError(e) => format!("failed to resize image: {}", e),
                Error::ImageSaveError(e) => format!("failed to save image: {}", e),
            }
        )
    }
}
