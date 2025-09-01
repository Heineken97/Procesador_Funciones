// tests/tests.rs

use procesador_funciones::worker::Worker;
use procesador_funciones::orchestrator::Orchestrator;
use procesador_funciones::task::Task;
use procesador_funciones::operation::Operation;
use procesador_funciones::validation::validate_task_json;
use serde_json::json;
use std::{sync::{Arc, Mutex}, thread, time::Duration};
use std::collections::HashMap;

// Pruebas internas de la aplicacion

#[tokio::test]
async fn test_worker_creation() {
	println!("[TEST] Creando worker 0");
	let registry = Arc::new(Mutex::new(HashMap::new()));
	let worker = Worker::new(0, 5000, registry);
	assert_eq!(worker.get_id(), 0);
	assert_eq!(worker.get_processed_count(), 0);
	println!("[TEST] Worker creado correctamente con ID {} y contador {}", worker.get_id(), worker.get_processed_count());
}

#[tokio::test]
async fn test_task_processing_factorial() {
	println!("[TEST] Procesando tarea factorial");

	let registry = Arc::new(Mutex::new(HashMap::new()));
	let mut worker = Worker::new(1, 5001, registry.clone());
	worker.start();

	let task = Task::new(
		"task-factorial".to_string(),
		"Factorial Test".to_string(),
		1,
		"factorial".to_string(),
		5,
	);

	// Insertando tarea en registro compartido
	{
		let mut reg = registry.lock().unwrap();
		reg.insert(task.id.clone(), task.clone());
	}

	worker.add_task(task.clone());

	thread::sleep(Duration::from_millis(500));

	let registry_guard = registry.lock().unwrap();
	let processed_task = registry_guard.get("task-factorial").expect("Task not found");

	assert_eq!(processed_task.status.to_string(), "completed");
	assert_eq!(processed_task.get_result(), Some(&json!(120)));
	assert_eq!(worker.get_processed_count(), 1);

	println!("[TEST] Factorial completado con resultado {:?}", processed_task.get_result());

	worker.stop();
}

#[tokio::test]
async fn test_task_processing_fibonacci() {
	println!("[TEST] Procesando tarea fibonacci");

	let registry = Arc::new(Mutex::new(HashMap::new()));
	let mut worker = Worker::new(2, 5002, registry.clone());
	worker.start();

	let task = Task::new(
		"task-fib".to_string(),
		"Fibonacci Test".to_string(),
		1,
		"fibonacci".to_string(),
		10,
	);

	{
		let mut reg = registry.lock().unwrap();
		reg.insert(task.id.clone(), task.clone());
	}

	worker.add_task(task.clone());

	thread::sleep(Duration::from_millis(500));

	let registry_guard = registry.lock().unwrap();
	let processed_task = registry_guard.get("task-fib").expect("Task not found");

	assert_eq!(processed_task.status.to_string(), "completed");
	assert_eq!(processed_task.get_result(), Some(&json!(55)));

	println!("[TEST] Fibonacci completado con resultado {:?}", processed_task.get_result());

	worker.stop();
}

#[tokio::test]
async fn test_task_processing_prime_check() {
	println!("[TEST] Procesando tarea prime_check");

	let registry = Arc::new(Mutex::new(HashMap::new()));
	let mut worker = Worker::new(3, 5003, registry.clone());
	worker.start();

	let task = Task::new(
		"task-prime".to_string(),
		"Prime Test".to_string(),
		1,
		"prime_check".to_string(),
		7,
	);

	{
		let mut reg = registry.lock().unwrap();
		reg.insert(task.id.clone(), task.clone());
	}

	worker.add_task(task.clone());

	thread::sleep(Duration::from_millis(500));

	let registry_guard = registry.lock().unwrap();
	let processed_task = registry_guard.get("task-prime").expect("Task not found");

	assert_eq!(processed_task.status.to_string(), "completed");
	assert_eq!(processed_task.get_result(), Some(&json!(true)));

	println!("[TEST] Prime check completado con resultado {:?}", processed_task.get_result());

	worker.stop();
}

#[tokio::test]
async fn test_orchestrator_task_assignment() {
	println!("[TEST] Asignando tareas con Orchestrator");
	let registry = Arc::new(Mutex::new(HashMap::new()));
	let mut orchestrator = Orchestrator::new(2, 5000, registry.clone());
	orchestrator.start();

	let task1 = Task::new("task1".to_string(), "Test 1".to_string(), 1, "factorial".to_string(), 3);
	let task2 = Task::new("task2".to_string(), "Test 2".to_string(), 1, "fibonacci".to_string(), 4);

	orchestrator.assign_task(task1);
	orchestrator.assign_task(task2);

	thread::sleep(Duration::from_millis(500));

	let stats = orchestrator.get_worker_stats();
	assert_eq!(stats.len(), 2);
	println!("[TEST] Estadísticas de workers: {:?}", stats);

	orchestrator.stop();
}

#[tokio::test]
async fn test_validate_task_json_success() {
	println!("[TEST] Validando JSON de tarea correcto");
	let task_json = json!({
		"id": "task-001",
		"title": "Valid Task",
		"priority": 1,
		"created_at": "2025-08-30T10:00:00Z",
		"data": {
			"type": "calculation",
			"input": 10,
			"operation": "factorial"
		},
		"status": "pending"
	});

	let result = validate_task_json(&task_json);
	assert!(result.is_ok());
	println!("[TEST] JSON validado correctamente");
}

#[tokio::test]
async fn test_validate_task_json_failure() {
	println!("[TEST] Validando JSON de tarea incorrecto");
	let task_json = json!({
		"id": "task-002",
		"title": "",
		"priority": 5,
		"created_at": "invalid-date",
		"data": {
			"type": "unknown",
			"input": "abc",
			"operation": "unknown_op"
		},
		"status": "unknown"
	});

	let result = validate_task_json(&task_json);
 	assert!(result.is_err());
	println!("[TEST] JSON incorrecto detectado con error: {:?}", result.err());
}

#[tokio::test]
async fn test_operation_functions() {
	println!("[TEST] Probando funciones matemáticas de Operation");
	assert_eq!(Operation::factorial(5), 120);
	assert_eq!(Operation::fibonacci(10), 55);
	assert!(Operation::prime_check(7));
	assert!(!Operation::prime_check(10));
	println!("[TEST] Funciones Operation probadas correctamente");
}
