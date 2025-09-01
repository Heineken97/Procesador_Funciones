#!/bin/bash

# setup_projects.sh
# Este script lanza los servidores de C++ y Rust en ventanas de terminal separadas.

# --- Determinar el directorio absoluto del script ---
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )"

# --- Configuración ---
CPP_NUM_WORKERS=4
CPP_PORT=8080
RUST_NUM_WORKERS=4
RUST_PORT=3030

# Usar SCRIPT_DIR para hacer rutas absolutas
CPP_SERVER_PATH="$SCRIPT_DIR/../Version1_Cpp/build/server"
RUST_PROJECT_DIR="$SCRIPT_DIR/../version2_rust"

# --- Función para lanzar un servidor en una nueva terminal ---
launch_server_in_terminal() {
    local title="$1"
    local command="$2"
    local working_dir="$3"

    echo "Iniciando servidor '$title'..."
    # Verificar si gnome-terminal está disponible
    if command -v gnome-terminal &> /dev/null; then
        gnome-terminal --window --title="$title" --working-directory="$working_dir" -- bash -c "$command; exec bash" &
    elif command -v xterm &> /dev/null; then
        xterm -title "$title" -e "cd \"$working_dir\" && $command; bash" &  # Se agregaron comillas para working_dir
    elif command -v konsole &> /dev/null; then
        konsole --new-tab -p tabtitle="$title" -e "cd \"$working_dir\" && $command; bash" &  # Se agregaron comillas para working_dir
    else
        echo "No se encontró un emulador de terminal compatible (gnome-terminal, xterm, konsole). Por favor, inícielo manualmente."
        echo "Comando manual para $title: cd \"$working_dir\" && $command"
        return 1
    fi
    return 0
}

# --- Lanzamiento del servidor C++ ---
echo -e "\n--- Iniciando servidor C++ ---"

CPP_COMMAND="$CPP_SERVER_PATH $CPP_NUM_WORKERS $CPP_PORT"

CPP_WORKING_DIR="$(dirname "$CPP_SERVER_PATH")"

if launch_server_in_terminal "C++ Server" "$CPP_COMMAND" "$CPP_WORKING_DIR"; then
    echo "Servidor C++ iniciado en una nueva terminal."
else
    echo "Error al iniciar automáticamente el servidor C++. Por favor, ejecútelo manualmente:"
    echo "# Comando manual para el servidor C++:"
    echo "# cd \"$CPP_WORKING_DIR\" && \"$CPP_SERVER_PATH\" $CPP_NUM_WORKERS $CPP_PORT"
fi

# --- Lanzamiento del servidor Rust ---
echo -e "\n--- Iniciando servidor Rust ---"
# El '--' pasa los argumentos al binario
RUST_COMMAND="cargo run -- $RUST_NUM_WORKERS $RUST_PORT"

RUST_WORKING_DIR="$RUST_PROJECT_DIR"

if launch_server_in_terminal "Rust Server" "$RUST_COMMAND" "$RUST_WORKING_DIR"; then
    echo "Servidor Rust iniciado en una nueva terminal."
else
    echo "Error al iniciar automáticamente el servidor Rust. Por favor, ejecútelo manualmente:"
    echo "# Comando manual para el servidor Rust:"
    echo "# cd \"$RUST_WORKING_DIR\" && cargo run -- $RUST_NUM_WORKERS $RUST_PORT"
fi

echo -e "\n----------------------------------------------------"
echo "Los servidores están intentando iniciarse:"
echo "  Servidor C++: http://127.0.0.1:$CPP_PORT (con $CPP_NUM_WORKERS trabajadores)"
echo "  Servidor Rust: http://127.0.0.1:$RUST_PORT (con $RUST_NUM_WORKERS trabajadores)"
echo "----------------------------------------------------"
echo "Puede cerrar las ventanas de terminal para detener los servidores."
echo "Para ejecutarlos manualmente leer el README.md de cada proyecto"
echo "Ya puede ejecutar las pruebas de Python por medio de ./run_test.sh"
echo "----------------------------------------------------"
