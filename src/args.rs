use crate::error::Error;
use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
pub struct Args {
    #[arg(short, long, default_value_t = ".".into())]
    pub base_path: String,

    #[arg(short, long, default_value_t = false)]
    pub disable_compress: bool,

    #[arg(short, long, default_value_t = "1920,1080".into())]
    size: String,
}

pub struct ImageSize {
    pub width: usize,
    pub height: usize,
}

impl Args {
    pub fn parse_size(&self) -> Result<ImageSize, Error> {
        let pieces: Vec<&str> = self.size.split(',').collect();
        match pieces.as_slice() {
            [width, height] => Ok(ImageSize {
                width: match width.parse::<usize>() {
                    Ok(w) => w,
                    Err(_) => return Err(Error::ImageSizeParse),
                },
                height: match height.parse::<usize>() {
                    Ok(h) => h,
                    Err(_) => return Err(Error::ImageSizeParse),
                },
            }),
            _ => Err(Error::ImageSizeParse),
        }
    }
}
