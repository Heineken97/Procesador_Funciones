// task_validation.hpp
#pragma once
#include "task.hpp"

// REQUERIMIENTO CUMPLIDO: VALIDAR INPUTS
inline bool validateTask(const json& j) {

	if (!j.contains("id") || !j["id"].is_string()) return false;

	if (!j.contains("title") || !j["title"].is_string()) return false;

	if (!j.contains("priority") || !j["priority"].is_number_integer()) return false;
	int priority = j["priority"];
	if (priority < 1 || priority > 3) return false;  // 1 = baja, 2 = media, 3 = alta

	if (!j.contains("created_at") || !j["created_at"].is_string()) return false;

	if (!j.contains("status") || !j["status"].is_string()) return false;
	std::string status = j["status"];
	if (status != "pending" && status != "processing" &&
	status != "completed" && status != "failed") {
		return false;
	}

	if (!j.contains("data") || !j["data"].is_object()) return false;
	if (!j["data"].contains("type") || !j["data"]["type"].is_string()) return false;
	if (!j["data"].contains("operation") || !j["data"]["operation"].is_string()) return false;
	if (!j["data"].contains("input") || !j["data"]["input"].is_number_integer()) return false;

	std::string op = j["data"]["operation"];
	if (op != "factorial" && op != "fibonacci" && op != "prime_check") {
		return false;
	}

	return true;
}
