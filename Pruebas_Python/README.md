# Procesador de Funciones - Suite de Pruebas

## Descripción

Este proyecto contiene un conjunto de pruebas automatizadas para evaluar el rendimiento de dos implementaciones de un API de procesamiento de funciones matematicas: una en **C++** y otra en **Rust**. Las pruebas miden tiempos de respuesta, concurrencia y estabilidad de ambos servidores.

## Funcionalidades

La suite de pruebas evalua las siguientes operaciones matematicas:
- **Factorial**: Calculo de factorial de números grandes
- **Fibonacci**: Generacion de secuencias de Fibonacci
- **Prime Check**: Verificacion de números primos

## Estructura del Proyecto

```
Pruebas_Python/
├── README.md              # Este archivo
├── setup_workspace.sh     # Script de configuracion del entorno
├── test_runner.py         # Suite principal de pruebas
├── test_results.csv       # Resultados de las pruebas (generado)
├── results_graphic.csv    # Permite generar graficos con los resultados
└── venv/                  # Entorno virtual de Python
```

## Requisitos

- Python 3.7 o superior
- Bibliotecas de Python:
  - `requests`
  - `concurrent.futures`
  - `csv` (incluida en la biblioteca estándar)
- Servidores objetivo:
  - Servidor C++ ejecutándose en `http://127.0.0.1:8080`
  - Servidor Rust ejecutándose en `http://127.0.0.1:3030`

## Instalación y Configuración

### 1. Clonar o descargar el proyecto
```bash
cd ~/Documents/Procesador_Funciones/Pruebas_Python
```

### 2. Configurar el entorno virtual
```bash
# Ejecutar el script de configuración
chmod +x setup_workspace.sh
./setup_workspace.sh

# O manualmente:
python3 -m venv venv
source venv/bin/activate
pip install requests
```

## Uso

### Ejecución de las Pruebas

1. **Asegurar que los servidores estén ejecutándose**
   - Servidor C++ en puerto 8080
   - Servidor Rust en puerto 3030

2. **Activar el entorno virtual**
   ```bash
   source venv/bin/activate
   ```

3. **Ejecutar las pruebas**
   ```bash
   python test_runner.py
   ```

### Tipos de Pruebas

El script ejecuta automáticamente:

1. **Pruebas Secuenciales** (concurrencia = 1)
2. **Pruebas de Alta Concurrencia** (5, 10, 20 hilos simultáneos)

### Tareas de Prueba Predefinidas

| Task ID | Operación | Input | Prioridad |
|---------|-----------|-------|-----------|
| task-001 | factorial | 20 | 3 |
| task-002 | fibonacci | 90 | 2 |
| task-003 | prime_check | 100019 | 1 |
| task-004 | factorial | 15 | 2 |
| task-005 | fibonacci | 50 | 1 |

## Resultados

### Archivo CSV
Los resultados se guardan automáticamente en `test_results.csv` con las siguientes columnas:
- `task_id`: Identificador único de la tarea
- `operation`: Tipo de operación (factorial, fibonacci, prime_check)
- `input`: Valor de entrada
- `create_time`: Tiempo de respuesta para crear la tarea (segundos)
- `get_time`: Tiempo de respuesta para obtener el resultado (segundos)
- `completed_status`: Estado final de la tarea
- `server`: Servidor evaluado (C++ o Rust)
- `concurrency_level`: Nivel de concurrencia utilizado
- `execution_type`: Tipo de ejecución (secuencial o concurrencia)

### Resumen en Consola
El script muestra un resumen detallado del rendimiento de cada servidor, incluyendo:
- Tiempos de respuesta por operación
- Estado de completado de las tareas
- Comparativa entre servidores

## Características Técnicas

### Tolerancia a Fallos
- **Verificación de disponibilidad**: Espera hasta 60 segundos para que los servidores estén disponibles
- **Timeout de tareas**: Máximo 60 segundos para completar una tarea
- **Manejo de excepciones**: Captura y reporta errores sin interrumpir la suite completa

### Concurrencia
- Utiliza `ThreadPoolExecutor` para pruebas concurrentes
- Genera IDs únicos para evitar conflictos entre tareas paralelas
- Monitoreo continuo del estado de las tareas

### Endpoints Evaluados
- `POST /task/create`: Creación de tareas
- `GET /task/{id}`: Consulta de estado y resultados
- `GET /stats`: Verificación de disponibilidad del servidor

## Personalización

### Modificar URLs de Servidores
```python
URL_CPP = "http://127.0.0.1:8080"
URL_RUST = "http://127.0.0.1:3030"
```

### Ajustar Niveles de Concurrencia
```python
for threads in [5, 10, 20]:  # Modificar estos valores
```

### Añadir Nuevas Tareas
Editar la lista `tasks` en el archivo `test_runner.py`:
```python
tasks.append({
    "id": "task-006",
    "title": "Nueva Operación",
    "priority": 1,
    "created_at": "2024-01-15T13:00:00Z",
    "data": {
        "type": "calculation",
        "operation": "nueva_operacion",
        "input": 100
    },
    "status": "pending"
})
```

## Resolución de Problemas

### Servidor No Disponible
```
[ERROR] No se pudo conectar al servidor C++ tras 60 segundos.
```
**Solución**: Verificar que el servidor esté ejecutándose en el puerto correcto.

### Timeout de Tareas
```
[ERROR] Timeout esperando tarea task-001 completada
```
**Solución**: Aumentar `MAX_WAIT_STATS` o verificar la carga del servidor.

### Error de Dependencias
```
ModuleNotFoundError: No module named 'requests'
```
**Solución**: 
```bash
source venv/bin/activate
pip install requests
```

## Notas de Desarrollo

- **Versión de Python**: Desarrollado y probado con Python 3.8+
- **Compatibilidad**: Compatible con sistemas Linux/Unix
- **Rendimiento**: Optimizado para pruebas de carga y estrés
- **Logging**: Salida detallada para debugging y análisis

---

**Autor:** Joseph Jiménez Zúñiga
**Proyecto:** Procesador de Funciones Pruebas Python
