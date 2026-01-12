use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::audio::{SampleBuffer, SignalSpec};
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;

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

        // Usar Symphonia directamente (más robusto y tolerante)
        self.play_with_symphonia(file_path)
    }

    fn play_with_symphonia(&mut self, file_path: &Path) -> Result<(), String> {
        let file = File::open(file_path)
            .map_err(|e| format!("Error al abrir archivo: {}", e))?;
        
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
            .map_err(|e| format!("Error al detectar formato: {}", e))?;

        let mut format = probed.format;
        let track = format.default_track()
            .ok_or("No se encontró pista de audio")?;

        let dec_opts: DecoderOptions = Default::default();
        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &dec_opts)
            .map_err(|e| format!("Error al crear decodificador: {}", e))?;

        let track_id = track.id;
        let spec = decoder.codec_params().clone();
        
        // Crear buffer para samples
        let mut sample_buf = None;
        let mut samples = Vec::new();

        // Decodificar todo el audio
        loop {
            let packet = match format.next_packet() {
                Ok(packet) => packet,
                Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(SymphoniaError::ResetRequired) => continue,
                Err(e) => {
                    eprintln!("⚠️ Error al leer packet (continuando): {}", e);
                    continue;
                }
            };

            if packet.track_id() != track_id {
                continue;
            }

            match decoder.decode(&packet) {
                Ok(decoded) => {
                    if sample_buf.is_none() {
                        let duration = decoded.capacity() as u64;
                        sample_buf = Some(SampleBuffer::<f32>::new(duration, *decoded.spec()));
                    }

                    if let Some(buf) = &mut sample_buf {
                        buf.copy_interleaved_ref(decoded);
                        samples.extend_from_slice(buf.samples());
                    }
                }
                Err(e) => {
                    eprintln!("⚠️ Error al decodificar packet (continuando): {}", e);
                    continue;
                }
            }
        }

        if samples.is_empty() {
            return Err("No se pudieron decodificar samples de audio".to_string());
        }

        // Crear source desde los samples decodificados
        let sample_rate = spec.sample_rate.unwrap_or(44100);
        let channels = spec.channels.map(|c| c.count()).unwrap_or(2) as u16;
        
        let source = SymphoniaSource::new(samples, sample_rate, channels);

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

// Source personalizado para reproducir audio decodificado con Symphonia
struct SymphoniaSource {
    samples: Vec<f32>,
    position: usize,
    sample_rate: u32,
    channels: u16,
}

impl SymphoniaSource {
    fn new(samples: Vec<f32>, sample_rate: u32, channels: u16) -> Self {
        Self {
            samples,
            position: 0,
            sample_rate,
            channels,
        }
    }
}

impl Iterator for SymphoniaSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.position < self.samples.len() {
            let sample = self.samples[self.position];
            self.position += 1;
            Some(sample)
        } else {
            None
        }
    }
}

impl Source for SymphoniaSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.samples.len() - self.position)
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        let total_samples = self.samples.len() as u64;
        let samples_per_channel = total_samples / self.channels as u64;
        let duration_secs = samples_per_channel as f64 / self.sample_rate as f64;
        Some(Duration::from_secs_f64(duration_secs))
    }
}
