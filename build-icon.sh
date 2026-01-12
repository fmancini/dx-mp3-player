#!/bin/bash

# Script para crear iconos PNG desde SVG usando ImageMagick o rsvg-convert

if command -v rsvg-convert &> /dev/null; then
    echo "Usando rsvg-convert..."
    rsvg-convert -w 512 -h 512 assets/icon.svg -o assets/icon.png
    rsvg-convert -w 1024 -h 1024 assets/icon.svg -o assets/icon@2x.png
elif command -v convert &> /dev/null; then
    echo "Usando ImageMagick..."
    convert -background none -resize 512x512 assets/icon.svg assets/icon.png
    convert -background none -resize 1024x1024 assets/icon.svg assets/icon@2x.png
else
    echo "Error: Necesitas instalar rsvg-convert o ImageMagick"
    echo "  brew install librsvg"
    echo "  o"
    echo "  brew install imagemagick"
    exit 1
fi

echo "Iconos creados exitosamente!"
