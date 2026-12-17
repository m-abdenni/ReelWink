use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc::sync_channel,
        Arc,
    },
    thread,
    time::Instant,
};

pub struct Input {
    pub stream: cpal::Stream,
    pub peak: Arc<AtomicU32>,
    pub failed: Arc<AtomicBool>,
    pub writer: thread::JoinHandle<std::io::Result<()>>,
    pub path: PathBuf,
    pub rate: u32,
    pub channels: u16,
}

// Place each block on the video timeline. WASAPI loopback can stop
// delivering samples entirely while the output endpoint is silent.
fn gap(elapsed: f64, rate: u32, written: usize, block: usize) -> usize {
    let missing = ((elapsed * rate as f64) as usize).saturating_sub(written + block);
    if missing > rate as usize / 20 {
        missing
    } else {
        0
    }
}
pub fn capture(mic: bool, path: PathBuf, epoch: Instant) -> Result<Input, String> {
    let host = cpal::default_host();
    let device = if mic {
        host.default_input_device()
    } else {
        host.default_output_device()
    }
    .ok_or("No default audio device")?;
    let config = if mic {
        device.default_input_config()
    } else {
        device.default_output_config()
    }
    .map_err(|e| e.to_string())?;
    if config.sample_format() != cpal::SampleFormat::F32 {
        return Err("Select a Windows audio device with shared-mode float support.".into());
    }
    let rate = config.sample_rate().0;
    let channels = config.channels();
    let peak = Arc::new(AtomicU32::new(0));
    let level = peak.clone();
    let failed = Arc::new(AtomicBool::new(false));
    let (fault, overrun) = (failed.clone(), failed.clone());
    let (tx, rx) = sync_channel(128);
    let stream = device
        .build_input_stream(
            &config.into(),
            move |data: &[f32], _| {
                let max = data.iter().fold(0.0f32, |a, x| a.max(x.abs()));
                level.store((max * 100.) as u32, Relaxed);
                let samples: Vec<i16> = data.iter().map(|x| (x * 32767.) as i16).collect();
                if tx
                    .try_send((epoch.elapsed().as_secs_f64(), samples))
                    .is_err()
                {
                    overrun.store(true, Relaxed)
                }
            },
            move |_| fault.store(true, Relaxed),
            None,
        )
        .map_err(|e| e.to_string())?;
    let mut file = BufWriter::new(File::create_new(&path).map_err(|e| e.to_string())?);
    stream.play().map_err(|e| e.to_string())?;
    let writer = thread::spawn(move || {
        let mut written = 0;
        for (elapsed, data) in rx {
            let frames = data.len() / channels as usize;
            let padding = gap(elapsed, rate, written, frames);
            for _ in 0..padding * channels as usize {
                file.write_all(&[0, 0])?;
            }
            for x in data {
                file.write_all(&x.to_le_bytes())?;
            }
            written += frames + padding;
        }
        file.flush()
    });
    Ok(Input {
        stream,
        peak,
        failed,
        writer,
        path,
        rate,
        channels,
    })
}
#[test]
fn restores_silent_intervals() {
    assert_eq!(gap(2., 48000, 48000, 480), 47520);
    assert_eq!(gap(0.015, 48000, 0, 480), 0);
}
