//! Microphone capture via cpal.
//!
//! The cpal data callback only pushes floats into a shared [`AudioBuffer`]; it
//! never does parsing, VAD, or transcription. Conversion to f32 and channel
//! downmixing (stereo → mono) happen here.

use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};

use crate::errors::AppError;

use super::AudioBuffer;

/// An open input stream together with the configuration it was opened with.
pub struct CaptureHandle {
    #[allow(dead_code)] // keeping the stream alive is the point
    stream: cpal::Stream,
    pub device_id: String,
    pub sample_rate: u32,
    pub channels: u16,
}

/// Opens a microphone stream and starts pushing samples into `buffer`.
///
/// A chosen microphone that is no longer plugged in gives way to the
/// computer's own choice: hearing something beats refusing to listen.
pub fn start_capture(device_id: &str, buffer: Arc<AudioBuffer>) -> Result<CaptureHandle, AppError> {
    let device = match super::device::find_device(device_id)? {
        Some(device) => device,
        None => {
            tracing::warn!(device = %device_id, "microphone not found; using the default one");
            cpal::default_host()
                .default_input_device()
                .ok_or_else(|| AppError::AudioDeviceNotFound(device_id.to_string()))?
        }
    };

    let supported = device
        .default_input_config()
        .map_err(|e| AppError::AudioQueryFailed(e.to_string()))?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = config.channels;
    let sample_rate = config.sample_rate; // cpal 0.18: SampleRate is u32

    // Open the microphone in its own format; not all of them offer floats.
    let stream = match format {
        SampleFormat::I8 => open::<i8>(&device, config, buffer),
        SampleFormat::I16 => open::<i16>(&device, config, buffer),
        SampleFormat::I24 => open::<cpal::I24>(&device, config, buffer),
        SampleFormat::I32 => open::<i32>(&device, config, buffer),
        SampleFormat::U8 => open::<u8>(&device, config, buffer),
        SampleFormat::U16 => open::<u16>(&device, config, buffer),
        SampleFormat::F64 => open::<f64>(&device, config, buffer),
        _ => open::<f32>(&device, config, buffer),
    }?;

    stream
        .play()
        .map_err(|e| AppError::AudioCaptureFailed(e.to_string()))?;

    tracing::info!(
        device = %device_id,
        sample_rate,
        channels = %channels,
        "audio device initialized"
    );

    Ok(CaptureHandle {
        stream,
        device_id: device_id.to_string(),
        sample_rate,
        channels,
    })
}

/// Builds the input stream for one sample format.
fn open<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    buffer: Arc<AudioBuffer>,
) -> Result<cpal::Stream, AppError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels.max(1));
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                let mono: Vec<f32> = data
                    .chunks(channels)
                    .map(|frame| {
                        frame.iter().map(|s| f32::from_sample(*s)).sum::<f32>() / channels as f32
                    })
                    .collect();
                buffer.push(&mono);
            },
            |err| tracing::warn!(error = %err, "audio input stream error"),
            None,
        )
        .map_err(|e| AppError::AudioCaptureFailed(e.to_string()))
}
