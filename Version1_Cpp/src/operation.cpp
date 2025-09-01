//operation.cpp
#include "operation.hpp"

// Factorial iterativo.
// Complejidad: O(n)
long long Operation::factorial(int n) {
	if (n < 0) return 0; // Factorial no definido para negativos
	long long result = 1;
	for (int i = 2; i <= n; ++i) {
		result *= i;
	}
	return result;
}

// Fibonacci iterativo con acumuladores.
// Complejidad: O(n)
long long Operation::fibonacci(int n) {
	if (n < 0) return 0; // No definido para negativos
	if (n == 0) return 0;
	if (n == 1) return 1;

	long long prev = 0, curr = 1;
	for (int i = 2; i <= n; ++i) {
		long long next = prev + curr;
		prev = curr;
		curr = next;
	}
	return curr;
}

// Verificación de número primo.
// Complejidad: O(root(n))
bool Operation::primeCheck(int n) {
	if (n <= 1) return false;
	if (n == 2 || n == 3) return true;
	if (n % 2 == 0 || n % 3 == 0) return false;
   	for (int i = 5; i * i <= n; i += 6) {
        	if (n % i == 0 || n % (i + 2) == 0) return false;
	}
	return true;
}
