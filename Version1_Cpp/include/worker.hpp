// worker.hpp
#pragma once
#include <thread>
#include <queue>
#include <mutex>
#include <condition_variable>
#include <atomic>
#include <unordered_map>
#include "task.hpp"

// Worker: Ejecuta las tareas en hilo dedicado
// Cada instancia con su propia cola, comparten acceso registro global
class Worker {
public:
	Worker(int workerId, int workerPort,
		std::unordered_map<std::string, Task>& registry,
		std::mutex& registryMtx);
	~Worker();

	// Ejecuta hilo
	void start();

	// Detiene hilo
	void stop();

	// Encola nueva tarea
	void addTask(const Task& task);

	// Retorna numero de tareas procesadas
	int getProcessedCount() const;

	// Retorna Id unico
	int getId() const;

	// Retornar statuts del worker
	bool getStatusRunning() const;

private:
	int id;					// Identificador logico
	int port;				// Puerto
	std::atomic<bool> running{true};	// Control de ciclo de ejecucion
	std::atomic<int> processedTasks{0};	// Tareas procesadas
	std::queue<Task> taskQueue;		// Cola local de tareas
	std::mutex queueMutex;			// Protege acceso a la cola
	std::condition_variable cv;		// Sincroniza hilo con worker
	std::thread workerThread;		// Hilo dedicado
	std::unordered_map<std::string, Task>& taskRegistry;	//Registro compartido
	std::mutex& registryMutex;		// Mutex compartido

	void run();				// Ciclo de ejecucion worker
	Task processTask(const Task& task);	// Procesa tarea
};
