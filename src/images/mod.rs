mod progress;

use crate::{
    args::{Args, ImageSize},
    error::Error,
};
use progress::Progress;
use std::{
    collections::HashMap,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};
use zune_image::image::Image;
use zune_imageprocs::FilterExt;
use zune_imageprocs::resize::{ResizeDimensions, ResizeMethod};

const OUTPUT_DIR_NAME: &str = "output";
const OUTPUT_EXT: &str = "jpg";

fn list_files(dir_path: &String) -> Result<Vec<OsString>, Error> {
    let mut result = vec![];

    let files = std::fs::read_dir(dir_path).map_err(Error::DirList)?;
    for f in files {
        let f = f.map_err(Error::FileStat)?;
        let file_type = f.file_type().map_err(Error::FileStat)?;

        if file_type.is_file() && !file_type.is_symlink() {
            let filename = f.file_name();
            result.push(filename);
        }
    }

    Ok(result)
}

fn ensure_output_dir(base_path: &String) -> Result<PathBuf, Error> {
    let full_path = Path::new(&base_path).join(OUTPUT_DIR_NAME);
    fs::create_dir_all(&full_path).map_err(Error::DirCreate)?;
    Ok(full_path)
}

fn get_output_filepath(base_path: &PathBuf, index: usize) -> PathBuf {
    let filename = format!("{index:04}.{OUTPUT_EXT}");
    Path::new(&base_path).join(&filename)
}

fn process_file(
    filename: &OsString,
    base_path: &String,
    size: Option<&ImageSize>,
) -> Result<Image, Error> {
    let full_path = PathBuf::from(&base_path).join(filename);
    let image = Image::open(&full_path).map_err(Error::ImageOpen)?;

    if let Some(s) = size {
        return image
            .resize(
                ResizeDimensions::ShrinkToFit(s.width, s.height),
                ResizeMethod::Lanczos3,
            )
            .map_err(Error::ImageResize);
    }

    Ok(image)
}

pub fn process(args: &Args) -> Result<(), Error> {
    let image_size = args.parse_size()?;
    let files = list_files(&args.base_path)?;
    if files.is_empty() {
        return Err(Error::NoFiles);
    }

    let out_path = ensure_output_dir(&args.base_path)?;
    let mut failed: HashMap<&OsString, Error> = HashMap::new();
    let mut progress = Progress::new(files.len());

    for (idx, f) in files.iter().enumerate() {
        let compress_size = if args.disable_compress {
            None
        } else {
            Some(&image_size)
        };

        match process_file(f, &args.base_path, compress_size) {
            Err(e) => {
                failed.insert(f, e);
            }
            Ok(image) => {
                let output_filepath = get_output_filepath(&out_path, idx + 1);
                image.save(&output_filepath).map_err(Error::ImageSave)?;
            }
        }

        progress.increment();
    }

    match failed.len() {
        0 => println!("\nDone!"),
        _ => {
            for (f, e) in failed {
                eprintln!("failed: {}: {}", f.display(), e);
            }
        }
    }

    Ok(())
}
