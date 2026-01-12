use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

pub struct AudioPlayer {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    duration: Option<f64>,
}

impl AudioPlayer {
    pub fn new() -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => AudioPlayer {
                _stream: Some(stream),
                stream_handle: Some(handle),
                sink: None,
                duration: None,
            },
            Err(e) => {
                eprintln!("Error al inicializar el stream de audio: {}", e);
                AudioPlayer {
                    _stream: None,
                    stream_handle: None,
                    sink: None,
                    duration: None,
                }
            }
        }
    }

    pub fn play(&mut self, file_path: &Path) -> Result<(), String> {
        if self.stream_handle.is_none() {
            return Err("No hay stream de audio disponible".to_string());
        }

        self.stop();

        self.duration = self.calculate_duration(file_path);

        let file = File::open(file_path)
            .map_err(|e| format!("Error al abrir archivo: {}", e))?;
        
        let source = Decoder::new(BufReader::new(file))
            .map_err(|e| format!("Error al decodificar audio: {}", e))?;

        let sink = Sink::try_new(self.stream_handle.as_ref().unwrap())
            .map_err(|e| format!("Error al crear sink: {}", e))?;

        sink.append(source);
        sink.play();
        
        self.sink = Some(sink);
        Ok(())
    }

    fn calculate_duration(&self, file_path: &Path) -> Option<f64> {
        let file = File::open(file_path).ok()?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        let mut hint = Hint::new();
        if let Some(extension) = file_path.extension() {
            if let Some(ext_str) = extension.to_str() {
                hint.with_extension(ext_str);
            }
        }

        let meta_opts: MetadataOptions = Default::default();
        let fmt_opts: FormatOptions = Default::default();

        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &fmt_opts, &meta_opts)
            .ok()?;

        let track = probed.format.default_track()?;
        
        if let Some(time_base) = track.codec_params.time_base {
            if let Some(n_frames) = track.codec_params.n_frames {
                let duration_secs = time_base.calc_time(n_frames).seconds as f64;
                return Some(duration_secs);
            }
        }

        None
    }

    pub fn pause(&mut self) {
        if let Some(sink) = &self.sink {
            sink.pause();
        }
    }

    pub fn resume(&mut self) {
        if let Some(sink) = &self.sink {
            sink.play();
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.duration = None;
    }

    pub fn set_volume(&self, volume: f32) {
        if let Some(sink) = &self.sink {
            sink.set_volume(volume);
        }
    }

    pub fn get_position(&self) -> Option<f64> {
        self.sink.as_ref().map(|sink| {
            sink.get_pos().as_secs_f64()
        })
    }

    pub fn get_duration(&self) -> Option<f64> {
        self.duration
    }

    pub fn seek(&self, position: Duration) {
        if let Some(sink) = &self.sink {
            let _ = sink.try_seek(position);
        }
    }

    pub fn is_playing(&self) -> bool {
        self.sink.as_ref().map_or(false, |sink| !sink.is_paused() && !sink.empty())
    }
}
