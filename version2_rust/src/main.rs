// main.rs

//! Punto de entrada principal del sistema de procesamiento de tareas.
//! Permite configurar el número de workers y el puerto desde línea de comandos.
//! Expone un API REST con Warp para crear, consultar y completar tareas, y obtener estadísticas.

use warp::Filter;
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::env;

use validation::validate_task_json;
use orchestrator::Orchestrator;
use task::{Task, TaskStatus};

mod validation;
mod worker;
mod orchestrator;
mod task;
mod operation;
mod storage;

#[tokio::main]
async fn main() {
	// Leer argumentos: <num_workers> <port>
	let args: Vec<String> = env::args().collect();
	if args.len() != 3 {
		eprintln!("[ERROR] Uso: {} <num_workers> <port>", args[0]);
		std::process::exit(1);
	}

	let num_workers: usize = args[1].parse().expect("[ERROR] num_workers debe ser un número");
	let port: u16 = args[2].parse().expect("[ERROR] port debe ser un número");

	println!("[Server] Iniciando Procesador de funciones  Rust");
	println!("[Server] Número de workers: {}", num_workers);
	println!("[Server] Puerto: {}", port);

	// Registro global de tareas activas, protegido por mutex por concurrencia
	let task_registry: Arc<Mutex<HashMap<String, Task>>> = Arc::new(Mutex::new(HashMap::new()));

	// Inicializa el orquestador con workers y [Puerto base] + 1 (como en C++)
	let mut orchestrator = Orchestrator::new(num_workers, port + 1, task_registry.clone());
	orchestrator.start();
	println!("[Main] Orchestrador inicializado con {} workers", num_workers);

	// Clonado para uso en rutas
	let orchestrator = Arc::new(Mutex::new(orchestrator));


	// REQUERIMIENTO CUMPLIDO: API SOLICITADA
	// POST /task/create → Crear tarea
	let create_task = warp::path!("task" / "create")
		.and(warp::post())
		.and(warp::body::json())
		.and(with_registry(task_registry.clone()))
		.and(with_orchestrator(orchestrator.clone()))
		.map(|task_json: serde_json::Value, registry: Arc<Mutex<HashMap<String, Task>>>, orchestrator: Arc<Mutex<Orchestrator>>| {
			println!("[API] Recibida solicitud de creacion de tarea");

			match handle_create_task(task_json, registry, orchestrator) {
				Ok(response) => response,
			Err(error_response) => error_response,
			}
		});

	// GET /task/{id} → Consultar tarea
	let get_task = warp::path!("task" / String)
		.and(warp::get())
		.and(with_registry(task_registry.clone()))
		.map(|id: String, registry: Arc<Mutex<HashMap<String, Task>>>| {
			println!("[API] Consultando tarea con ID {}", id);


			let tasks = registry.lock().unwrap();

			match tasks.get(&id) {
				Some(task) => {
					let task_json = task.to_json();
					warp::reply::with_status(
						warp::reply::json(&task_json),
						warp::http::StatusCode::OK,
					)
				}
			None => {
				println!("[API] Tarea {} no encontrada", id);
				warp::reply::with_status(
					warp::reply::json(&json!({"error": "Tarea no encontrada"})),
					warp::http::StatusCode::NOT_FOUND,
				)
			}
		}
	});

	// POST /task/{id}/complete → Completar tarea
	let complete_task = warp::path!("task" / String / "complete")
		.and(warp::post())
		.and(with_registry(task_registry.clone()))
		.map(|id: String, registry: Arc<Mutex<HashMap<String, Task>>>| {
			println!("[API] Marcando tarea {} como completada", id);

			let mut tasks = registry.lock().unwrap();
			match tasks.get_mut(&id) {
				Some(task) => {
					task.status = TaskStatus::Completed;
					let task_json = task.to_json();
					warp::reply::with_status(
						warp::reply::json(&task_json),
						warp::http::StatusCode::OK,
					)
				}
			None => {
				println!("[API] No se pudo completar: tarea {} no existe", id);
				warp::reply::with_status(
					warp::reply::json(&json!({"error": "Tarea no encontrada"})),
					warp::http::StatusCode::NOT_FOUND,
				)
			}
		}
	});

	// GET /stats → Estadísticas
	let get_stats = warp::path!("stats")
		.and(warp::get())
		.and(with_registry(task_registry.clone()))
		.and(with_orchestrator(orchestrator.clone()))
		.map(|registry: Arc<Mutex<HashMap<String, Task>>>, orchestrator: Arc<Mutex<Orchestrator>>| {
			println!("[API] Consultando estadísticas de tareas");

			let tasks = registry.lock().unwrap();
			let total_tasks = tasks.len();
            
			let mut completed_tasks = 0;
			let mut processing_tasks = 0;
			let mut failed_tasks = 0;
            
			// Conteo de tareas por estado
			for task in tasks.values() {
				match task.status {
					TaskStatus::Completed => completed_tasks += 1,
					TaskStatus::Processing => processing_tasks += 1,
					TaskStatus::Failed => failed_tasks += 1,
					_ => {}
				}
			}
            
			let pending_tasks = total_tasks - completed_tasks - processing_tasks - failed_tasks;
            
			// Estadísticas del worker
			let orchestrator_guard = orchestrator.lock().unwrap();
			let worker_stats: Vec<_> = orchestrator_guard.get_worker_stats()
				.into_iter()
				.map(|worker_info| json!({
					"id": worker_info.id,
					"processed_tasks": worker_info.processed_tasks,
					"status": worker_info.current_status
				}))
				.collect();
            
			// Construccion respuesta JSON
			let stats_json = json!({
				"total_tasks": total_tasks,
				"completed_tasks": completed_tasks,
				"processing_tasks": processing_tasks,
				"pending_tasks": pending_tasks,
				"failed_tasks": failed_tasks,
				"worker_stats": worker_stats
			});
            
			warp::reply::with_status(
				warp::reply::json(&stats_json),
				warp::http::StatusCode::OK,
			)
	});

	let routes = create_task
		.or(get_task)
		.or(complete_task)
		.or(get_stats)
		.with(warp::cors().allow_any_origin());

	println!("[Server] API lista en http://127.0.0.1:{}", port);
	warp::serve(routes).run(([127, 0, 0, 1], port)).await;
    
	// Finalizar orquestrador y liberar recursos
	println!("[Server] Cerrando servidor y limpiando recursos");
	orchestrator.lock().unwrap().stop();
}

