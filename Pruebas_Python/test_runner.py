import requests
import json
import time
import csv
import concurrent.futures
from typing import List, Dict

# URLs de los servidores
URL_CPP = "http://127.0.0.1:8080"
URL_RUST = "http://127.0.0.1:3030"
RESULTS_FILE = "test_results.csv"

# Tareas de prueba
tasks = [
    {"id": "task-001", "title": "Factorial 20", "priority": 3, "created_at": "2024-01-15T10:30:00Z",
     "data": {"type": "calculation", "operation": "factorial", "input": 20}, "status": "pending"},
    {"id": "task-002", "title": "Fibonacci 90", "priority": 2, "created_at": "2024-01-15T11:00:00Z",
     "data": {"type": "calculation", "operation": "fibonacci", "input": 90}, "status": "pending"},
    {"id": "task-003", "title": "Prime 100019", "priority": 1, "created_at": "2024-01-15T11:30:00Z",
     "data": {"type": "calculation", "operation": "prime_check", "input": 100019}, "status": "pending"},
    {"id": "task-004", "title": "Factorial 15", "priority": 2, "created_at": "2024-01-15T12:00:00Z",
     "data": {"type": "calculation", "operation": "factorial", "input": 15}, "status": "pending"},
    {"id": "task-005", "title": "Fibonacci 50", "priority": 1, "created_at": "2024-01-15T12:30:00Z",
     "data": {"type": "calculation", "operation": "fibonacci", "input": 50}, "status": "pending"}
]

MAX_WAIT_STATS = 60  # Tiempo máximo de espera para finalización de tareas (segundos)

def wait_for_task_completion(url: str, task_id: str, max_wait: int = MAX_WAIT_STATS) -> bool:
    """Espera a que una tarea específica cambie a estado 'completed' consultando /task/{id}."""
    total_wait = 0
    while total_wait < max_wait:
        try:
            r = requests.get(f"{url}/task/{task_id}", timeout=15)
            if r.status_code == 200:
                status = r.json().get("status", "")
                if status == "completed":
                    return True
            else:
                print(f"[WARN] GET /task/{task_id} retorna estados {r.status_code}")
        except Exception as e:
            print(f"[WARN] Exception mientras polling tarea {task_id}: {e}")
        time.sleep(0.5)
        total_wait += 0.5
    return False

def test_single_task(url: str, task: dict, task_idx: int) -> dict:
    """Ejecuta una tarea individual y mide los tiempos de respuesta."""
    try:
        test_task = task.copy()
        test_task["id"] = f"{task['id']}-{task_idx}-{int(time.time()*1000)}"
        print(f"[PRUEBA] Enviando solicitud CREATE para la tarea {test_task['id']} ({test_task['data']['operation']})")
        start = time.time()
        r = requests.post(f"{url}/task/create", json=test_task, timeout=30)
        elapsed_create = time.time() - start
        if r.status_code != 200:
            print(f"[ERROR] Falló CREATE ({r.status_code}): {r.text}")
            return None
        task_id = r.json()["id"]

        print(f"[PRUEBA] Monitoreando estado de la tarea {task_id}...")
        completed = wait_for_task_completion(url, task_id)
        if not completed:
            print(f"[ERROR] Timeout esperando tarea {task_id} completada")
            return None

        start = time.time()
        r = requests.get(f"{url}/task/{task_id}", timeout=30)
        elapsed_get = time.time() - start
        if r.status_code != 200:
            print(f"[ERROR] Falló GET ({r.status_code}): {r.text}")
            return None

        fetched_task = r.json()
        print(f"[PRUEBA] Tarea {task_id} finalizada con estado: {fetched_task['status']}")
        return {
            "task_id": task_id,
            "operation": test_task["data"]["operation"],
            "input": test_task["data"]["input"],
            "create_time": elapsed_create,
            "get_time": elapsed_get,
            "completed_status": fetched_task["status"]
        }

    except Exception as e:
        print(f"[EXCEPCIÓN] Error al procesar la tarea {task_idx}: {e}")
    return None

