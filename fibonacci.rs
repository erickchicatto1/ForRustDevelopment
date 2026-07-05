pub fn fibonacci_reccursive(n: i32) -> u64 {
 if n < 0 {
  panic!("{} Wow, esto es un número negativo!", n);
 }
 match n {
  0 => panic!("Lo sentimos, cero no es un valor válido"),
  1 | 2 => 1,
  3 => 2,
  _ => fibonacci_reccursive(n - 1) + fibonacci_reccursive(n - 2)
 }
}
