#!/bin/bash
set -e

echo "[INFO] Instalando dependencias del sistema..."
sudo apt update -y
sudo apt install -y build-essential cmake git curl wget

echo "[INFO] Preparando carpeta include..."
mkdir -p include

# Descargar cpp-httplib si no existe
if [ ! -f include/httplib.h ]; then
    echo "[INFO] Descargando cpp-httplib..."
    wget -q https://raw.githubusercontent.com/yhirose/cpp-httplib/master/httplib.h -O include/httplib.h
else
    echo "[INFO] cpp-httplib ya existe, omitido."
fi

# Descargar nlohmann/json si no existe
if [ ! -f include/json.hpp ]; then
    echo "[INFO] Descargando nlohmann/json..."
    wget -q https://raw.githubusercontent.com/nlohmann/json/develop/single_include/nlohmann/json.hpp -O include/json.hpp
else
    echo "[INFO] nlohmann/json ya existe, omitido."
fi

echo "[INFO] Creando carpeta build..."
rm -rf build
mkdir build
cd build

echo "[INFO] Configurando proyecto con CMake..."
cmake ..

echo "[INFO] Compilando proyecto..."
make -j$(nproc)

echo "[INFO] Compilación completada"

echo " Ejecucion manual con:"
echo "    ./build/server <num_workers> <puerto>"

echo " Pruebas unitarias C++ para modulos individuales disponible:"
echo "    ./build/tests"


