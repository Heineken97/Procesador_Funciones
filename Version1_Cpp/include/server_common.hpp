// server_common.hpp
#pragma once
#include <string>
#include <chrono>

// Estados de las tareas
enum class TaskStatus {
	Pending,		// Espera de procesamiento
	Processing,		// Ejecucion por worker
	Completed,		// Finaliza exitosamente
	Failed			// Error durante la ejecucion
};

// Conversion de enum a string
inline std::string statusToString(TaskStatus status) {
	switch(status) {
		case TaskStatus::Pending: return "pending";
		case TaskStatus::Processing: return "processing";
		case TaskStatus::Completed: return "completed";
		case TaskStatus::Failed: return "failed";
	}
	return "unknown";
}
