# ♫ MP3 Player - Reproductor Desktop con Dioxus

Un reproductor de música moderno y elegante construido con Rust y el framework Dioxus para aplicaciones desktop. Diseñado con interfaz nativa de macOS, efectos de vidrio esmerilado y controles al estilo del sistema.

## ✨ Características

### Reproducción de Audio
- 🎶 Soporte para MP3, WAV, FLAC y OGG
- 📝 Lista de reproducción completa con gestión de pistas
- ⏯️ Controles de reproducción: play, pause, stop, siguiente, anterior
- 🔊 Control de volumen ajustable en tiempo real
- ⏱️ Barra de progreso con seek y visualización de tiempo
- 📊 Detección automática de duración de archivos con Symphonia

### Interfaz Nativa de macOS
- 🎨 Diseño con efectos de vidrio esmerilado (backdrop blur)
- 🔘 Botones con gradientes nativos de macOS
- 🎯 Iconos y símbolos del sistema (SF Symbols style)
- 🌈 Colores del sistema: azul (#007aff) y rojo (#ff3b30)
- ✨ Animaciones suaves con curvas de aceleración nativas
- 🖱️ Diálogos de archivo nativos con rfd
- � Empaquetado como aplicación .app con icono personalizado

## 🛠️ Requisitos previos

- Rust (versión 1.70 o superior)
- Cargo (incluido con Rust)
- Dioxus CLI (recomendado)
- librsvg (para generar iconos PNG desde SVG)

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

2. Instala el CLI de Dioxus:

```bash
cargo install dioxus-cli
```

3. Instala librsvg para generar iconos (solo necesario para bundle):

```bash
brew install librsvg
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

### Crear bundle para distribución:

```bash
# Genera los iconos PNG desde SVG
./build-icon.sh

# Crea el bundle .app y .dmg
dx bundle --platform desktop
```

La aplicación empaquetada estará en:
- `.app`: `target/dx/dx-mp3-player/bundle/macos/bundle/macos/DxMp3Player.app`
- `.dmg`: `target/dx/dx-mp3-player/bundle/macos/bundle/dmg/DxMp3Player_0.1.0_aarch64.dmg`

## 📖 Uso

1. **Agregar archivos**: Haz clic en el botón "+ Agregar archivos" para seleccionar archivos de audio
2. **Reproducir**: Haz clic en cualquier pista de la lista o usa el botón ▶
3. **Controles**:
   - ⏮ Pista anterior
   - ▶/⏸ Play/Pause
   - ⏹ Stop
   - ⏭ Pista siguiente
4. **Volumen**: Ajusta el volumen con el control deslizante (0-100%)
5. **Seek**: Usa la barra de progreso para navegar dentro de la pista
6. **Limpiar**: Usa el botón "× Limpiar" para vaciar la lista de reproducción

## 🏗️ Estructura del proyecto

```
dx-mp3-player/
├── Cargo.toml              # Dependencias y configuración del proyecto
├── Dioxus.toml            # Configuración de Dioxus (ventana, bundle, icono)
├── README.md              # Este archivo
├── build-icon.sh          # Script para generar iconos PNG desde SVG
├── assets/
│   ├── style.css          # Estilos nativos de macOS
│   ├── icon.svg           # Icono vectorial (fuente)
│   ├── icon.png           # Icono 512x512 (generado)
│   └── icon@2x.png        # Icono 1024x1024 (generado)
└── src/
    ├── main.rs            # Punto de entrada y UI con componentes Dioxus
    └── audio_player.rs    # Motor de reproducción con rodio y symphonia
```

## 🔧 Dependencias principales

- **dioxus** (0.7): Framework para aplicaciones desktop multiplataforma
- **rodio** (0.19): Motor de reproducción de audio
- **symphonia** (0.5): Decodificación y metadatos de archivos de audio
- **rfd** (0.15): Diálogos de archivo nativos del sistema
- **tokio** (1.0): Runtime asíncrono para actualizaciones en tiempo real
- **serde** (1.0): Serialización/deserialización

## 🎨 Personalización

### Estilos
Puedes personalizar los estilos editando `assets/style.css`. El diseño actual usa:
- Colores del sistema de macOS: azul (#007aff), rojo (#ff3b30)
- Efectos de vidrio esmerilado con `backdrop-filter`
- Gradientes verticales en botones
- Sombras multicapa para profundidad

### Icono
Para cambiar el icono:
1. Edita `assets/icon.svg`
2. Ejecuta `./build-icon.sh` para generar los PNG
3. Ejecuta `dx bundle` para empaquetar con el nuevo icono

## 🐛 Solución de problemas

### Error al crear bundle (icono SVG no reconocido)

Si obtienes un error sobre el formato SVG:

```bash
# Instala librsvg
brew install librsvg

# Genera los iconos PNG
./build-icon.sh
```

### Error de audio en Linux

Si encuentras problemas con el audio en Linux:

```bash
# Ubuntu/Debian
sudo apt-get install libasound2-dev

# Fedora
sudo dnf install alsa-lib-devel

# Arch
sudo pacman -S alsa-lib
```

### Error de compilación

Asegúrate de tener la última versión de Rust:

```bash
rustup update
```

### La barra de progreso no funciona

La duración se calcula automáticamente con Symphonia. Si no aparece:
- Verifica que el archivo de audio tenga metadatos válidos
- Algunos formatos pueden no incluir información de duración

## 📝 Licencia

Este proyecto es de código abierto y está disponible bajo la licencia MIT.

## 🤝 Contribuciones

Las contribuciones son bienvenidas. Siéntete libre de abrir issues o pull requests.

## 🙏 Agradecimientos

- [Dioxus](https://dioxuslabs.com/) - Framework de aplicaciones multiplataforma
- [Rodio](https://github.com/RustAudio/rodio) - Motor de reproducción de audio
- [Symphonia](https://github.com/pdeljanov/Symphonia) - Decodificación y metadatos de audio
- [rfd](https://github.com/PolyMeilex/rfd) - Diálogos nativos
- Comunidad de Rust 🦀

---

Hecho con ❤️ y Rust 🦀
