// orchestrator.hpp
#pragma once
#include <vector>
#include <unordered_map>
#include <mutex>
#include "worker.hpp"
#include "task.hpp"

// Orquestador de tareas: distribuye trabajo entre los multiples workers
// Usa round-robin para la asignacion y mantiene el acceso compartido al registro
class Orchestrator {
public:
	Orchestrator(int numWorkers, int basePort,
		std::unordered_map<std::string, Task>& registry,
		std::mutex& registryMutex);
	~Orchestrator();

	// Ejecuta workers
	void start();

	// Detiene workers
	void stop();

	// Asigna una tarea al siguiente worker disponible
	void assignTask(const Task& task);

	// Retorna punteros workers activos
	std::vector<Worker*> getWorkers();

	private:
		int numWorkers;	// Total de workers
		int nextWorker;	// Indice para round-robin
		int basePort;	// Puerto base para la asignacion individual

	std::vector<Worker*> workers;				// Pool de workers

	std::unordered_map<std::string, Task>& taskRegistry;	// Registro compartido
	std::mutex& registryMutex;				// Mutex compartido

	std::mutex mtx;						// Protege acceso a nextWorker
};
