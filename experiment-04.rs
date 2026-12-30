use std::io::{self, Write};

fn leer_linea(mensaje: &str) -> String {
    print!("{mensaje}");
    io::stdout().flush().unwrap();

    let mut entrada = String::new();
    io::stdin().read_line(&mut entrada).expect("No se pudo leer la entrada");
    entrada.trim().to_string()
}

fn main() {
    let nombre = leer_linea("¿Cómo te llamas? ");
    println!("¡Hola, {nombre}! Bienvenido a Rust.");

    let a: f64 = leer_linea("Primer número: ").parse().unwrap_or(0.0);
    let b: f64 = leer_linea("Segundo número: ").parse().unwrap_or(0.0);

    println!("Resultado de {a} + {b} = {}", a + b);
}
