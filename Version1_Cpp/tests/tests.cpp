//test.cpp
#include "../include/worker.hpp"
#include "../include/orchestrator.hpp"
#include "../include/task.hpp"
#include "../include/server_common.hpp"
#include <iostream>
#include <unordered_map>
#include <mutex>
#include <cassert>
#include <thread>
#include <chrono>
#include <stdexcept>
#include <vector>

using namespace std;

static void registerTask(unordered_map<string, Task>& registry, mutex& mtx, const Task& t) {
	lock_guard<mutex> lock(mtx);
	registry[t.id] = t;
}

static TaskStatus getStatus(unordered_map<string, Task>& registry, mutex& mtx, const string& id) {
	lock_guard<mutex> lock(mtx);
	return registry.at(id).status;
}

static nlohmann::json getResult(unordered_map<string, Task>& registry, mutex& mtx, const string& id) {
	lock_guard<mutex> lock(mtx);
	return registry.at(id).data["result"];
}

// Espera hasta Completed o Failed (timeout por defecto 2s)
static void waitForCompletion(unordered_map<string, Task>& registry, mutex& mtx,
	const string& taskId, int timeoutMs = 2000) {
	auto start = chrono::steady_clock::now();
	while (true) {
			{
			lock_guard<mutex> lock(mtx);
			auto it = registry.find(taskId);
			if (it != registry.end()) {
				if (it->second.status == TaskStatus::Completed ||
				it->second.status == TaskStatus::Failed) {
				return;
				}
			}
		}
		this_thread::sleep_for(chrono::milliseconds(10));
		if (chrono::steady_clock::now() - start > chrono::milliseconds(timeoutMs)) {
			throw runtime_error("Timeout esperando la tarea " + taskId);
		}
	}
}

static void testFactorial() {
	unordered_map<string, Task> registry;
	mutex mtx;
	Worker w(0, 8081, registry, mtx);

	Task t;
	t.id = "task-001";
	t.title = "Factorial Test";
	t.priority = 1;
	t.created_at = "2025-08-27T10:00:00Z";
	t.data = {{"type","calculation"}, {"operation","factorial"}, {"input",5}};
	t.status = TaskStatus::Pending;

	registerTask(registry, mtx, t);
	w.start();
	w.addTask(t);

	waitForCompletion(registry, mtx, t.id);
	w.stop();

	assert(getStatus(registry, mtx, t.id) == TaskStatus::Completed);
	assert(getResult(registry, mtx, t.id).get<int>() == 120);
	cout << "[OK] Factorial test passed\n";
}

static void testFibonacci() {
	unordered_map<string, Task> registry;
	mutex mtx;
	Worker w(1, 8082, registry, mtx);

	Task t;
	t.id = "task-002";
	t.title = "Fibonacci Test";
	t.priority = 1;
	t.created_at = "2025-08-27T10:05:00Z";
	t.data = {{"type","calculation"}, {"operation","fibonacci"}, {"input",6}};
	t.status = TaskStatus::Pending;

	registerTask(registry, mtx, t);
	w.start();
	w.addTask(t);

	waitForCompletion(registry, mtx, t.id);
	w.stop();

	assert(getStatus(registry, mtx, t.id) == TaskStatus::Completed);
	assert(getResult(registry, mtx, t.id).get<int>() == 8);
	cout << "[OK] Fibonacci test passed\n";
}

static void testPrimeCheck() {
	unordered_map<string, Task> registry;
	mutex mtx;
	Worker w(2, 8083, registry, mtx);

	Task t;
	t.id = "task-003";
	t.title = "Prime Check Test";
	t.priority = 1;
	t.created_at = "2025-08-27T10:10:00Z";
	t.data = {{"type","calculation"}, {"operation","prime_check"}, {"input",13}};
	t.status = TaskStatus::Pending;

	registerTask(registry, mtx, t);
	w.start();
	w.addTask(t);

	waitForCompletion(registry, mtx, t.id);
	w.stop();

	assert(getStatus(registry, mtx, t.id) == TaskStatus::Completed);
	assert(getResult(registry, mtx, t.id).get<bool>() == true);
	cout << "[OK] Prime Check test passed\n";
}

static void testOrchestratorRoundRobin() {
	unordered_map<string, Task> registry;
	mutex mtx;
	Orchestrator orch(3, 9000, registry, mtx);
	orch.start();

	vector<string> ids;
	for (int i = 0; i < 6; i++) {
		Task t;
		t.id = "task-" + to_string(i + 1);
		t.title = "Task " + to_string(i + 1);
		t.priority = 1;
		t.created_at = "2025-08-27T10:20:00Z";
		t.data = {{"type","calculation"}, {"operation","factorial"}, {"input", i + 1}};
		t.status = TaskStatus::Pending;

		registerTask(registry, mtx, t);
		orch.assignTask(t);
		ids.push_back(t.id);
	}

	for (auto& id : ids) {
		waitForCompletion(registry, mtx, id);
	}
	orch.stop();

	for (auto& id : ids) {
		assert(getStatus(registry, mtx, id) == TaskStatus::Completed);
	}

	// Cada worker debería haber procesado 2 tareas (6 tareas / 3 workers)
	auto workers = orch.getWorkers();
	for (auto w : workers) {
		assert(w->getProcessedCount() == 2);
	}
	cout << "[OK] Orchestrator Round-Robin test passed\n";
}

int main() {
	try {
		testFactorial();
		testFibonacci();
		testPrimeCheck();
		testOrchestratorRoundRobin();
		cout << "All C++ tests passed successfully!\n";
	} catch (const exception& e) {
		cerr << "[FAIL] " << e.what() << endl;
		return 1;
	}
	return 0;
}
