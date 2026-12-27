// Definición de una estructura (similar a un objeto o registro)
struct Proyecto {
    nombre: String,
    version: f32,
}

// Implementación de métodos para la estructura
impl Proyecto {
    fn mostrar_info(&self) {
        println!("Iniciando {} v{}", self.nombre, self.version);
    }
}

// Función con parámetros y valor de retorno
fn calcular_suma(a: i32, b: i32) -> i32 {
    a + b // En Rust, la última expresión sin punto y coma es el retorno
}

fn main() {
    // 1. Uso de structs y métodos
    let mi_app = Proyecto {
        nombre: String::from("Mi Programa en Rust"),
        version: 1.0,
    };
    mi_app.mostrar_info();

    // 2. Variables mutables e inmutables
    let x = 10;
    let mut y = 5;
    y += 15;

    // 3. Llamada a función e impresión
    let resultado = calcular_suma(x, y);
    println!("La suma de {} + {} es: {}", x, y, resultado);

    // 4. Iteración sobre un vector (lista dinámica)
    let numeros = vec![1, 2, 3, 4, 5];
    for n in &numeros {
        if n % 2 == 0 {
            println!("Número par encontrado: {}", n);
        }
    }
}
