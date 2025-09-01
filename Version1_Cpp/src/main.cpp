// main.cpp
#include "httplib.h"		// Servidor HTTP
#include "json.hpp"		// Manejo JSON
#include "orchestrator.hpp"	// Distribucion de tareas para workers
#include "task_validation.hpp"	// Validando estructuras
#include <iostream>
#include <unordered_map>
#include <mutex>

using json = nlohmann::json;

// Registro global de tareas activas, protegido por mutex por concurrencia
std::unordered_map<std::string, Task> taskRegistry;
std::mutex registryMutex;

int main(int argc, char* argv[]) {
	// Validacion de Argumentos: Requiere <num_workers> y <puerto>
	if (argc < 3) {
		std::cerr << "Uso: " << argv[0] << " <num_workers> <puerto>\n";
		return 1;
	}
	int numWorkers = std::stoi(argv[1]);
	int port = std::stoi(argv[2]);

	//Inicializa el orquestador con workers y [Puerto base] + 1
	Orchestrator orchestrator(numWorkers, port + 1, taskRegistry, registryMutex);
	orchestrator.start();

	httplib::Server svr;

	// REQUERIMIENTO CUMPLIDO: API solicitada
	// Endpoint: POST /task/create
	// Crea una nueva tarea
	svr.Post("/task/create", [&](const httplib::Request& req, httplib::Response& res) {
		try {
			auto j = json::parse(req.body);

			// Validacion Estructural
			if (!validateTask(j)) {
				res.status = 400;
				res.set_content("{\"error\": \"Invalid task\"}", "application/json");
				return;
			}

			// Construccion de objetos Task desde JSON
			Task task;
			task.id = j["id"];
			task.title = j["title"];
			task.priority = j["priority"];
			task.created_at = j["created_at"];
			task.data = j["data"];
			task.status = TaskStatus::Pending;

			// Registro seguro de tarea en mapa global
			{
				std::lock_guard<std::mutex> lock(registryMutex);
				taskRegistry[task.id] = task;
			}

			// Asignamos tarea al orquestador
			orchestrator.assignTask(task);

			// Respuesta con la tarea registrada
			json resp = {
				{"id", task.id},
				{"title", task.title},
				{"priority", task.priority},
				{"created_at", task.created_at},
				{"data", task.data},
				{"status", statusToString(task.status)}
			};
			res.set_content(resp.dump(), "application/json");
		} catch (const std::exception& e) {
			// Manejo de errores
			res.status = 500;
			json error_resp = {{"error", "Failed to create task"}, {"details", e.what()}};
			res.set_content(error_resp.dump(), "application/json");
		}
	});

	// Endpoint:  GET /task/{id}
	// Consulta el estado de una tarea especifica por ID
	svr.Get(R"(/task/([\w-]+))", [&](const httplib::Request& req, httplib::Response& res) {
		if (req.matches.size() < 2) {
			res.status = 404;
			res.set_content("{\"error\": \"Task not found\"}", "application/json");
			return;
		}

		std::string id = req.matches[1];
		std::lock_guard<std::mutex> lock(registryMutex);

		// Verfica existencia de la tarea
		 if (taskRegistry.find(id) == taskRegistry.end()) {
			res.status = 404;
			res.set_content("{\"error\": \"Task not found\"}", "application/json");
			return;
		}

		// Serializa tarea encontrada
		const Task& t = taskRegistry[id];
		json j = {
			{"id", t.id},
			{"title", t.title},
			{"priority", t.priority},
			{"created_at", t.created_at},
			{"data", t.data},
			{"status", statusToString(t.status)}
		};
		res.set_content(j.dump(), "application/json");
	});

	// Endpoint: POST /task/{id}/complete
	// Marca una tarea como completada
	svr.Post(R"(/task/([\w-]+)/complete)", [&](const httplib::Request& req, httplib::Response& res) {
		if (req.matches.size() < 2) {
			res.status = 404;
			res.set_content("{\"error\": \"Task not found\"}", "application/json");
			return;
		}

		std::string id = req.matches[1];
		std::lock_guard<std::mutex> lock(registryMutex);

		// Verifica existencia de la tarea
		if (taskRegistry.find(id) == taskRegistry.end()) {
			res.status = 404;
			res.set_content("{\"error\": \"Task not found\"}", "application/json");
			return;
		}

		// Actualiza estado de la tarea
		taskRegistry[id].status = TaskStatus::Completed;
		const Task& t = taskRegistry[id];
		json j = {
			{"id", t.id},
			{"title", t.title},
			{"priority", t.priority},
			{"created_at", t.created_at},
			{"data", t.data},
			{"status", statusToString(t.status)}
		};
		res.set_content(j.dump(), "application/json");
	});

	// Endpoint: GET /stats
	// Retorna estadisticas
	svr.Get("/stats", [&](const httplib::Request&, httplib::Response& res) {
		std::lock_guard<std::mutex> lock(registryMutex);

		int total_tasks = taskRegistry.size();
		int completed_tasks = 0;
		int processing_tasks = 0;

		// Conteo de tareas por estado
		for (auto& [id, task] : taskRegistry) {
			if (task.status == TaskStatus::Completed) completed_tasks++;
			else if (task.status == TaskStatus::Processing) processing_tasks++;
		}

		// Estadisticas del worker
		auto workers = orchestrator.getWorkers();
		json worker_stats = json::array();
		for (auto* worker : workers) {
			worker_stats.push_back({
				{"id", worker->getId()},
				{"processed_tasks", worker->getProcessedCount()},
				{"status", worker->getStatusRunning()}
			});
		}

		// Construccion respuesta JSON
		json j;
		j["total_tasks"] = total_tasks;
		j["completed_tasks"] = completed_tasks;
		j["processing_tasks"] = processing_tasks;
		j["pending_tasks"] = total_tasks - completed_tasks - processing_tasks;
		j["worker_stats"] = worker_stats;
		res.set_content(j.dump(), "application/json");
	});

	// Inicio del servidor HTTP
	std::cout << "Servidor C++ corriendo en puerto " << port << "...\n";
	svr.listen("0.0.0.0", port);

	// Finalizar orquestador y liberar recursos
	orchestrator.stop();
	return 0;
}
