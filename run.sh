#!/bin/bash

# run.sh
# Punto de entrada principal para configurar, ejecutar servidores y realizar pruebas del proyecto.

# --- Determinar el directorio absoluto del script ---
# Esto asegura que el script pueda encontrar sus sub-scripts sin importar desde dónde se ejecute.
MAIN_SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )"
SCRIPTS_DIR="$MAIN_SCRIPT_DIR/scripts"

echo "Iniciando orquestación completa del proyecto..."

# --- 1. Ejecutar configuración ---
echo -e "\n--- Paso 1: Ejecutando configuración del proyecto ---"
if [ -f "$SCRIPTS_DIR/setup_projects.sh" ]; then
    bash "$SCRIPTS_DIR/setup_projects.sh"
    if [ $? -ne 0 ]; then
        echo "Error: Falló la configuración. Abortando."
        exit 1
    fi
else
    echo "Error: No se encontró set_up.sh en $SCRIPTS_DIR. Abortando."
    exit 1
fi

# --- 2. Lanzar servidores ---
echo -e "\n--- Paso 2: Lanzando servidores ---"
# Nota: setup_projects.sh lanza los servidores en nuevas terminales y luego finaliza,
# por lo tanto, este script continuará inmediatamente.
if [ -f "$SCRIPTS_DIR/run_servers.sh" ]; then
    bash "$SCRIPTS_DIR/run_servers.sh"
    if [ $? -ne 0 ]; then
        echo "Error: Falló el lanzamiento de los servidores. Abortando."
        exit 1
    fi
else
    echo "Error: No se encontró setup_projects.sh en $SCRIPTS_DIR. Abortando."
    exit 1
fi

# Darle a los servidores unos segundos para inicializar
echo "Esperando unos segundos para que los servidores se inicialicen..."
sleep 5

# --- 3. Ejecutar pruebas ---
echo -e "\n--- Paso 3: Ejecutando pruebas ---"
if [ -f "$SCRIPTS_DIR/run_test.sh" ]; then
    bash "$SCRIPTS_DIR/run_test.sh"
    if [ $? -ne 0 ]; then
        echo "Error: Las pruebas fallaron. Verifique los logs del servidor y los resultados de prueba."
        # No salir aquí, permitir mensaje de cierre
    fi
else
    echo "Error: No se encontró run_test.sh en $SCRIPTS_DIR. Omitiendo pruebas."
fi

echo -e "\nOrquestación completa del proyecto finalizada."
echo "Recuerde cerrar manualmente las ventanas de terminal de los servidores cuando haya terminado."
