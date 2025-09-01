// validation.rs

use serde_json::Value;

/// REQUERIMIENTO CUMPLIDO: VALIDAR INPUTS
/// Valida tarea estructura JSON
pub fn validate_task_json(json: &Value) -> Result<(), String> {
	// Validando campo ID
	if !json.get("id").map_or(false, |v| v.is_string()) {
		return Err("Campo Id faltante o invalido".to_string());
	}

	// Validando campo titulo
	if !json.get("title").map_or(false, |v| v.is_string()) {
		return Err("Campo de titulo faltante o invalido".to_string());
	}

	// Validando campo de prioridad
	if let Some(priority_val) = json.get("priority") {
		if let Some(priority) = priority_val.as_u64() {
			if priority < 1 || priority > 3 {
				return Err("Prioridad debe ser entre 1 y 3 (1=baja, 2=media, 3=alta)".to_string());
			}
		} else {
			return Err("La prioridad debe ser integer valido".to_string());
		}
	} else {
		return Err("Campo de prioridad faltante".to_string());
	}

	// Validando campo created_at
	if !json.get("created_at").map_or(false, |v| v.is_string()) {
		return Err("Campo created_at faltante o invalido".to_string());
	}

	// Validando campo de estado
	if let Some(status_val) = json.get("status") {
		if let Some(status) = status_val.as_str() {
			if !["pending", "processing", "completed", "failed"].contains(&status) {
				return Err("El estado debe ser alguno de: pending, processing, completed, failed".to_string());
			}
		} else {
			return Err("El estado debe ser un string".to_string());
		}
	} else {
		return Err("Falta el campo de estado".to_string());
	}

	// Validate campo data
	if let Some(data) = json.get("data") {
		if !data.is_object() {
			return Err("Campo de data debe ser un objeto".to_string());
	}

	// Validando campo data.type
	if !data.get("type").map_or(false, |v| v.is_string()) {
		return Err("Campo data.type faltante o invalido".to_string());
	}

	// Validando campo data.operation 
	if let Some(operation_val) = data.get("operation") {
		if let Some(operation) = operation_val.as_str() {
			if !["factorial", "fibonacci", "prime_check"].contains(&operation) {
				return Err("Operacion debe ser alguno de: factorial, fibonacci, prime_check".to_string());
			}
		} else {
			return Err("Operacion debe de ser un string".to_string());
		}
	} else {
		return Err("Campo data.operation faltante".to_string());
	}

	// Validando campo data.input
	if !data.get("input").map_or(false, |v| v.is_i64() || v.is_u64()) {
		return Err("Campo data.input faltante o invalido".to_string());
	}

	} else {
	return Err("Campo data faltante".to_string());
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	#[test]
	fn test_valid_task() {
		let valid_task = json!({
			"id": "task-123",
			"title": "Test Task",
			"priority": 2,
			"created_at": "2023-01-01T00:00:00Z",
			"status": "pending",
			"data": {
				"type": "calculation",
				"operation": "factorial",
				"input": 5
			}
		});
		assert!(validate_task_json(&valid_task).is_ok());
	}

	#[test]
	fn test_invalid_priority() {
		let invalid_task = json!({
			"id": "task-123",
			"title": "Test Task",
			"priority": 5, // Invalido debe ser entre 1-3
			"created_at": "2023-01-01T00:00:00Z",
			"status": "pending",
			"data": {
				"type": "calculation",
				"operation": "factorial",
				"input": 5
			}
		});
		assert!(validate_task_json(&invalid_task).is_err());
	}

	#[test]
	fn test_invalid_operation() {
		let invalid_task = json!({
			"id": "task-123",
			"title": "Test Task",
			"priority": 2,
			"created_at": "2023-01-01T00:00:00Z",
			"status": "pending",
			"data": {
				"type": "calculation",
				"operation": "invalid_op", // Operacion invalida
				"input": 5
			}
		});

		assert!(validate_task_json(&invalid_task).is_err());
	}

	#[test]
	fn test_missing_fields() {
		let incomplete_task = json!({
		"id": "task-123",
		"title": "Test Task"
		// Campos faltantes
		});
		assert!(validate_task_json(&incomplete_task).is_err());
	}
}
