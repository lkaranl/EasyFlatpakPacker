#!/usr/bin/env bash

# Script de instalação de dependências para EasyFlatpakPacker
# PopOS/Ubuntu/Debian

set -e

echo "=== Instalando dependências do EasyFlatpakPacker ==="
echo ""

echo "Atualizando lista de pacotes..."
sudo apt update

echo ""
echo "Instalando dependências de desenvolvimento GTK4/Libadwaita..."
sudo apt install -y \
    libgtk-4-dev \
    libadwaita-1-dev \
    build-essential \
    pkg-config \
    flatpak \
    flatpak-builder

echo ""
echo "=== Dependências instaladas com sucesso! ==="
echo ""
echo "Agora você pode compilar o projeto com:"
echo "  cargo build --release"
echo ""
echo "Ou executar diretamente com:"
echo "  cargo run --release"
