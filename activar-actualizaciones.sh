#!/bin/bash
# Activa las actualizaciones de Mando Desktop en el Gestor de
# actualizaciones de Linux Mint (una sola vez). Pide la contrasena
# de Teo para escribir en /etc/apt y en /usr/share/keyrings.
set -e
BASE="https://teohdiaz66.github.io/mando-desktop"
KEY="/usr/share/keyrings/mando-desktop.gpg"
curl -fsSL "$BASE/mando-repo-key.asc" | sudo gpg --batch --yes --dearmor -o "$KEY"
echo "deb [arch=amd64 signed-by=$KEY] $BASE/ ./" | sudo tee /etc/apt/sources.list.d/mando-desktop.list > /dev/null
sudo apt-get update
echo ""
echo "Listo: las proximas versiones de Mando Desktop saldran en el"
echo "Gestor de actualizaciones de Linux, como cualquier otra app."
