use std::io;
use zune_image::errors::ImageErrors;

pub enum Error {
    ImageSizeParse,
    DirList(io::Error),
    DirCreate(io::Error),
    NoFiles,
    FileStat(io::Error),
    ImageOpen(ImageErrors),
    ImageResize(ImageErrors),
    ImageSave(ImageErrors),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Error::ImageSizeParse =>
                    "invalid image size provided. Expected format is width,height".into(),
                Error::DirList(e) => format!("failed to list files in directory: {e}"),
                Error::DirCreate(e) => format!("failed to create output directory: {e}"),
                Error::NoFiles => "no files in target directory".into(),
                Error::FileStat(e) => format!("failed to get file entry details: {e}"),
                Error::ImageOpen(e) => format!("failed to open image file: {e}"),
                Error::ImageResize(e) => format!("failed to resize image: {e}"),
                Error::ImageSave(e) => format!("failed to save image: {e}"),
            }
        )
    }
}
