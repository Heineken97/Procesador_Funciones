// orchestrator.cpp
#include "orchestrator.hpp"

// REQUERIMIENTO CUMPLIDO: Cada worker con puerto diferente
// Inicializa workes en puertos consecutivos y acceso compartido al registro de tareas
Orchestrator::Orchestrator(int numWorkers_, int basePort_,
		std::unordered_map<std::string, Task>& registry,
		std::mutex& registryMutex_)
	: numWorkers(numWorkers_), nextWorker(0), basePort(basePort_),
	taskRegistry(registry), registryMutex(registryMutex_)
	{

	for (int i = 0; i < numWorkers; ++i) {
		Worker* w = new Worker(i, basePort + i, taskRegistry, registryMutex);
	workers.push_back(w);
	}
}

// Detiene workers y libera espacio
Orchestrator::~Orchestrator() {
	stop();
	for (auto w : workers) delete w;
	workers.clear();
}

// Ejecuta todos los workers
void Orchestrator::start() {
	for (auto& w : workers) w->start();
}

// Detiene todos los workers
void Orchestrator::stop() {
    for (auto& w : workers) w->stop();
}

// REQUERIMIENTO CUMPLIDO: Aplicacion Round Robin
// Distribucion de tareas en round-robin. Protegido contra concurrencia
void Orchestrator::assignTask(const Task& task) {
    std::lock_guard<std::mutex> lock(mtx);
    int idx = nextWorker++ % workers.size();
    workers[idx]->addTask(task);
}

// Retorna referencia directa a workers activos
std::vector<Worker*> Orchestrator::getWorkers() { return workers; }
