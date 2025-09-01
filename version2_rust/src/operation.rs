// operation.rs
//! Operaciones Calculation  que pueden ser ejecutadas por los workers

pub struct Operation;

impl Operation {
	/// Calcula el factorial de un número
	/// Complejidad: O(n)
	pub fn factorial(n: u64) -> u128 {
		if n == 0 || n == 1 {
			1
		} else {
			(2..=n as u128).product()
		}
	}

	/// Calcula el n-ésimo número de Fibonacci
	/// COmplejidad: O(n)
	pub fn fibonacci(n: u64) -> u128 {
		match n {
			0 => 0,
			1 => 1,
			_ => {
				let mut a: u128 = 0;
				let mut b: u128 = 1;
				for _ in 2..=n {
				let temp = a + b;
				a = b;
				b = temp;
				}
			b
			}
		}
	}

	/// Verifica si un número es primo
	/// Complejidad: O(root(n))
	pub fn prime_check(n: u64) -> bool {
		if n < 2 {
			return false;
		}
		if n == 2 {
			return true;
		}
		if n % 2 == 0 {
			return false;
		}
        
		let sqrt_n = (n as f64).sqrt() as u64;
		for i in (3..=sqrt_n).step_by(2) {
			if n % i == 0 {
				return false;
			}
		}
		true
	}
}
