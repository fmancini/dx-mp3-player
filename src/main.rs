use dioxus::prelude::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod audio_player;
use audio_player::AudioPlayer;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut playlist = use_signal(|| Vec::<PathBuf>::new());
    let mut current_index = use_signal(|| 0usize);
    let mut is_playing = use_signal(|| false);
    let mut current_time = use_signal(|| 0.0);
    let mut duration = use_signal(|| 0.0);
    let mut volume = use_signal(|| 0.7);
    
    let player = use_signal(|| Arc::new(Mutex::new(AudioPlayer::new())));

    let add_files = move |_| {
        spawn(async move {
            if let Some(files) = rfd::AsyncFileDialog::new()
                .add_filter("Audio", &["mp3", "wav", "flac", "ogg"])
                .set_title("Seleccionar archivos de audio")
                .pick_files()
                .await
            {
                let mut new_files = Vec::new();
                for file in files {
                    new_files.push(file.path().to_path_buf());
                }
                playlist.write().extend(new_files);
            }
        });
    };

    let play_pause = move |_| {
        let binding = player.read();
        let mut player_lock = binding.lock().unwrap();
        if is_playing() {
            player_lock.pause();
            is_playing.set(false);
        } else {
            if playlist.read().is_empty() {
                return;
            }
            
            drop(player_lock);
            drop(binding);
            
            let playlist_len = playlist.read().len();
            let start_index = current_index();
            let mut attempts = 0;
            
            // Intentar reproducir desde el índice actual, saltando archivos con error
            while attempts < playlist_len {
                let idx = (start_index + attempts) % playlist_len;
                current_index.set(idx);
                
                let binding = player.read();
                let mut player_lock = binding.lock().unwrap();
                let file_path = playlist.read()[idx].clone();
                let file_name = file_path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("desconocido");
                
                match player_lock.play(&file_path) {
                    Ok(_) => {
                        is_playing.set(true);
                        if let Some(dur) = player_lock.get_duration() {
                            duration.set(dur);
                        }
                        println!("▶ Reproduciendo: {}", file_name);
                        break;
                    }
                    Err(e) => {
                        println!("⚠️ Error al reproducir '{}': {} - Saltando...", file_name, e);
                        attempts += 1;
                        drop(player_lock);
                        drop(binding);
                        
                        if attempts >= playlist_len {
                            is_playing.set(false);
                            println!("❌ No se pudo reproducir ningún archivo de la lista");
                        }
                    }
                }
            }
        }
    };

    let stop = move |_| {
        let binding = player.read();
        let mut player_lock = binding.lock().unwrap();
        player_lock.stop();
        is_playing.set(false);
        current_time.set(0.0);
    };

    let next_track = move |_| {
        if playlist.read().is_empty() {
            return;
        }
        
        let binding = player.read();
        let mut player_lock = binding.lock().unwrap();
        player_lock.stop();
        drop(player_lock);
        drop(binding);
        
        let playlist_len = playlist.read().len();
        let mut attempts = 0;
        
        // Intentar reproducir la siguiente pista, saltando las que den error
        while attempts < playlist_len {
            let new_index = (current_index() + 1) % playlist_len;
            current_index.set(new_index);
            
            let binding = player.read();
            let mut player_lock = binding.lock().unwrap();
            let file_path = playlist.read()[new_index].clone();
            let file_name = file_path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("desconocido");
            
            match player_lock.play(&file_path) {
                Ok(_) => {
                    is_playing.set(true);
                    if let Some(dur) = player_lock.get_duration() {
                        duration.set(dur);
                    }
                    println!("▶ Reproduciendo: {}", file_name);
                    break;
                }
                Err(e) => {
                    println!("⚠️ Error al reproducir '{}': {} - Saltando...", file_name, e);
                    attempts += 1;
                    drop(player_lock);
                    drop(binding);
                    
                    if attempts >= playlist_len {
                        is_playing.set(false);
                        println!("❌ No se pudo reproducir ningún archivo");
                    }
                }
            }
        }
    };

    let prev_track = move |_| {
        if playlist.read().is_empty() {
            return;
        }
        
        let binding = player.read();
        let mut player_lock = binding.lock().unwrap();
        player_lock.stop();
        drop(player_lock);
        drop(binding);
        
        let playlist_len = playlist.read().len();
        let mut attempts = 0;
        
        // Intentar reproducir la pista anterior, saltando las que den error
        while attempts < playlist_len {
            let new_index = if current_index() == 0 {
                playlist_len - 1
            } else {
                current_index() - 1
            };
            current_index.set(new_index);
            
            let binding = player.read();
            let mut player_lock = binding.lock().unwrap();
            let file_path = playlist.read()[new_index].clone();
            let file_name = file_path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("desconocido");
            
            match player_lock.play(&file_path) {
                Ok(_) => {
                    is_playing.set(true);
                    if let Some(dur) = player_lock.get_duration() {
                        duration.set(dur);
                    }
                    println!("▶ Reproduciendo: {}", file_name);
                    break;
                }
                Err(e) => {
                    println!("⚠️ Error al reproducir '{}': {} - Saltando...", file_name, e);
                    attempts += 1;
                    drop(player_lock);
                    drop(binding);
                    
                    if attempts >= playlist_len {
                        is_playing.set(false);
                        println!("❌ No se pudo reproducir ningún archivo");
                    }
                }
            }
        }
    };

    let mut play_track = move |index: usize| {
        let binding = player.read();
        let mut player_lock = binding.lock().unwrap();
        player_lock.stop();
        current_index.set(index);
        
        let file_path = playlist.read()[index].clone();
        let file_name = file_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("desconocido");
            
        match player_lock.play(&file_path) {
            Ok(_) => {
                is_playing.set(true);
                if let Some(dur) = player_lock.get_duration() {
                    duration.set(dur);
                }
                println!("▶ Reproduciendo: {}", file_name);
            }
            Err(e) => {
                println!("⚠️ Error al reproducir '{}': {}", file_name, e);
                is_playing.set(false);
            }
        }
    };

    let change_volume = move |evt: Event<FormData>| {
        if let Ok(val) = evt.value().parse::<f32>() {
            let vol = val / 100.0;
            volume.set(vol);
            let binding = player.read();
            let player_lock = binding.lock().unwrap();
            player_lock.set_volume(vol);
        }
    };

    let seek = move |evt: Event<FormData>| {
        if let Ok(val) = evt.value().parse::<f64>() {
            let binding = player.read();
            let player_lock = binding.lock().unwrap();
            player_lock.seek(Duration::from_secs_f64(val));
            current_time.set(val);
        }
    };

    let clear_playlist = move |_| {
        let binding = player.read();
        let mut player_lock = binding.lock().unwrap();
        player_lock.stop();
        is_playing.set(false);
        playlist.write().clear();
        current_index.set(0);
        current_time.set(0.0);
        duration.set(0.0);
    };

    use_future(move || async move {
        loop {
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            if is_playing() {
                let binding = player.read();
                let player_lock = binding.lock().unwrap();
                
                // Verificar si la canción terminó
                let is_empty = player_lock.is_playing() == false;
                
                if let Some(pos) = player_lock.get_position() {
                    current_time.set(pos);
                    
                    // Si la canción terminó (sink está vacío), pasar a la siguiente
                    if is_empty {
                        drop(player_lock);
                        drop(binding);
                        
                        // Avanzar a la siguiente pista
                        if !playlist.read().is_empty() {
                            let playlist_len = playlist.read().len();
                            let mut attempts = 0;
                            let max_attempts = playlist_len;
                            
                            // Intentar reproducir la siguiente pista, saltando las que den error
                            while attempts < max_attempts {
                                let new_index = (current_index() + 1) % playlist_len;
                                current_index.set(new_index);
                                
                                let binding = player.read();
                                let mut player_lock = binding.lock().unwrap();
                                let file_path = playlist.read()[new_index].clone();
                                let file_name = file_path.file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("desconocido");
                                
                                match player_lock.play(&file_path) {
                                    Ok(_) => {
                                        if let Some(dur) = player_lock.get_duration() {
                                            duration.set(dur);
                                        }
                                        println!("Reproduciendo: {}", file_name);
                                        break; // Éxito, salir del loop
                                    }
                                    Err(e) => {
                                        println!("⚠️ Error al reproducir '{}': {} - Saltando a la siguiente...", file_name, e);
                                        attempts += 1;
                                        drop(player_lock);
                                        drop(binding);
                                        
                                        // Si todos los archivos fallaron, detener reproducción
                                        if attempts >= max_attempts {
                                            is_playing.set(false);
                                            println!("❌ No se pudo reproducir ningún archivo de la lista");
                                        }
                                    }
                                }
                            }
                        } else {
                            is_playing.set(false);
                        }
                    }
                }
            }
        }
    });

    let format_time = |seconds: f64| -> String {
        let mins = (seconds / 60.0).floor() as u32;
        let secs = (seconds % 60.0).floor() as u32;
        format!("{:02}:{:02}", mins, secs)
    };

    let current_file_name = if !playlist.read().is_empty() && current_index() < playlist.read().len() {
        playlist.read()[current_index()]
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Sin título")
            .to_string()
    } else {
        "No hay pista seleccionada".to_string()
    };

    rsx! {
        style { {include_str!("../assets/style.css")} }
        div { class: "app-container",
            div { class: "header",
                h1 { "♫ Reproductor MP3" }
            }
            
            div { class: "player-section",
                div { class: "now-playing",
                    div { class: "track-info",
                        h2 { "{current_file_name}" }
                        div { class: "time-info",
                            span { "{format_time(current_time())}" }
                            span { " / " }
                            span { "{format_time(duration())}" }
                        }
                    }
                    
                    input {
                        r#type: "range",
                        class: "seek-bar",
                        min: "0",
                        max: "{duration()}",
                        value: "{current_time()}",
                        oninput: seek,
                    }
                }
                
                div { class: "controls",
                    button { class: "control-btn", onclick: prev_track, "⏮" }
                    button { class: "control-btn play-btn", onclick: play_pause,
                        if is_playing() { "⏸" } else { "▶" }
                    }
                    button { class: "control-btn", onclick: stop, "⏹" }
                    button { class: "control-btn", onclick: next_track, "⏭" }
                }
                
                div { class: "volume-control",
                    span { "🔊" }
                    input {
                        r#type: "range",
                        class: "volume-slider",
                        min: "0",
                        max: "100",
                        value: "{volume() * 100.0}",
                        oninput: change_volume,
                    }
                    span { "{(volume() * 100.0) as u32}%" }
                }
            }
            
            div { class: "playlist-section",
                div { class: "playlist-header",
                    h3 { "Lista de reproducción ({playlist.read().len()} pistas)" }
                    div { class: "playlist-actions",
                        button { class: "btn btn-primary", onclick: add_files, "+ Agregar archivos" }
                        button { class: "btn btn-danger", onclick: clear_playlist, "× Limpiar" }
                    }
                }
                
                div { class: "playlist",
                    if playlist.read().is_empty() {
                        div { class: "empty-playlist",
                            p { "No hay archivos en la lista de reproducción" }
                            p { class: "hint", "Haz clic en 'Agregar archivos' para comenzar" }
                        }
                    } else {
                        for (index , file) in playlist.read().iter().enumerate() {
                            div {
                                key: "{index}",
                                class: if index == current_index() { "playlist-item active" } else { "playlist-item" },
                                onclick: move |_| play_track(index),
                                div { class: "track-number", "{index + 1}" }
                                div { class: "track-name",
                                    {file.file_name().and_then(|n| n.to_str()).unwrap_or("Desconocido")}
                                }
                                if index == current_index() && is_playing() {
                                    div { class: "playing-indicator", "♪" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
