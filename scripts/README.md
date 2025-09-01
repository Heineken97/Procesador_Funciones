# Scripts de Ejecución Manual

Este directorio contiene los scripts necesarios para configurar, levantar los servidores (Rust y C++) y ejecutar las pruebas de comparación.

## Orden de Ejecución

1. **Configuración de proyectos (setup):**
   ```bash
   ./setup_projects.sh
   ```
   Este script prepara los entornos de Rust y C++: instala dependencias, compila los proyectos y asegura que todo esté listo para la ejecución.

2. **Levantamiento de servidores:**
   ```bash
   ./run_servers.sh
   ```
   Este script inicia los servidores en **Rust** y **C++**, cada uno en un puerto distinto. Ambos deben estar en ejecución para correr las pruebas de comparación.

3. **Ejecución de pruebas:**
   ```bash
   ./run_test.sh
   ```
   Este script ejecuta las pruebas de rendimiento y correctitud, comparando Rust vs C++.
   Genera métricas en formato CSV y gráficas en la carpeta `results/`.

## Notas

- Asegúrese de otorgar permisos de ejecución a los scripts antes de correrlos:
  ```bash
  chmod +x setup_projects.sh run_servers.sh run_test.sh
  ```

- Ejecute los scripts en el orden indicado. Saltarse pasos puede provocar errores o resultados incompletos.

- Los resultados generados pueden ser analizados con Python (ver `test_runner.py` en la carpeta `Pruebas_Python/`).

---
 **Resumen:**
1. `setup_projects.sh` → prepara los proyectos.
2. `run_servers.sh` → levanta los servidores.
3. `run_test.sh` → ejecuta las pruebas y genera métricas.
