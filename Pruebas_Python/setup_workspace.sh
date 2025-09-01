#!/bin/bash
set -e

# Ruta base del proyecto
BASE_DIR="$(pwd)"

echo " Configurando workspace en: $BASE_DIR"

# Crear entorno virtual
if [ ! -d "venv" ]; then
    echo " Creando entorno virtual..."
    python3 -m venv venv
else
    echo " Entorno virtual ya existe"
fi

# Activar entorno virtual
source venv/bin/activate

# Instalar dependencias necesarias
echo " Instalando dependencias..."
pip install --upgrade pip
pip install requests pandas matplotlib

echo " Workspace listo!"
echo ""
echo " Para usarlo, activar el entorno con:"
echo "   source $BASE_DIR/venv/bin/activate"
echo ""
echo " Ejecutar pruebas con:"
echo "   python tests_runner.py"