def run_tests(url: str, label: str, num_concurrent: int = 1) -> List[dict]:
    """Ejecuta pruebas concurrentes y devuelve los resultados con metadatos adicionales."""
    results = []
    tipo = "secuencial" if num_concurrent == 1 else "concurrencia"
    print(f"\n=== INICIANDO PRUEBAS EN SERVIDOR {label} ({url}) con concurrencia={num_concurrent} ===")

    with concurrent.futures.ThreadPoolExecutor(max_workers=num_concurrent) as executor:
        future_to_task = {}
        for i in range(num_concurrent):
            task = tasks[i % len(tasks)]
            future = executor.submit(test_single_task, url, task, i)
            future_to_task[future] = (i, task)

        for future in concurrent.futures.as_completed(future_to_task):
            idx, task = future_to_task[future]
            try:
                result = future.result()
                if result:
                    result["server"] = label
                    result["concurrency_level"] = num_concurrent
                    result["execution_type"] = tipo
                    results.append(result)
                    print(f"[RESULTADO] Tarea {result['task_id']} finalizada correctamente")
                else:
                    print(f"[RESULTADO] Tarea {task['id']} fallo")
            except Exception as e:
                print(f"[EXCEPCIÓN] Error en tarea concurrente {idx}: {e}")

    return results

def test_server_availability(url: str, label: str, max_wait: int = 60) -> bool:
    """
    Verifica si el servidor está disponible, reintentando durante un maximo de `max_wait` segundos.
    Esto permite tolerancia ante servidores que tardan en iniciar (como Rust en despliegue completo).
    """
    print(f"[INFO] Verificando disponibilidad del servidor {label} en {url}...")

    start_time = time.time()
    while time.time() - start_time < max_wait:
        try:
            r = requests.get(f"{url}/stats", timeout=10)
            if r.status_code == 200:
                print(f"[OK] Servidor {label} disponible en {url}")
                return True
            else:
                print(f"[ADVERTENCIA] Servidor {label} respondio con codigo {r.status_code}")
        except Exception as e:
            print(f"[ESPERA] Servidor {label} aún no disponible: {e}")
        time.sleep(1)  # Esperar 1 segundo antes del siguiente intento

    print(f"[ERROR] No se pudo conectar al servidor {label} tras {max_wait} segundos.")
    return False

def save_results_csv(results: List[dict]):
    """Guarda los resultados en un archivo CSV."""
    if not results:
        print("[ADVERTENCIA] No hay resultados para guardar")
        return
    keys = list(results[0].keys())
    with open(RESULTS_FILE, "w", newline="") as f:
        writer = csv.DictWriter(f, keys)
        writer.writeheader()
        for r in results:
            writer.writerow(r)
    print(f"[INFO] Resultados guardados en {RESULTS_FILE}")

def print_summary(results: List[dict]):
    """Imprime un resumen de rendimiento."""
    print("\n" + "="*50)
    print("RESUMEN DE RENDIMIENTO")
    print("="*50)

    servers = {}
    for r in results:
        servers.setdefault(r["server"], []).append(r)

    for server, res in servers.items():
        print(f"\n[RESUMEN] Servidor {server}:")
        for r in res:
            print(f"  Tarea {r['task_id']} ({r['operation']}, input={r['input']}): "
                  f"CREATE={r['create_time']:.4f}s, GET={r['get_time']:.4f}s, ESTADO={r['completed_status']}")

if __name__ == "__main__":
    print("[INICIO] Suite de pruebas para el API Procesador de Funciones")

    all_results = []
    cpp_ok = test_server_availability(URL_CPP, "C++")
    rust_ok = test_server_availability(URL_RUST, "Rust")

    if not cpp_ok and not rust_ok:
        print("[ERROR] Ningun servidor disponible. Inicie los servidores C++ y Rust antes de continuar.")
        exit(1)

    # Pruebas secuenciales
    if cpp_ok:
        all_results.extend(run_tests(URL_CPP, "C++", num_concurrent=1))
    if rust_ok:
        all_results.extend(run_tests(URL_RUST, "Rust", num_concurrent=1))

    # Pruebas con alta concurrencia
    for threads in [5, 10, 20]:
        if cpp_ok:
            all_results.extend(run_tests(URL_CPP, "C++", num_concurrent=threads))
        if rust_ok:
            all_results.extend(run_tests(URL_RUST, "Rust", num_concurrent=threads))

    save_results_csv(all_results)
    print_summary(all_results)
    print(f"[FIN] Total de tareas evaluadas: {len(all_results)}")
