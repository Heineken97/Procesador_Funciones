// worker.rs

//! Worker encargado de procesar tareas asignadas por el orquestador.

use crate::operation::Operation;
use crate::task::{Task, TaskStatus};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Condvar, atomic::{AtomicUsize, AtomicBool, Ordering}};
use std::thread::{self, JoinHandle};
use std::collections::VecDeque;
use serde_json::json;

/// Representa un worker que ejecuta operaciones sobre tareas de forma concurrente.
#[allow(dead_code)]
#[derive(Debug)]
pub struct Worker {
	pub id: usize,
	pub port: u16,
	processed_tasks: Arc<AtomicUsize>,
	running: Arc<AtomicBool>,
	task_queue: Arc<Mutex<VecDeque<Task>>>,
	queue_cv: Arc<Condvar>,
	task_registry: Arc<Mutex<HashMap<String, Task>>>,
	worker_thread: Option<JoinHandle<()>>,
}

impl Worker {
	/// Crea un nuevo worker con ID, puerto dedicado y acceso compartido al registro
	pub fn new(
		worker_id: usize, 
		worker_port: u16,
		registry: Arc<Mutex<HashMap<String, Task>>>
	) -> Self {
		println!("[Worker {}] Inicializando worker con puerto {}", worker_id, worker_port);

		Worker {
			id: worker_id,
			port: worker_port,
			processed_tasks: Arc::new(AtomicUsize::new(0)),
			running: Arc::new(AtomicBool::new(false)),
			task_queue: Arc::new(Mutex::new(VecDeque::new())),
			queue_cv: Arc::new(Condvar::new()),
			task_registry: registry,
			worker_thread: None,
		}
	}

	/// Crea hilo del worker
	pub fn start(&mut self) {
		println!("[Worker {}] Iniciando hilo del worker", self.id);
		self.running.store(true, Ordering::SeqCst);
 
		let id = self.id;
		let running = self.running.clone();
		let task_queue = self.task_queue.clone();
		let queue_cv = self.queue_cv.clone();
		let task_registry = self.task_registry.clone();
		let processed_tasks = self.processed_tasks.clone();
		let handle = thread::spawn(move || {
			Self::run(id, running, task_queue, queue_cv, task_registry, processed_tasks);
		});
		self.worker_thread = Some(handle);
	}


	/// Detiene hilo del worker
	pub fn stop(&mut self) {
		println!("[Worker {}] Deteniendo worker", self.id);
		self.running.store(false, Ordering::SeqCst);
		self.queue_cv.notify_all();

		if let Some(handle) = self.worker_thread.take() {
			if let Err(e) = handle.join() {
				eprintln!("[Worker {}] Error joining hilo: {:?}", self.id, e);
			}
		}
	}

	/// Inserta tarea en la cola protegida y notifica al hilo de ejecución
	pub fn add_task(&self, task: Task) {
		{
			let mut queue = self.task_queue.lock().unwrap();
			queue.push_back(task.clone());
			println!("[Worker {}] Tarea {} insertada en cola", self.id, task.id);
		}
		self.queue_cv.notify_one();
	}

	/// Retorna número de tareas procesadas por este worker
	pub fn get_processed_count(&self) -> usize {
		self.processed_tasks.load(Ordering::SeqCst)
	}

	/// Retorna identificador único del worker
	pub fn get_id(&self) -> usize {
		self.id
	}

	/// Retorna si el worker está ejecutando
	pub fn get_status_running(&self) -> bool {
		self.running.load(Ordering::SeqCst)
	}

	/// Espera tareas y las procesa (función del hilo)
	fn run(
		id: usize,
		running: Arc<AtomicBool>,
		task_queue: Arc<Mutex<VecDeque<Task>>>,
		queue_cv: Arc<Condvar>,
		task_registry: Arc<Mutex<HashMap<String, Task>>>,
		processed_tasks: Arc<AtomicUsize>,
		) {
			println!("[Worker {}] Worker hilo ejecutandose", id);
        
			while running.load(Ordering::SeqCst) {
				let task = {
					let mut queue = task_queue.lock().unwrap();
                
					// Esperar hasta que haya tareas o se detenga el worker
					queue = queue_cv.wait_while(queue, |q| q.is_empty() && running.load(Ordering::SeqCst)).unwrap();

				if !running.load(Ordering::SeqCst) {
					break;
				}
				if let Some(task) = queue.pop_front() {
					task
				} else {
					continue;
				}
			};

			Self::process_task(id, task, &task_registry, &processed_tasks);
		}
        println!("[Worker {}] Worker hilo terminado", id);
	}


	/// Ejecuta operacion solicitada en la tarea: factorial, fibonacci, prime_check
	/// Actualiza estado en el registro global
	fn process_task(
		worker_id: usize,
		task: Task,
		task_registry: &Arc<Mutex<HashMap<String, Task>>>,
 		processed_tasks: &Arc<AtomicUsize>,
	) {
		println!("[Worker {}] Procesando tarea {}", worker_id, task.id);

		// Actualizar estado a "Processing"
		{
		let mut registry = task_registry.lock().unwrap();
		if let Some(registered_task) = registry.get_mut(&task.id) {
			registered_task.status = TaskStatus::Processing;
		}
	}

	// Procesar la tarea
	let result = Self::execute_operation(&task);

	match result {
		Ok(operation_result) => {
			let operation = task.get_operation().unwrap_or_else(|| "unknown".to_string());
			let input = task.get_input().unwrap_or(0);
                
			println!("[Worker {}] {}({}) = {:?}", 
				worker_id, 
				operation,
				input,
				operation_result
			);

			// Actualizar resultado y estado
			{
				let mut registry = task_registry.lock().unwrap();
				if let Some(registered_task) = registry.get_mut(&task.id) {
					registered_task.set_result(operation_result);
					registered_task.status = TaskStatus::Completed;
 				}
			}
		}
		Err(error) => {
			println!("[Worker {}] Error procesando tarea: {}", worker_id, error);

			// Actualizar estado a "Failed"
			{
				let mut registry = task_registry.lock().unwrap();
				if let Some(registered_task) = registry.get_mut(&task.id) {
					registered_task.status = TaskStatus::Failed;
				}
			}
		}
	}

	// Incrementar contador de tareas procesadas
 	let count = processed_tasks.fetch_add(1, Ordering::SeqCst) + 1;
	println!("[Worker {}] Tareas {} completadas. Total procesadas: {}", 
		worker_id, task.id, count);
	}

	/// Ejecuta la operación específica de la tarea
	fn execute_operation(task: &Task) -> Result<serde_json::Value, String>{
		let operation = task.get_operation()
			.ok_or("Operacion faltante o invalida")?;
 
		let input = task.get_input()
			.ok_or("Entrada faltante o invalida")? as u32;

		match operation.as_str() {
			"factorial" => {
				let result = Operation::factorial(input.into());
				Ok(json!(result))
			}
			"fibonacci" => {
				let result = Operation::fibonacci(input.into());
				Ok(json!(result))
			}
			"prime_check" => {
				let result = Operation::prime_check(input.into());
				Ok(json!(result))
			}
			_ => Err(format!("Operacion desconocida: {}", operation))
		}
	}
}

impl Drop for Worker {
	/// Garantiza parada segura del hilo al liberar recursos
	fn drop(&mut self) {
		self.stop();
	}
}
