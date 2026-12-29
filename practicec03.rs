#[derive(Debug, PartialEq)]
enum Estado {
    Pendiente,
    Completada,
}

#[derive(Debug)]
struct Tarea {
    id: usize,
    titulo: String,
    estado: Estado,
}

struct GestorTareas {
    tareas: Vec<Tarea>,
    siguiente_id: usize,
}

impl GestorTareas {
    fn nuevo() -> Self {
        Self {
            tareas: Vec::new(),
            siguiente_id: 1,
        }
    }

    fn agregar(&mut self, titulo: &str) -> usize {
        let id = self.siguiente_id;
        self.siguiente_id += 1;

        self.tareas.push(Tarea {
            id,
            titulo: titulo.trim().to_string(),
            estado: Estado::Pendiente,
        });

        id
    }

    fn completar(&mut self, id: usize) -> Result<(), String> {
        match self.tareas.iter_mut().find(|t| t.id == id) {
            Some(tarea) => {
                tarea.estado = Estado::Completada;
                Ok(())
            }
            None => Err(format!("No existe una tarea con id {}", id)),
        }
    }

    fn pendientes(&self) -> Vec<&Tarea> {
        self.tareas
            .iter()
            .filter(|t| t.estado == Estado::Pendiente)
            .collect()
    }
}

fn main() {
    let mut gestor = GestorTareas::nuevo();

    let id1 = gestor.agregar("Repasar ownership y borrowing");
    let id2 = gestor.agregar("Escribir pruebas unitarias con cargo test");
    gestor.agregar("Leer documentación de Cargo");

    if let Err(err) = gestor.completar(id1) {
        println!("Error: {}", err);
    }

    println!("Todas las tareas:");
    for tarea in &gestor.tareas {
        let marca = match tarea.estado {
            Estado::Completada => "x",
            Estado::Pendiente => " ",
        };
        println!("[{}] #{}: {}", marca, tarea.id, tarea.titulo);
    }

    println!("\nPendientes ({}):", gestor.pendientes().len());
    for tarea in gestor.pendientes() {
        println!("- {} (id {})", tarea.titulo, id2.min(tarea.id).max(tarea.id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agregar_y_completar_tarea() {
        let mut gestor = GestorTareas::nuevo();
        let id = gestor.agregar("  Practicar match  ");

        assert_eq!(gestor.pendientes().len(), 1);
        assert!(gestor.completar(id).is_ok());
        assert_eq!(gestor.pendientes().len(), 0);
        assert_eq!(gestor.tareas[0].titulo, "Practicar match");
        assert_eq!(gestor.tareas[0].estado, Estado::Completada);
    }

    #[test]
    fn completar_id_inexistente_devuelve_error() {
        let mut gestor = GestorTareas::nuevo();
        let resultado = gestor.completar(999);
        assert!(resultado.is_err());
    }
}
