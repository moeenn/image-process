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
    let ignore_exts = ["DS_Store"];
    let mut result = vec![];

    let files = std::fs::read_dir(dir_path).map_err(|e| Error::DirListError(e))?;
    for f in files {
        let f = f.map_err(|e| Error::FileStatError(e))?;
        let file_type = f.file_type().map_err(|e| Error::FileStatError(e))?;

        if file_type.is_file() && !file_type.is_symlink() {
            let filename = f.file_name();
            let extension = Path::new(&filename).extension();

            if let Some(ext) = extension
                && ignore_exts.contains(&ext.to_str().unwrap_or(""))
            {
                continue;
            }

            result.push(filename);
        }
    }

    Ok(result)
}

fn ensure_output_dir(base_path: &String) -> Result<PathBuf, Error> {
    let full_path = Path::new(&base_path).join(OUTPUT_DIR_NAME);
    fs::create_dir_all(&full_path).map_err(|e| Error::DirCreateError(e))?;
    Ok(full_path)
}

fn get_output_filepath(base_path: &PathBuf, index: usize) -> PathBuf {
    let filename = format!("{:04}.{}", index, OUTPUT_EXT);
    Path::new(&base_path).join(&filename)
}

fn process_file(
    filename: &OsString,
    base_path: &String,
    size: Option<&ImageSize>,
) -> Result<Image, Error> {
    let full_path = PathBuf::from(&base_path).join(&filename);
    let image = Image::open(&full_path).map_err(|e| Error::ImageOpenError(e))?;

    if let Some(s) = size {
        return Ok(image
            .resize(
                ResizeDimensions::ShrinkToFit(s.width, s.height),
                ResizeMethod::Lanczos3,
            )
            .map_err(|e| Error::ImageResizeError(e))?);
    }

    Ok(image)
}

pub fn process(args: &Args) -> Result<(), Error> {
    let image_size = args.parse_size()?;
    let files = list_files(&args.base_path)?;
    if files.len() == 0 {
        return Err(Error::NoFilesError);
    }

    let out_path = ensure_output_dir(&args.base_path)?;
    let mut failed: HashMap<&OsString, Error> = HashMap::new();
    let mut progress = Progress::new(files.len());

    for (idx, f) in files.iter().enumerate() {
        let compress_size = if !args.disable_compress {
            Some(&image_size)
        } else {
            None
        };

        match process_file(f, &args.base_path, compress_size) {
            Err(e) => {
                failed.insert(f, e);
            }
            Ok(image) => {
                let output_filepath = get_output_filepath(&out_path, idx + 1);
                image
                    .save(&output_filepath)
                    .map_err(|e| Error::ImageSaveError(e))?;
            }
        };

        progress.increment();
    }

    match failed.len() {
        0 => println!("\nDone!"),
        _ => {
            for (f, e) in failed {
                eprintln!("failed: {:?}: {}", f, e);
            }
        }
    };

    Ok(())
}
