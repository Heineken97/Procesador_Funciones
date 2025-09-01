// orechestrator.rs

//! Módulo que administra multiples workers y coordina la asignacion de tareas.
use crate::task::Task;
use crate::worker::Worker;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Informacion resumida de un worker para monitoreo.
#[derive(Debug, Clone, Serialize)]
pub struct WorkerInfo {
	pub id: usize,
	pub processed_tasks: usize,
	pub current_status: String,
}

/// Orquestador de workers, maneja la distribucion de tareas y sus estados.
pub struct Orchestrator {
	workers: Vec<Worker>,
	next_worker: Arc<Mutex<usize>>,
	num_workers: usize,
	base_port: u16,
	task_registry: Arc<Mutex<HashMap<String, Task>>>,
}

#[allow(dead_code)]
impl Orchestrator {
	/// Inicializa el orquestador con un numero definido de workers.
	/// Cada worker con puerto diferente (basePort + i)
	pub fn new(
		num_workers: usize,
		base_port: u16,
		registry: Arc<Mutex<HashMap<String, Task>>>,
		) -> Self {
			println!("[Orchestrator] Iniciando con {} workers", num_workers);

			let mut workers = Vec::new();
			// REQUERIMIENTO CUMPLIDO: Cada worker con puerto diferente

			for i in 0..num_workers {
				let worker = Worker::new(i, base_port + i as u16, registry.clone());
				workers.push(worker);
			}

		Self {
			 workers,
			next_worker: Arc::new(Mutex::new(0)),
			num_workers,
			base_port,
			task_registry: registry,
		}
	}

	/// Ejecuta todos los workers
	pub fn start(&mut self) {
		 println!("[Orchestrator] Iniciando todos los workers");
		for worker in &mut self.workers {
			worker.start();
		}
	}

	/// Detiene todos los workers
	pub fn stop(&mut self) {
		println!("[Orchestrator] Deteniendo todos los workers");
		for worker in &mut self.workers {
			worker.stop();
		}
	}

	/// REQUERIMIENTO CUMPLIDO: Aplicacion Round Robin
	/// Distribucion de tareas en round-robin. Protegido contra concurrencia
	pub fn assign_task(&self, task: Task) {
		let idx = {
			let mut next = self.next_worker.lock().unwrap();
			let current_idx = *next;
			*next = (*next + 1) % self.workers.len();
			current_idx
		};

		println!("[Orchestrator] Enviando tarea {} al worker {}", task.id, idx);

		// Agregar la tarea al registro compartido antes de asignarla
		{
			let mut registry = self.task_registry.lock().unwrap();
			registry.insert(task.id.clone(), task.clone());
		}

		// Asignar tarea al worker seleccionado
		self.workers[idx].add_task(task);
	}

	/// Retorna estadísticas de todos los workers activos.
	pub fn get_worker_stats(&self) -> Vec<WorkerInfo> {
		println!("[Orchestrator] Recolectando estadísticas de workers");
        	self.workers
			.iter()
			.map(|worker| WorkerInfo {
				id: worker.get_id(),
				processed_tasks: worker.get_processed_count(),
				current_status: if worker.get_status_running() {
					"running".to_string()
				} else {
					"stopped".to_string()
				},
			})
			.collect()
	}

	/// Retorna el número de workers configurados
	pub fn get_worker_count(&self) -> usize {
		self.num_workers
	}

	/// Retorna puerto base usado para los workers
	pub fn get_base_port(&self) -> u16 {
		self.base_port
	}

	/// Retorna referencia a los workers
	pub fn get_workers(&self) -> &Vec<Worker> {
		&self.workers
	}

	/// Retorna una referencia al registro de tareas compartido
	pub fn get_task_registry(&self) -> Arc<Mutex<HashMap<String, Task>>> {
		self.task_registry.clone()
	}

	/// Obtiene el estado de una tarea específica del registro
	pub fn get_task_status(&self, task_id: &str) -> Option<Task> {
		let registry = self.task_registry.lock().unwrap();
		registry.get(task_id).cloned()
	}

	/// Retorna estadísticas generales del orquestador
	pub fn get_orchestrator_stats(&self) -> OrchestratorStats {
		let registry = self.task_registry.lock().unwrap();
		let total_tasks = registry.len();

		let mut completed = 0;
		let mut processing = 0;
		let mut failed = 0;

		for task in registry.values() {
			match task.status {
				crate::task::TaskStatus::Completed => completed += 1,
				crate::task::TaskStatus::Processing => processing += 1,
				crate::task::TaskStatus::Failed => failed += 1,
			_ => {}
			}
		}

		let total_processed: usize = self.workers
			.iter()
			.map(|w| w.get_processed_count())
			.sum();

		OrchestratorStats {
			total_workers: self.num_workers,
			active_workers: self.workers.iter().filter(|w| w.get_status_running()).count(),
			total_tasks,
			completed_tasks: completed,
			processing_tasks: processing,
			failed_tasks: failed,
			total_processed_by_workers: total_processed,
		}
	}
}

// REQUERIMIENTO CUMPLIDO: Implementar el orquestador de los workers con Round-robin
// REQUERIMIENTO CUMPLIDO: Se debe configurar el número de hilos de procesamiento en paralelo

impl Drop for Orchestrator {
	/// Detiene workers y libera recursos al destruir el orquestador
	fn drop(&mut self) {
		println!("[Orchestrator] Limpiando recursos");
		self.stop();
	}
}

/// Estadísticas del orquestador
#[derive(Debug, Clone, Serialize)]
pub struct OrchestratorStats {
	pub total_workers: usize,
	pub active_workers: usize,
	pub total_tasks: usize,
	pub completed_tasks: usize,
	pub processing_tasks: usize,
	pub failed_tasks: usize,
	pub total_processed_by_workers: usize,
}
