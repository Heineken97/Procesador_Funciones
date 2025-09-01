#!/bin/bash

# run_test.sh
# Este script activa el entorno virtual de Python y ejecuta el script test_runner.py.

# --- Determinar el directorio absoluto del script ---
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )"

# --- Configuración ---
PYTHON_PROJECT_DIR="$SCRIPT_DIR/../Pruebas_Python"
TEST_SCRIPT="test_runner.py"

echo "Iniciando ejecución de pruebas..."

# --- 1. Activar entorno virtual de Python ---
echo -e "\n--- Activando entorno virtual de Python ---"
if [ -d "$PYTHON_PROJECT_DIR/venv" ]; then
    # Usar el script 'activate' para activar el entorno virtual en esta shell
    source "$PYTHON_PROJECT_DIR/venv/bin/activate"
    if [ $? -eq 0 ]; then
        echo "Entorno virtual de Python activado."
    else
        echo "Error: No se pudo activar el entorno virtual de Python."
        exit 1
    fi
else
    echo "Error: No se encontró el entorno virtual 'venv' en '$PYTHON_PROJECT_DIR'."
    echo "Por favor, ejecute 'set_up.sh' primero para crear el entorno virtual."
    exit 1
fi

# --- 2. Ejecutar el script de pruebas de Python ---
echo -e "\n--- Ejecutando script de pruebas de Python: $TEST_SCRIPT ---"
if [ -f "$PYTHON_PROJECT_DIR/$TEST_SCRIPT" ]; then
    # Asegurarse de estar en el directorio del proyecto para ejecutar correctamente el script
    (cd "$PYTHON_PROJECT_DIR" && python "$TEST_SCRIPT")
    if [ $? -eq 0 ]; then
        echo "Script de pruebas de Python ejecutado exitosamente."
    else
        echo "Error: Falló la ejecución del script de pruebas de Python."
        exit 1
    fi
else
    echo "Error: No se encontró el script de pruebas '$TEST_SCRIPT' en '$PYTHON_PROJECT_DIR'."
    exit 1
fi

# --- 3. Desactivar entorno virtual de Python (opcional pero recomendable) ---
# Esto asegura que la shell vuelva a su estado normal después de finalizar el script.
echo -e "\n--- Desactivando entorno virtual de Python ---"
if command -v deactivate &> /dev/null; then
    deactivate
    echo "Entorno virtual de Python desactivado."
else
    echo "Advertencia: No se encontró el comando 'deactivate'. El entorno virtual podría seguir activo."
fi

echo -e "\nEjecución de pruebas finalizada."

echo "Los resultados los puede visualizar en los prints anteriores o en el README.md"
echo "Estos se han guardado dentro de la carpeta del proyecto python con el nombre de test_results.csv"


