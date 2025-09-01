#!/bin/bash

# set_up.sh
# Este script orquesta la configuración de los proyectos de Python, C++ y Rust.

echo "Iniciando el proceso de configuración general..."
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )"

# --- 1. Configuración del proyecto de Python ---
echo -e "\n--- Configurando proyecto de Python (Pruebas_Python) ---"
PYTHON_DIR="$SCRIPT_DIR/../Pruebas_Python"
if [ -d "$PYTHON_DIR" ]; then
    cd "$PYTHON_DIR" || { echo "Error: No se pudo cambiar al directorio de Python."; exit 1; }
    if [ -f "setup_workspace.sh" ]; then
        echo "Ejecutando setup_workspace.sh para Python..."
        bash setup_workspace.sh
        if [ $? -eq 0 ]; then
            echo "Configuración del proyecto de Python completada con éxito."
        else
            echo "Error: La configuración del proyecto de Python falló."
            exit 1
        fi
    else
        echo "Error: setup_workspace.sh no encontrado en $PYTHON_DIR."
        exit 1
    fi
    cd - > /dev/null || { echo "Error: No se pudo regresar al directorio base."; exit 1; }  # Volver al directorio original
else
    echo "Error: No se encontró el directorio del proyecto de Python '$PYTHON_DIR'."
    exit 1
fi

# --- 2. Configuración del proyecto de C++ ---
echo -e "\n--- Configurando proyecto de C++ (Version1_Cpp) ---"
CPP_DIR="$SCRIPT_DIR/../Version1_Cpp"
if [ -d "$CPP_DIR" ]; then
    cd "$CPP_DIR" || { echo "Error: No se pudo cambiar al directorio de C++."; exit 1; }
    # Suponiendo que el script de configuración de C++ se llame setup.sh
    if [ -f "setup.sh" ]; then
        echo "Ejecutando setup.sh para C++..."
        bash setup.sh
        if [ $? -eq 0 ]; then
            echo "Configuración del proyecto de C++ completada con éxito."
        else
            echo "Error: La configuración del proyecto de C++ falló."
            exit 1
        fi
    else
        echo "Error: setup.sh no encontrado en $CPP_DIR. Asegúrese de que el script de configuración de C++ se llame 'setup.sh'."
        exit 1
    fi
    cd - > /dev/null || { echo "Error: No se pudo regresar al directorio base."; exit 1; }  # Volver al directorio original
else
    echo "Error: No se encontró el directorio del proyecto de C++ '$CPP_DIR'."
    exit 1
fi

# --- 3. Configuración del proyecto de Rust ---
echo -e "\n--- Configurando proyecto de Rust (version2_rust) ---"
RUST_DIR="$SCRIPT_DIR/../version2_rust"
if [ -d "$RUST_DIR" ]; then
    cd "$RUST_DIR" || { echo "Error: No se pudo cambiar al directorio de Rust."; exit 1; }
    echo "Ejecutando cargo build para Rust..."
    cargo build --release  # Use --release para compilaciones optimizadas, o solo 'cargo build' para debug
    if [ $? -eq 0 ]; then
        echo "Configuración del proyecto de Rust completada con éxito."
    else
        echo "Error: La configuración del proyecto de Rust falló."
        exit 1
    fi
    cd - > /dev/null || { echo "Error: No se pudo regresar al directorio base."; exit 1; }  # Volver al directorio original
else
    echo "Error: No se encontró el directorio del proyecto de Rust '$RUST_DIR'."
    exit 1
fi

echo -e "\nProceso de configuración general completado."
echo "Todos los proyectos deberían estar configurados ahora."

echo "Ejecutar ./run_servers.sh para abrir los servidores de modo predeterminado"
