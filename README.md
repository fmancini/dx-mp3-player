# 🎵 Reproductor MP3 Desktop con Dioxus

Un reproductor de música moderno y elegante construido con Rust y el framework Dioxus para aplicaciones desktop multiplataforma.

## ✨ Características

- 🎶 Reproducción de archivos MP3, WAV, FLAC y OGG
- 📝 Lista de reproducción completa
- ⏯️ Controles de reproducción (play, pause, stop, siguiente, anterior)
- 🔊 Control de volumen
- ⏱️ Barra de progreso con seek
- 🎨 Interfaz moderna con gradientes y animaciones
- 🖱️ Selección de archivos mediante diálogo nativo
- 📱 Interfaz responsive y atractiva

## 🛠️ Requisitos previos

- Rust (versión 1.70 o superior)
- Cargo (incluido con Rust)

### Instalación de Rust

Si no tienes Rust instalado, puedes instalarlo desde [rustup.rs](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## 🚀 Instalación

1. Clona o navega al directorio del proyecto:

```bash
cd dx-mp3-player
```

2. Instala el CLI de Dioxus (opcional pero recomendado):

```bash
cargo install dioxus-cli
```

## ▶️ Ejecución

### Modo desarrollo (con hot-reload):

```bash
dx serve --platform desktop
```

o si no tienes el CLI de Dioxus:

```bash
cargo run
```

### Modo producción (optimizado):

```bash
cargo build --release
./target/release/dx-mp3-player
```

## 📖 Uso

1. **Agregar archivos**: Haz clic en el botón "➕ Agregar archivos" para seleccionar archivos de audio
2. **Reproducir**: Haz clic en cualquier pista de la lista o usa el botón ▶️
3. **Controles**:
   - ⏮️ Pista anterior
   - ▶️/⏸️ Play/Pause
   - ⏹️ Stop
   - ⏭️ Pista siguiente
4. **Volumen**: Ajusta el volumen con el control deslizante
5. **Seek**: Usa la barra de progreso para navegar dentro de la pista
6. **Limpiar**: Usa el botón "🗑️ Limpiar" para vaciar la lista de reproducción

## 🏗️ Estructura del proyecto

```
dx-mp3-player/
├── Cargo.toml              # Dependencias y configuración del proyecto
├── Dioxus.toml            # Configuración de Dioxus
├── README.md              # Este archivo
├── assets/
│   └── style.css          # Estilos de la aplicación
└── src/
    ├── main.rs            # Punto de entrada y UI
    └── audio_player.rs    # Módulo de reproducción de audio
```

## 🔧 Dependencias principales

- **dioxus**: Framework para aplicaciones multiplataforma
- **rodio**: Biblioteca de reproducción de audio
- **rfd**: Diálogos de archivo nativos
- **serde**: Serialización/deserialización

## 🎨 Personalización

Puedes personalizar los estilos editando el archivo `assets/style.css`. Los colores principales utilizan un gradiente púrpura que puedes modificar según tus preferencias.

## 🐛 Solución de problemas

### Error de audio en Linux

Si encuentras problemas con el audio en Linux, asegúrate de tener instaladas las bibliotecas de desarrollo de ALSA:

```bash
# Ubuntu/Debian
sudo apt-get install libasound2-dev

# Fedora
sudo dnf install alsa-lib-devel

# Arch
sudo pacman -S alsa-lib
```

### Error de compilación

Si tienes problemas al compilar, asegúrate de tener la última versión de Rust:

```bash
rustup update
```

## 📝 Licencia

Este proyecto es de código abierto y está disponible bajo la licencia MIT.

## 🤝 Contribuciones

Las contribuciones son bienvenidas. Siéntete libre de abrir issues o pull requests.

## 🙏 Agradecimientos

- [Dioxus](https://dioxuslabs.com/) - Framework de aplicaciones
- [Rodio](https://github.com/RustAudio/rodio) - Biblioteca de audio
- Comunidad de Rust

---

Hecho con ❤️ y Rust 🦀
