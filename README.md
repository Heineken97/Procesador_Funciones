# Procesador de Funciones - Proyecto Completo

Este repositorio contiene la implementación completa de un procesador de funciones matemáticas con API REST que acepta y devuelve JSONB, desarrollado en dos versiones: **C++ y Rust**. Además, incluye una suite de pruebas en **Python** para comparar rendimiento y funcionalidad entre ambas implementaciones.

---

##  Descripción General

El sistema permite crear, consultar, completar y obtener estadísticas de tareas matemáticas con operaciones:

- `factorial`: cálculo del factorial de un número.
- `fibonacci`: cálculo del n-ésimo número de Fibonacci.
- `prime_check`: verificación de si un número es primo.

Las tareas se procesan en paralelo mediante un conjunto configurable de **workers**, cada uno corriendo en un puerto diferente. Un **orquestador** distribuye las tareas en modo *round-robin* para balancear la carga.

---

## API REST

### Crear una nueva tarea
- **Método:** `POST`
- **Endpoint:** `/task/create`

### Obtener información de una tarea
- **Método:** `GET`
- **Endpoint:** `/task/{id}`

### Marcar tarea como completada
- **Método:** `POST`
- **Endpoint:** `/task/{id}/complete`

### Obtener estadísticas del worker
- **Método:** `GET`
- **Endpoint:** `/stats`

---

##  Formato JSON de Tarea

```json
{
  "id": "task-001",
  "title": "Procesar archivo",
  "priority": 1,
  "created_at": "2024-01-15T10:30:00Z",
  "data": {
    "type": "calculation",
    "input": 42,
    "operation": "factorial"
  },
  "status": "pending"
}
```

---

##  Arquitectura y Funcionamiento

- **Configuración de hilos/workers:** número configurable de workers en paralelo.
- **Puerto por worker:** cada worker escucha en un puerto distinto.
- **Orquestador round-robin:** distribuye tareas de forma circular.
- **Contador de tareas procesadas:** cada worker mantiene su contador.
- **Validación de inputs:** entradas JSON estrictamente validadas.
- **Procesamiento concurrente seguro:** sincronización con mutexes/locks.

---

##  Tecnologías Implementadas

### Lenguaje: **C++**
- Multihilo con servidor HTTP.
- `cpp-httplib` para REST API.
- `nlohmann/json` para JSON.
- Ubicación: `Version1_Cpp/`

### Lenguaje: **Rust**
- Concurrencia con **Tokio**.
- Servidor HTTP con **Warp**.
- `serde` para JSON.
- Ubicación: `version2_rust/`

### Lenguaje: **Python**
- Suite de pruebas para comparar versiones.
- Genera reportes en CSV.
- Ubicación: `Pruebas_Python/`

---

## Detalles por Proyecto

### 1. Versión C++
- Workers independientes y multihilo.
- Orquestador round-robin.
- Pruebas unitarias en `tests/tests.cpp`.
- Compilación y ejecución con `setup.sh` y `build/server`.

### 2. Versión Rust
- Concurrencia segura con `Arc<Mutex<>>`.
- Pruebas con `cargo test`.
- Ejecución:
  ```bash
  cargo run --release -- <num_workers> <port>
  ```

### 3. Suite de Pruebas en Python
- Evalúa tiempos, concurrencia y estabilidad.
- Pruebas con diferente cantidad de hilos.
- Ejecución desde `Pruebas_Python/`.

---

## Ejecución General

Se incluye un script principal para correr todo el sistema:

```bash
./run.sh
```

Esto iniciara de manera predeterminada los servidores C++ y Rust respectivamente:

```bash
./build/server 4 8080  
cargo run --release -- 4 3030
```
En este modo se inicia con 4 workers en los puertos 8080 y 3030

Estos pueden ser iniciados manualmente como lo indica la documentacion.

Tambien iniciara las pruebas en Python

### Instrucciones:
```bash
chmod +x run.sh
chmod +x script/*.sh
./run.sh
```

---

## Estructura del Repositorio

```
.
├── Pruebas_Python/      # Suite de pruebas en Python
│   ├── README.md
│   ├── setup_workspace.sh
│   ├── test_runner.py	 # Pruebas Python
│   ├── result_graphic.py# Transforma datos de csv en graficos
│   └── venv/
├── Version1_Cpp/        # Implementacion en C++
│   ├── include/
│   ├── src/
│   ├── tests/		 # Pruebas C++
│   ├── CMakeLists.txt
│   └── setup.sh
├── version2_rust/       # Implementacion en Rust
│   ├── src/
│   ├── tests/		 # Pruebas Rust
│   ├── Cargo.toml
│   └── README.md
├── script/              # Scripts auxiliares
│   ├── setup_projects.sh
│   ├── run_servers.sh
│   ├── run_test.sh
└── run.sh               # Script principal
```

---

##  Cómo se resolvió el proyecto

- **Diseño del API y JSON:** esquema común validado. 
- **Implementación C++:** workers multihilo + orquestador. 
- **Implementación Rust:** concurrencia segura con Tokio + Warp. 
- **Pruebas en Python:** métricas de rendimiento y concurrencia. 
- **Automatización:** scripts para facilitar ejecución

---

##  Contacto

- **Autor:** Joseph David Jiménez Zúñiga
- **Email:** josephdjz@hotmail.com
- **Proyecto:** Procesador de Funciones C++ y Rust con pruebas Python

---

¡Gracias por usar el **Procesador de Funciones**! 
Para más detalles, consulte los `README.md` específicos en cada carpeta.
