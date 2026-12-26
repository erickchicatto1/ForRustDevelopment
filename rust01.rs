use std::io;

fn main() {
    println!("¡Hola desde Rust!");

    // Inmutable por defecto
    let lenguaje = "Rust";
    // Mutable con `mut`
    let mut puntos = 0;

    println!("Ingresa un número entero:");
    let mut entrada = String::new();
    io::stdin()
        .read_line(&mut entrada)
        .expect("No se pudo leer la entrada");

    let numero: i32 = match entrada.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Eso no es un número válido, usaré 5.");
            5
        }
    };

    puntos = sumar_doble(numero);
    let mensaje = evaluar_resultado(puntos);

    println!("Lenguaje: {lenguaje} | Puntos: {puntos} -> {mensaje}");

    print!("Conteo: ");
    for i in 1..=5 {
        print!("{i} ");
    }
    println!();
}

fn sumar_doble(valor: i32) -> i32 {
    valor * 2 // Sin punto y coma: valor de retorno implícito
}

fn evaluar_resultado(puntos: i32) -> &'static str {
    if puntos >= 20 {
        "Buen arranque"
    } else {
        "Sigue practicando"
    }
}
