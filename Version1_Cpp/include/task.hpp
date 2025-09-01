//task.hpp
#pragma once
#include "server_common.hpp"	// Estatus posibles
#include "json.hpp"
#include <string>

using json = nlohmann::json;

// REQUERIMIENTO CUMPLIDO: ESTRUCTURA JSON
struct Task {
	std::string id;
	std::string title;
	int priority;
	std::string created_at;
	json data;
	TaskStatus status = TaskStatus::Pending;
};
