# Procesador de Funciones en Rust

## Descripción

**ProcesadorFunciones-Rust** es un sistema concurrente de procesamiento de tareas matemáticas, implementado en **Rust**. Utiliza un conjunto de **workers** que procesan tareas en paralelo mediante **Tokio**, y un **orquestador** que distribuye las tareas siguiendo un esquema **round-robin** para balancear la carga.

El sistema expone un **API REST** con **Warp**, permitiendo crear, consultar, completar tareas y obtener estadísticas de ejecución.

Soporta operaciones de tipo `calculation`:

* `factorial`: Calcula el factorial de un número.
* `fibonacci`: Calcula el n-ésimo número de Fibonacci.
* `prime_check`: Verifica si un número es primo (retorna 1 si es primo, 0 si no).

---

## Requerimientos Funcionales

1. Crear tareas mediante `POST /task/create`
2. Consultar tareas mediante `GET /task/{id}`
3. Completar tareas mediante `POST /task/{id}/complete`
4. Consultar estadísticas mediante `GET /stats`
5. Validar la estructura y valores del JSON de entrada
6. Configurar número de **workers** y puerto del servidor
7. Contador de tareas procesadas por cada worker
8. Distribución de tareas **round-robin**
9. Procesamiento concurrente seguro usando `Mutex` y `Arc`

Ejemplo de JSON de tarea:

```json
{
  "id": "task-001",
  "title": "Calcular factorial",
  "priority": 2,
  "created_at": "2025-08-30T12:00:00Z",
  "data": {
    "type": "calculation",
    "input": 10,
    "operation": "factorial"
  },
  "status": "pending"
}
```

---

## Requisitos de Sistema

* Rust >= 1.70
* Cargo
* Tokio
* Warp
* Serde y Serde JSON
* Chrono

---

## Instalación

Clonar el repositorio y compilar:

```bash
git clone <repositorio>
cd procesador_funciones_rust
cargo build --release
```

---

## Ejecución

```bash
cargo run --release -- <num_workers> <port>
```

* `<num_workers>`: número de workers en paralelo
* `<port>`: puerto del servidor HTTP

Ejemplo:

```bash
cargo run --release -- 4 8080
```

Salida esperada:

```
[Server] Iniciando Function Processor Rust
[Server] Número de workers: 4
[Server] Puerto: 8080
[Main] Orchestrador inicializado con 4 workers
[Worker 0] Iniciado
[Worker 1] Iniciado
[Worker 2] Iniciado
[Worker 3] Iniciado
[Server] API lista en http://127.0.0.1:8080
```

---

## Endpoints API

| Método | Endpoint            | Descripción                                                                                 |
| ------ | ------------------- | ------------------------------------------------------------------------------------------- |
| POST   | /task/create        | Crear nueva tarea. Valida JSON y asigna `pending`.                                          |
| GET    | /task/{id}          | Consultar estado y resultado de una tarea.                                                  |
| POST   | /task/{id}/complete | Marcar tarea como `completed`. Actualiza resultado.                                         |
| GET    | /stats              | Devuelve estadísticas de tareas por estado: `pending`, `processing`, `completed`, `failed`. |

### Ejemplo: Crear tarea

```bash
curl -X POST http://127.0.0.1:8080/task/create \
-H "Content-Type: application/json" \
-d '{
    "id": "task-002",
    "title": "Calcular fibonacci",
    "priority": 1,
    "created_at": "2025-08-30T12:05:00Z",
    "data": {
        "type": "calculation",
        "input": 15,
        "operation": "fibonacci"
    },
    "status": "pending"
}'
```

---

## Concurrencia y Round-Robin

* Cada **worker** ejecuta sus tareas en paralelo con Tokio.
* El **Orquestador** distribuye las tareas de forma **round-robin** para balancear la carga.
* Cada worker mantiene un contador de tareas procesadas.
* Acceso seguro a los datos compartidos mediante `Arc<Mutex<>>`.

---

## Pruebas Unitarias

Ejecutar tests:

```bash
cargo test
```

Valida:

* Creación de tasks
* Ejecución de operaciones `factorial`, `fibonacci`, `prime_check`
* Distribución round-robin y contadores de workers
* Validación de JSON de entrada

---

## Estructura del Proyecto

```
procesador_funciones_rust/
├── src/
│   ├── main.rs          # Servidor y configuración principal
│   ├── orchestrator.rs  # Orquestador de workers
│   ├── worker.rs        # Worker con contador y procesamiento
│   ├── task.rs          # Estructura Task y TaskData
│   ├── operation.rs     # Operaciones matemáticas
│   ├── lib.rs           # Permite referenciar modulos
│   ├── storage.rs       # Referencia registro compartido
│   └── validation.rs    # Validación de JSON de tareas
├── Cargo.toml
└── README.md
```

---

**Autor:** Joseph David Jiménez Zúñiga
**Proyecto:** Procesador de Funciones-Rust 
