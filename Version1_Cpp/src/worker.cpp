// worker.cpp
#include "worker.hpp"
#include "operation.hpp"
#include <iostream>

// Inicializa el worker con el ID, puerto dedicado y su acceso compartido
Worker::Worker(int workerId, int workerPort,
		std::unordered_map<std::string, Task>& registry,
		std::mutex& registryMtx)
	: id(workerId), port(workerPort), taskRegistry(registry),
	registryMutex(registryMtx) {}

	// Garantiza parada segura del hilo al liberar recursos
	Worker::~Worker() {
    		stop();
	}

// Crea hilo del worker
void Worker::start() {
	std::cout << "[Worker " << id << "] Starting worker thread\n";
	workerThread = std::thread(&Worker::run, this);
}

// Detiene hilo
void Worker::stop() {
	std::cout << "[Worker " << id << "] Stopping worker\n";
	running = false;
	cv.notify_all();
	if (workerThread.joinable()) {
	workerThread.join();
	}
}

// Inserta tarea en la cola protegida y notifica al hilo de ejecucion
void Worker::addTask(const Task& task) {
	{
		std::unique_lock<std::mutex> lock(queueMutex);
		taskQueue.push(task);
		std::cout << "[Worker " << id << "] Task " << task.id << " added to queue\n";
	}
	cv.notify_one();
}

// Retorna numero de tareas procesadas por este worker
int Worker::getProcessedCount() const {
	return processedTasks.load();
}

// Retorna identificador unico del worker
int Worker::getId() const {
	return id;
}

// Retorna si el worker esta ejecutando
bool Worker::getStatusRunning() const{
	return running;
}
// Espera tareas y las procesa
void Worker::run() {
	std::cout << "[Worker " << id << "] Worker thread running\n";
	while (running) {
		Task task;
		{
			std::unique_lock<std::mutex> lock(queueMutex);
			cv.wait(lock, [&]{ return !taskQueue.empty() || !running; });
			if (!running) break;
			task = taskQueue.front();
		taskQueue.pop();
		}
		processTask(task);
	}
	std::cout << "[Worker " << id << "] Worker thread finished\n";
}

// Ejecuta operacion solicitada en la tarea: factorial, fibonacci, prime_check
// Actualiza estado en el registro global
Task Worker::processTask(const Task& task) {
	std::cout << "[Worker " << id << "] Processing task " << task.id << "\n";
	{
		std::lock_guard<std::mutex> lock(registryMutex);
		taskRegistry[task.id].status = TaskStatus::Processing;
	}

	try {
		long long intResult = 0;
		bool boolResult = false;

		if (task.data["operation"] == "factorial") {
			intResult = Operation::factorial(task.data["input"]);
			std::cout << "[Worker " << id << "] factorial(" << task.data["input"] << ") = " << intResult << "\n";
			std::lock_guard<std::mutex> lock(registryMutex);
			taskRegistry[task.id].data["result"] = intResult;
		} else if (task.data["operation"] == "fibonacci") {
			intResult = Operation::fibonacci(task.data["input"]);
			std::cout << "[Worker " << id << "] fibonacci(" << task.data["input"] << ") = " << intResult << "\n";
			std::lock_guard<std::mutex> lock(registryMutex);
			taskRegistry[task.id].data["result"] = intResult;
		} else if (task.data["operation"] == "prime_check") {
			boolResult = Operation::primeCheck(task.data["input"]);
			std::cout << "[Worker " << id << "] prime_check(" << task.data["input"] << ") = " << (boolResult ? "true" : "false") << "\n";
			std::lock_guard<std::mutex> lock(registryMutex);
			taskRegistry[task.id].data["result"] = boolResult;
		}

		{
		std::lock_guard<std::mutex> lock(registryMutex);
		taskRegistry[task.id].status = TaskStatus::Completed;
		}
	} catch (const std::exception& e) {
		std::cout << "[Worker " << id << "] Error processing task: " << e.what() << "\n";
		std::lock_guard<std::mutex> lock(registryMutex);
		taskRegistry[task.id].status = TaskStatus::Failed;
	}

	// REQUERIMIENTO CUMPLIDO: Contador de tareas procesadas por cada worker
	processedTasks++;
	std::cout << "[Worker " << id << "] Task " << task.id << " completed. Total processed: " << processedTasks.load() << "\n";
	return taskRegistry[task.id];
}