/// Maneja la creación de tareas
fn handle_create_task(
	task_json: serde_json::Value,
	registry: Arc<Mutex<HashMap<String, Task>>>,
	orchestrator: Arc<Mutex<Orchestrator>>,
) -> Result<warp::reply::WithStatus<warp::reply::Json>, warp::reply::WithStatus<warp::reply::Json>> {
	// Validación Estructural
	if let Err(e) = validate_task_json(&task_json) {
		println!("[API] Error en validacion: {}", e);
		return Err(warp::reply::with_status(
			warp::reply::json(&json!({"error": e})),
			warp::http::StatusCode::BAD_REQUEST,
		));
	}

	// Construcción de objetos Task desde JSON
	let task = match Task::from_json(&task_json) {
		Ok(mut task) => {
			task.status = TaskStatus::Pending;
			task
		},
		Err(e) => {
			return Err(warp::reply::with_status(
				warp::reply::json(&json!({"error": format!("Formato de tarea invalido: {}", e)})),
				warp::http::StatusCode::BAD_REQUEST,
			));
		}
	};

	println!("[API] Tarea {} creada con estado '{}'", task.id, task.status.to_string());


	// Registro seguro de tarea en mapa global
	{
		let mut tasks = registry.lock().unwrap();
		tasks.insert(task.id.clone(), task.clone());
	}

	// Asignamos tarea al orquestrador
	orchestrator.lock().unwrap().assign_task(task.clone());

	// Respuesta con la tarea registrada
	let response_json = task.to_json();

	Ok(warp::reply::with_status(
		warp::reply::json(&response_json),
		warp::http::StatusCode::OK,
	))
}

/// Inyectar la referencia compartida del registro de tareas en los filtros de Warp.
fn with_registry(registry: Arc<Mutex<HashMap<String, Task>>>) -> impl Filter<Extract = (Arc<Mutex<HashMap<String, Task>>>,), Error = std::convert::Infallible> + Clone {
	warp::any().map(move || registry.clone())
}

/// Inyectar la referencia compartida del orquestrador en los filtros de Warp.
fn with_orchestrator(orchestrator: Arc<Mutex<Orchestrator>>) -> impl Filter<Extract = (Arc<Mutex<Orchestrator>>,), Error = std::convert::Infallible> + Clone {
	warp::any().map(move || orchestrator.clone())
}
