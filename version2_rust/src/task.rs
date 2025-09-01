// task.rs

//! Definicion de la estructura `Task` y sus validaciones.

use serde::{Serialize, Deserialize};
use serde_json::{Value, Map};
use chrono::Utc;

// Estados de las tareas
#[derive(Debug, Clone, PartialEq)]
pub enum TaskStatus {
	Pending,    // Espera de procesamiento
	Processing, // Ejecucion por worker
	Completed,  // Finaliza exitosamente
	Failed,     // Error durante la ejecucion
}

// Conversion de enum a string
impl std::fmt::Display for TaskStatus {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			TaskStatus::Pending => write!(f, "pending"),
			TaskStatus::Processing => write!(f, "processing"),
			TaskStatus::Completed => write!(f, "completed"),
			TaskStatus::Failed => write!(f, "failed"),
		}
	}
}

impl TaskStatus {
	/// Conversion string a TaskStatus
	pub fn from_string(s: &str) -> Option<TaskStatus> {
		match s {
			"pending" => Some(TaskStatus::Pending),
			"processing" => Some(TaskStatus::Processing),
			"completed" => Some(TaskStatus::Completed),
			"failed" => Some(TaskStatus::Failed),
		_ => None,
		}
	}
}

impl Default for TaskStatus {
	fn default() -> Self {
		TaskStatus::Pending
	}
}

impl Serialize for TaskStatus {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer,
	{
		serializer.serialize_str(&self.to_string())
	}
}
impl<'de> Deserialize<'de> for TaskStatus {
	fn deserialize<D>(deserializer: D) -> Result<TaskStatus, D::Error>
	where
		D: serde::Deserializer<'de>,
		{
			let s = String::deserialize(deserializer)?;
			TaskStatus::from_string(&s).ok_or_else(|| {
			serde::de::Error::custom(format!("Estado de tarea invalido: {}", s))
		})
	}
}

/// Representa una tarea procesable por el sistema.
/// REQUERIMIENTO CUMPLIDO: ESTRUCTURA JSON

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
	pub id: String,
	pub title: String,
	pub priority: u32,
	pub created_at: String,
	pub data: Map<String, Value>,
	pub status: TaskStatus,
}

impl Default for Task {
	fn default() -> Self {
		Self {
			id: String::new(),
			title: String::new(),
			priority: 1,
			created_at: String::new(),
			data: Map::new(),
			status: TaskStatus::Pending,
		}
	}
}
#[allow(dead_code)]
impl Task {
	/// Crea una nueva tarea con parametros definidos.
	 pub fn new(id: String, title: String, priority: u32, operation: String, input: i64) -> Self {
		println!("[Task] Creando tarea {} con operacion {}", id, operation);

		let mut data = Map::new();
		data.insert("type".to_string(), Value::String("calculation".to_string()));
		data.insert("operation".to_string(), Value::String(operation));
		data.insert("input".to_string(), Value::Number(serde_json::Number::from(input)));
        
		Self {
			id,
			title,
			priority,
			created_at: Utc::now().to_rfc3339(),
			data,
			status: TaskStatus::Pending,
		}
	}

	/// Verifica si una tarea cumple con las reglas mínimas de validez.
	/// REQUERIMIENTO CUMPLIDO: VALIDAR INPUTS
	pub fn is_valid(&self) -> bool {
		let valid = self.validate_basic_fields() && self.validate_data_fields();
        
		 if !valid {
			println!("[Task] La tarea {} no es valida", self.id);
		}
	valid
	}

	fn validate_basic_fields(&self) -> bool {
		!self.id.is_empty()
		&& !self.title.is_empty()
		&& (1..=3).contains(&self.priority)  // 1 = baja, 2 = media, 3 = alta
		&& !self.created_at.is_empty()
	}

	fn validate_data_fields(&self) -> bool {
		// Validando estructura del json
		if let Some(data_type) = self.data.get("type") {
			if !data_type.is_string() {
				return false;
			}
		} else {
			return false;
		}


		if let Some(operation) = self.data.get("operation") {
			if let Some(op_str) = operation.as_str() {
				if !["factorial", "fibonacci", "prime_check"].contains(&op_str) {
					return false;
				}
			} else {
				return false;
			}
		} else {
			return false;
		}

		if let Some(input) = self.data.get("input") {
			if !input.is_i64() && !input.is_u64() {
				return false;
			}
		} else {
			return false;
		}

		true
	}

	/// Get operacion de la tarea
	pub fn get_operation(&self) -> Option<String> {
		self.data.get("operation")?.as_str().map(|s| s.to_string())
	}

	/// Get input de la tarea
	pub fn get_input(&self) -> Option<i64> {
		self.data.get("input")?.as_i64()
	}

	/// Set resultado en la tarea
	pub fn set_result(&mut self, result: Value) {
		self.data.insert("result".to_string(), result);
	}

	/// Get resultado de la tarea
	pub fn get_result(&self) -> Option<&Value> {
		self.data.get("result")
	}

	/// Crear tarea desde JSON
	pub fn from_json(json: &Value) -> Result<Task, String> {
		let id = json.get("id")
			.and_then(|v| v.as_str())
			.ok_or("Id faltante o invalido ")?
			.to_string();

		let title = json.get("title")
			.and_then(|v| v.as_str())
			.ok_or("Titulo faltante o invalido ")?
			.to_string();

		let priority = json.get("priority")
			.and_then(|v| v.as_u64())
			.ok_or("Prioridad faltante o invalida ")? as u32;

		let created_at = json.get("created_at")
			.and_then(|v| v.as_str())
			.ok_or("Created_at faltante o invalido ")?
			.to_string();

		let status_str = json.get("status")
			.and_then(|v| v.as_str())
			.ok_or("Estado faltante o invalido ")?;

		let status = TaskStatus::from_string(status_str)
			.ok_or_else(|| format!("Estado Invalido: {} ", status_str))?;

		let data = json.get("data")
			.and_then(|v| v.as_object())
			.ok_or("Datos del objeto faltantes o invalidos ")?
			.clone();

		Ok(Task {
			id,
			title,
			priority,
			created_at,
			data,
			status,
		})
	}

	pub fn to_json(&self) -> Value {
		serde_json::json!({
			"id": self.id,
			"title": self.title,
			"priority": self.priority,
			"created_at": self.created_at,
			"data": self.data,
			"status": self.status.to_string()
		})
	}
}
