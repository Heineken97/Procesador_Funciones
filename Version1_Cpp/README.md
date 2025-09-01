# Procesador de Funciones en C++

## Descripción

**ProcesadorFunciones** es un sistema multihilo en C++ que permite ejecutar tareas de cálculo de manera concurrente mediante un conjunto de **workers**. Cada worker procesa tareas en su propio hilo y puerto, y un **orquestador** distribuye las tareas en **round-robin** para balance de carga. La aplicación incluye un servidor HTTP con endpoints para crear tareas, consultar su estado y obtener estadísticas.

El proyecto soporta operaciones de tipo **calculation**:

* `factorial`: Calcula factorial de un número.
* `fibonacci`: Calcula el n-ésimo número de Fibonacci.
* `prime_check`: Verifica si un número es primo.

---

## Requerimientos Funcionales

1. Crear tareas mediante `POST /task/create`
2. Consultar tareas mediante `GET /task/{id}`
3. Completar tareas mediante `POST /task/{id}/complete`
4. Consultar estadísticas mediante `GET /stats`
5. Validar la estructura del JSON de entrada
6. Configurar número de hilos/workers y puertos distintos
7. Contador de tareas procesadas por cada worker
8. Distribución de tareas **round-robin**
9. Procesamiento seguro con **mutex** y sincronización de hilos

Ejemplo de JSON de tarea:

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

## Instalación y compilación

### Requisitos del sistema

* CMake ≥ 3.10
* GCC/Clang con soporte C++17
* `wget` o `curl` para descargar dependencias

### Setup rápido

```bash
chmod +x setup.sh
./setup.sh
```

Esto:

* Instala dependencias del sistema
* Descarga `cpp-httplib` y `nlohmann/json`
* Compila el proyecto y pruebas unitarias

---

## Ejecución

```bash
./build/server <num_workers> <puerto>
```

Ejemplo:

```bash
./build/server 3 8080
```

* Esto inicia 3 workers, cada uno en un puerto consecutivo empezando desde `8081` (puerto base + 1).

---

## Endpoints HTTP

| Método | Endpoint            | Descripción                              |
| ------ | ------------------- | ---------------------------------------- |
| POST   | /task/create        | Crear nueva tarea                        |
| GET    | /task/{id}          | Obtener estado de tarea por ID           |
| POST   | /task/{id}/complete | Marcar tarea como completada             |
| GET    | /stats              | Obtener estadísticas de workers y tareas |

---

## Pruebas Unitarias

* Las pruebas básicas están en `tests/tests.cpp`.
* Ejecutar:

```bash
./build/tests
```

* Valida operaciones `factorial`, `fibonacci`, `prime_check` y distribución **round-robin** de tareas.

---

## Estructura del Proyecto

```
ProcesadorFunciones/
├── include/
│   ├── httplib.h           # Librería HTTP
│   ├── json.hpp            # JSON nlohmann
│   ├── operation.hpp       # Operaciones matemáticas
│   ├── orchestrator.hpp    # Orquestador de workers
│   ├── server_common.hpp   # Estados de tareas
│   ├── task.hpp            # Estructura Task
│   ├── task_validation.hpp # Validación de JSON
│   └── worker.hpp          # Worker multihilo
├── src/
│   ├── main.cpp            # Servidor principal
│   ├── operation.cpp       # Implementación operaciones
│   ├── orchestrator.cpp    # Implementación Orquestador
│   └── worker.cpp          # Implementación Worker
├── tests/
│   └── tests.cpp           # Pruebas unitarias
├── CMakeLists.txt
└── setup.sh
```


**Autor:** Joseph Jiménez Zúñiga
**Proyecto:** Procesador de Funciones C++
