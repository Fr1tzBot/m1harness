#![allow(dead_code)]
use nokhwa::{
    pixel_format::RgbFormat,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType},
    Camera,
};

const FLUSH_FRAMES: usize = 4; //V4L2 default buffer queue depth

pub struct CaptureController {
    camera: Camera
}

impl CaptureController {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let format = RequestedFormat::new::<RgbFormat>(
            RequestedFormatType::AbsoluteHighestResolution,
        );
        let mut camera = Camera::new(CameraIndex::Index(0), format)?;
        camera.open_stream()?;

        //Discard initial frames to allow it to settle
        for _ in 0..10 {
            camera.frame()?;
        }
        Ok(Self { camera })
    }

    pub fn capture(&mut self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        //The driver queues frames while we're idle, so drain the stale ones before grabbing a fresh frame
        for _ in 0..FLUSH_FRAMES {
            self.camera.frame()?;
        }
        let frame = self.camera.frame()?;
        let img = frame.decode_image::<RgbFormat>()?;
        img.save(path)?;
        Ok(())
    }
}
