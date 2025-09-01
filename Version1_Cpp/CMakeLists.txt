cmake_minimum_required(VERSION 3.10)
project(ProcesadorFunciones VERSION 1.0)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED True)

include_directories(include)

add_executable(server
	src/main.cpp
	src/worker.cpp
	src/orchestrator.cpp
	src/operation.cpp
)

# Para pruebas unitarias
enable_testing()
add_executable(tests tests/tests.cpp src/operation.cpp src/worker.cpp src/orchestrator.cpp)
add_test(NAME BasicTests COMMAND tests)
